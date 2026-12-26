//! Checks an XML document against an XML schema with libxml2, giving
//! every problem found as a structured value: operational code, which
//! tcsxtce-parse uses to check each XTCE document against OMG's schema
//! for its version before reading it.
//!
//! libxml2 (<https://gitlab.gnome.org/GNOME/libxml2>, MIT licensed) is
//! the XML Schema 1.0 validator here, reached through the KWARC `libxml`
//! crate's binding (<https://github.com/KWARC/rust-libxml>, MIT
//! licensed). That crate's safe interface doesn't give what an error
//! needs to be put in plain words -- the path of the node, the strings
//! an error names (`str1` to `str3`) -- and has no way to keep a
//! schema's import off the network, so this crate calls libxml2's C
//! functions itself, through the binding's declarations. That is why it
//! is a crate of its own, and the only one of tcs-xtce's readers with
//! unsafe code: tcsxtce-parse, which uses it, has none. Each unsafe
//! block says in a `SAFETY:` comment why what it does is sound, and each
//! function that holds one says, under `# Safety`, what its callers must
//! ensure, or why it is safe to call.
//!
//! # Hardening
//!
//! - Nothing is fetched from the network: documents are read with
//!   libxml2's `XML_PARSE_NONET`, and the one thing OMG's XTCE schemas
//!   import, the schema of XML's own namespace, is this crate's own
//!   ([`XML_NAMESPACE_SCHEMA`]), given from memory.
//! - No entity is expanded and no DTD is loaded: documents are read
//!   without `XML_PARSE_NOENT`, `XML_PARSE_DTDLOAD` or
//!   `XML_PARSE_DTDATTR`.
//! - libxml2 is initialised once, by `xmlInitParser`, before any other
//!   call of this crate's, however many threads ask at once.
//!
//! # Errors, and threads
//!
//! Every problem libxml2 reports while a document or a schema is read or
//! a document checked goes to a handler set for that one call, which
//! collects it into the call's own list: libxml2's global "last error"
//! is never read, so no call can be given another's problem.
//!
//! Every function here may be called from several threads at once. A
//! [`Schema`] is Send and Sync: checks with one schema take turns,
//! holding a lock, so that nothing rests on whether libxml2 lets two
//! threads use one compiled schema at once.
//!
//! The one setting this crate makes for the whole process is libxml2's
//! entity loader, set once: it answers only an address of this crate's
//! own ([`XML_NAMESPACE_URI`]), and passes every other request to the
//! loader libxml2 had before, so other users of libxml2 in the same
//! process are served as they were.
//!
//! Memory is allocated as documents and schemas are read and checked:
//! this is for a program's setup, not for a loop that must not allocate.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::{Mutex, Once, OnceLock};

use libxml::bindings as x;

/// What libxml2's structured error handlers are given as the error: a
/// pointer to const from libxml2 2.12 on.
#[cfg(not(libxml2_before_2_12))]
type ErrorArg = *const x::xmlError;
/// What libxml2's structured error handlers are given as the error: a
/// plain pointer before libxml2 2.12.
#[cfg(libxml2_before_2_12)]
type ErrorArg = *mut x::xmlError;

/// The schema of XML's own namespace that a schema importing it is given
/// instead of fetching W3C's: this crate's own declarations of the four
/// attributes in that namespace, with the types the documents defining
/// them give -- `xml:lang` and `xml:space` (XML 1.0, fifth edition,
/// W3C Recommendation, 26 November 2008, sections 2.12 and 2.10,
/// <https://www.w3.org/TR/xml/>), `xml:base` (XML Base, second edition,
/// W3C Recommendation, 28 January 2009, <https://www.w3.org/TR/xmlbase/>)
/// and `xml:id` (xml:id Version 1.0, W3C Recommendation, 9 September
/// 2005, <https://www.w3.org/TR/xml-id/>). It ends in a NUL, for libxml2.
pub const XML_NAMESPACE_SCHEMA: &str = concat!(
    "<?xml version=\"1.0\"?>\n",
    "<xs:schema xmlns:xs=\"http://www.w3.org/2001/XMLSchema\"\n",
    "    targetNamespace=\"http://www.w3.org/XML/1998/namespace\">\n",
    "  <xs:attribute name=\"base\" type=\"xs:anyURI\"/>\n",
    "  <xs:attribute name=\"id\" type=\"xs:ID\"/>\n",
    "  <xs:attribute name=\"lang\">\n",
    "    <xs:simpleType>\n",
    "      <xs:union memberTypes=\"xs:language\">\n",
    "        <xs:simpleType>\n",
    "          <xs:restriction base=\"xs:string\">\n",
    "            <xs:length value=\"0\"/>\n",
    "          </xs:restriction>\n",
    "        </xs:simpleType>\n",
    "      </xs:union>\n",
    "    </xs:simpleType>\n",
    "  </xs:attribute>\n",
    "  <xs:attribute name=\"space\">\n",
    "    <xs:simpleType>\n",
    "      <xs:restriction base=\"xs:NCName\">\n",
    "        <xs:enumeration value=\"default\"/>\n",
    "        <xs:enumeration value=\"preserve\"/>\n",
    "      </xs:restriction>\n",
    "    </xs:simpleType>\n",
    "  </xs:attribute>\n",
    "</xs:schema>\n",
    "\0"
);

/// The address a schema's import of XML's namespace is pointed at, which
/// the entity loader here answers from [`XML_NAMESPACE_SCHEMA`]: one no
/// other user of libxml2 asks for.
pub const XML_NAMESPACE_URI: &str = "tcsxtce-validate:xml-namespace.xsd";

/// The addresses W3C gives the schema of XML's namespace at, from which
/// OMG's XTCE schemas import it.
const W3C_XML_SCHEMA: [&str; 2] = [
    "http://www.w3.org/2001/03/xml.xsd",
    "http://www.w3.org/2001/xml.xsd",
];

/// The options documents are read with: no network, line numbers past
/// 65535 kept, and the declared encoding ignored, since the text given
/// is always UTF-8. Entities aren't expanded and DTDs aren't loaded,
/// since none of the options for them is here.
const PARSE_OPTIONS: c_int = (x::xmlParserOption_XML_PARSE_NONET
    | x::xmlParserOption_XML_PARSE_BIG_LINES
    | x::xmlParserOption_XML_PARSE_IGNORE_ENC)
    as c_int;

/// How serious libxml2 says a problem is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Level {
    /// Something that may be meant: not a reason to refuse, and left out
    /// of what is reported.
    Warning,
    /// Something wrong, after which libxml2 went on.
    Error,
    /// Something wrong that stopped libxml2.
    Fatal,
}

/// A problem libxml2 found, with everything its `xmlError` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// How serious it is.
    pub level: Level,
    /// The part of libxml2 that found it, an `xmlErrorDomain`: such as
    /// [`DOMAIN_PARSER`] or [`DOMAIN_VALIDITY`].
    pub domain: i32,
    /// What it is, an `xmlParserErrors` code, such as 1839,
    /// `XML_SCHEMAV_CVC_PATTERN_VALID`; 0 for one this crate reports
    /// itself.
    pub code: i32,
    /// libxml2's own words for it, without the newline it ends with.
    pub message: String,
    /// The file it is in, by the name libxml2 was given; `None` where
    /// libxml2 says none.
    pub file: Option<String>,
    /// The line it is at, from 1; 0 where libxml2 says none.
    pub line: u32,
    /// The column it is at, from 1; 0 where libxml2 says none, as it
    /// does for a problem found in checking against a schema.
    pub column: u32,
    /// The node it is at, as libxml2's `xmlGetNodePath` writes it, such
    /// as `/xtce:SpaceSystem/xtce:Header/@version`: each element by the
    /// name written in the document, with `[n]` where it has siblings of
    /// that name; `None` where libxml2 names no node.
    pub node_path: Option<String>,
    /// The first of the strings libxml2 says the problem concerns, such
    /// as a value or a name; `None` where it gives none.
    pub str1: Option<String>,
    /// The second of those strings.
    pub str2: Option<String>,
    /// The third of those strings.
    pub str3: Option<String>,
    /// A number libxml2 says the problem concerns; 0 where it gives none.
    pub int1: i32,
}

impl Problem {
    /// Makes a problem this crate reports itself, at no place.
    ///
    /// # Arguments
    ///
    /// * `domain`  - The part of the work it is in.
    /// * `name`    - The name of the document or schema it is in.
    /// * `message` - What it is.
    ///
    /// # Returns
    ///
    /// The problem, fatal, with code 0.
    fn own(domain: i32, name: &str, message: String) -> Problem {
        Problem {
            level: Level::Fatal,
            domain,
            code: 0,
            message,
            file: Some(name.to_string()),
            line: 0,
            column: 0,
            node_path: None,
            str1: None,
            str2: None,
            str3: None,
            int1: 0,
        }
    }
}

/// libxml2's `XML_FROM_PARSER`: a problem in reading the XML itself.
pub const DOMAIN_PARSER: i32 = x::xmlErrorDomain_XML_FROM_PARSER as i32;
/// The domain of a problem with XML namespaces, such as a prefix bound to
/// no namespace, which libxml2 finds as it reads the document.
pub const DOMAIN_NAMESPACE: i32 = x::xmlErrorDomain_XML_FROM_NAMESPACE as i32;
/// libxml2's `XML_FROM_SCHEMASP`: a problem in reading a schema.
pub const DOMAIN_SCHEMA: i32 = x::xmlErrorDomain_XML_FROM_SCHEMASP as i32;
/// libxml2's `XML_FROM_SCHEMASV`: a place where a document breaks its
/// schema.
pub const DOMAIN_VALIDITY: i32 = x::xmlErrorDomain_XML_FROM_SCHEMASV as i32;

/// The entity loader libxml2 had before this crate set its own, to which
/// every request but this crate's is passed.
static PREVIOUS_LOADER: OnceLock<x::xmlExternalEntityLoader> = OnceLock::new();

/// Initialises libxml2, once, and sets the entity loader that answers a
/// schema's import of XML's namespace from memory.
///
/// # Safety
///
/// Safe to call from any thread at any time: the first call does the
/// work while any others wait.
fn init() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        libxml::init_parser();
        // SAFETY: libxml2 is initialised, and these calls read and set
        // its entity loader, a function pointer it keeps for the
        // process; the Once makes this the only call, and this crate
        // reads nothing with libxml2 before it returns.
        unsafe {
            let _ = PREVIOUS_LOADER.set(x::xmlGetExternalEntityLoader());
            x::xmlSetExternalEntityLoader(Some(load_entity));
        }
    });
}

/// libxml2's entity loader while this crate is in use: answers
/// [`XML_NAMESPACE_URI`] from [`XML_NAMESPACE_SCHEMA`], and passes every
/// other request to the loader there was before.
///
/// # Arguments
///
/// * `url`       - The address asked for, NUL-terminated, or NULL.
/// * `public_id` - The public identifier, or NULL.
/// * `ctxt`      - The parser context the request is for, or NULL.
///
/// # Returns
///
/// The input to read, or NULL where it can't be had.
///
/// # Safety
///
/// libxml2 calls it as an `xmlExternalEntityLoader`: `url` NULL or a
/// NUL-terminated string, and `ctxt` NULL or a live parser context.
unsafe extern "C" fn load_entity(
    url: *const c_char,
    public_id: *const c_char,
    ctxt: *mut x::xmlParserCtxt,
) -> *mut x::xmlParserInput {
    // SAFETY: url is NULL or NUL-terminated, as libxml2 promises.
    let ours = !url.is_null()
        && unsafe { CStr::from_ptr(url) }.to_bytes()
            == XML_NAMESPACE_URI.as_bytes();
    if ours {
        // SAFETY: the schema is a static string ending in a NUL, which
        // outlives the input made from it; ctxt is libxml2's own.
        return unsafe {
            x::xmlNewStringInputStream(
                ctxt,
                XML_NAMESPACE_SCHEMA.as_ptr() as *const x::xmlChar,
            )
        };
    }
    match PREVIOUS_LOADER.get().copied().flatten() {
        // SAFETY: the loader libxml2 had, called as libxml2 would have
        // called it, with what it was given.
        Some(previous) => unsafe { previous(url, public_id, ctxt) },
        None => std::ptr::null_mut(),
    }
}

/// Copies a string libxml2 gives.
///
/// # Arguments
///
/// * `s` - The string, NUL-terminated, or NULL.
///
/// # Returns
///
/// The string, with any bytes that aren't UTF-8 replaced, or `None` for
/// NULL.
///
/// # Safety
///
/// `s` is NULL or points to a NUL-terminated string that lives for the
/// call.
unsafe fn text(s: *const c_char) -> Option<String> {
    if s.is_null() {
        return None;
    }
    // SAFETY: as the caller promises.
    Some(unsafe { CStr::from_ptr(s) }.to_string_lossy().into_owned())
}

/// Copies what an `xmlError` says into a [`Problem`].
///
/// # Arguments
///
/// * `e` - The error.
///
/// # Returns
///
/// The problem.
///
/// # Safety
///
/// `e` is a live `xmlError` that libxml2 passed to an error handler,
/// whose node, if it names one, is live for the call.
unsafe fn problem(e: &x::xmlError) -> Problem {
    let level = match e.level {
        x::xmlErrorLevel_XML_ERR_WARNING => Level::Warning,
        x::xmlErrorLevel_XML_ERR_FATAL => Level::Fatal,
        _ => Level::Error,
    };
    let node_path = if e.node.is_null() {
        None
    } else {
        // SAFETY: the node is live for the handler's call, and the path
        // libxml2 makes of it is ours to free, with its own xmlFree.
        unsafe {
            let p = x::xmlGetNodePath(e.node as *const x::xmlNode);
            let s = text(p as *const c_char);
            if !p.is_null() {
                if let Some(free) = x::xmlFree {
                    free(p as *mut c_void);
                }
            }
            s
        }
    };
    // SAFETY: each string is NULL or NUL-terminated, and lives for the
    // handler's call.
    let (message, file, str1, str2, str3) = unsafe {
        (
            text(e.message).unwrap_or_default(),
            text(e.file),
            text(e.str1),
            text(e.str2),
            text(e.str3),
        )
    };
    Problem {
        level,
        domain: e.domain,
        code: e.code,
        message: message.trim_end().to_string(),
        file,
        line: u32::try_from(e.line).unwrap_or(0),
        column: u32::try_from(e.int2).unwrap_or(0),
        node_path,
        str1,
        str2,
        str3,
        int1: e.int1,
    }
}

/// A structured error handler whose data is the list problems go to.
///
/// # Arguments
///
/// * `data`  - The `Vec<Problem>` of the call that set it.
/// * `error` - The error.
///
/// # Safety
///
/// libxml2 calls it on the thread of the call that set it, while that
/// call runs, with `data` as that call gave it and `error` live.
unsafe extern "C" fn collect(data: *mut c_void, error: ErrorArg) {
    if data.is_null() || error.is_null() {
        return;
    }
    // SAFETY: data is the &mut Vec<Problem> of the call that set this
    // handler, which nothing else uses while libxml2 runs; error is
    // live.
    unsafe {
        let list = &mut *(data as *mut Vec<Problem>);
        list.push(problem(&*error));
    }
}

/// A structured error handler for a parser context, whose data is the
/// context: the list problems go to is in its `_private`.
///
/// # Arguments
///
/// * `data`  - The parser context.
/// * `error` - The error.
///
/// # Safety
///
/// libxml2 calls it as [`collect`] is called, with `data` a parser
/// context whose `_private` is the call's `Vec<Problem>`.
unsafe extern "C" fn collect_in_context(data: *mut c_void, error: ErrorArg) {
    if data.is_null() {
        return;
    }
    // SAFETY: data is the parser context, as libxml2 passes it.
    let list = unsafe { (*(data as *mut x::xmlParserCtxt))._private };
    // SAFETY: as collect's.
    unsafe { collect(list, error) }
}

/// Makes a name libxml2 can take: one without NULs.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// It, NUL-terminated, with any NUL in it replaced by `?`.
fn c_name(name: &str) -> CString {
    CString::new(name.replace('\0', "?")).unwrap_or_default()
}

/// Reads a document into a libxml2 tree, collecting every problem.
///
/// # Arguments
///
/// * `text`     - The document's text, in UTF-8.
/// * `name`     - Its name, for libxml2's messages.
/// * `problems` - Where the problems go.
///
/// # Returns
///
/// The tree, to free with `xmlFreeDoc`, or NULL if it can't be read.
///
/// # Safety
///
/// Safe to call: the parser context it makes is its own, and is freed
/// before it returns.
fn read_document(
    text: &[u8],
    name: &str,
    problems: &mut Vec<Problem>,
) -> *mut x::xmlDoc {
    let Ok(len) = c_int::try_from(text.len()) else {
        problems.push(Problem::own(
            DOMAIN_PARSER,
            name,
            format!(
                "the document is {} bytes long, more than libxml2 reads",
                text.len()
            ),
        ));
        return std::ptr::null_mut();
    };
    let cname = c_name(name);
    // SAFETY: the context is made, used and freed here; its handler's
    // data, problems, outlives it; text and the names are live for the
    // call, and libxml2 copies what it keeps of them.
    unsafe {
        let ctxt = x::xmlNewParserCtxt();
        if ctxt.is_null() {
            problems.push(Problem::own(
                DOMAIN_PARSER,
                name,
                "libxml2 couldn't make a parser, for want of memory"
                    .to_string(),
            ));
            return std::ptr::null_mut();
        }
        let sax = (*ctxt).sax;
        if !sax.is_null() {
            (*sax).serror = Some(collect_in_context);
        }
        (*ctxt)._private = problems as *mut Vec<Problem> as *mut c_void;
        let doc = x::xmlCtxtReadMemory(
            ctxt,
            text.as_ptr() as *const c_char,
            len,
            cname.as_ptr(),
            c"UTF-8".as_ptr(),
            PARSE_OPTIONS,
        );
        (*ctxt)._private = std::ptr::null_mut();
        x::xmlFreeParserCtxt(ctxt);
        doc
    }
}

/// A compiled libxml2 schema, owned.
struct Compiled(*mut x::xmlSchema);

// SAFETY: the schema is libxml2's, made and freed by this crate alone,
// and used only while the lock of the Schema holding it is held, so by
// one thread at a time; libxml2 ties it to no thread.
unsafe impl Send for Compiled {}

impl Drop for Compiled {
    /// Frees the schema.
    fn drop(&mut self) {
        // SAFETY: the schema is ours, not NULL, and unused after this.
        unsafe { x::xmlSchemaFree(self.0) }
    }
}

/// An XML schema, read and compiled by libxml2, against which documents
/// are checked. It is Send and Sync: checks with it from several threads
/// take turns.
pub struct Schema {
    /// The compiled schema, used by one check at a time.
    compiled: Mutex<Compiled>,
}

impl std::fmt::Debug for Schema {
    /// Names it, without its contents.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Schema")
    }
}

impl Schema {
    /// Reads and compiles a schema. An import of XML's namespace from
    /// W3C's address is pointed at this crate's own schema of it,
    /// [`XML_NAMESPACE_SCHEMA`], so that nothing is fetched.
    ///
    /// # Arguments
    ///
    /// * `text` - The schema's text, in UTF-8.
    /// * `name` - Its name, such as its file's, for messages.
    ///
    /// # Returns
    ///
    /// The schema.
    ///
    /// # Errors
    ///
    /// Every problem libxml2 found in reading or compiling it; warnings
    /// are left out.
    ///
    /// # Safety
    ///
    /// Safe to call: the parser context it makes is its own, and is
    /// freed before it returns.
    pub fn read(text: &str, name: &str) -> Result<Schema, Vec<Problem>> {
        init();
        let mut text = text.to_string();
        for w3c in W3C_XML_SCHEMA {
            text = text.replace(
                &format!("schemaLocation=\"{w3c}\""),
                &format!("schemaLocation=\"{XML_NAMESPACE_URI}\""),
            );
        }
        let Ok(len) = c_int::try_from(text.len()) else {
            return Err(vec![Problem::own(
                DOMAIN_SCHEMA,
                name,
                format!(
                    "the schema is {} bytes long, more than libxml2 reads",
                    text.len()
                ),
            )]);
        };
        let mut problems: Vec<Problem> = Vec::new();
        // SAFETY: the parser context is made, used and freed here; its
        // handler's data, problems, outlives it; text is live for the
        // call, and libxml2 copies what it keeps of it.
        let schema = unsafe {
            let pctxt = x::xmlSchemaNewMemParserCtxt(
                text.as_ptr() as *const c_char,
                len,
            );
            if pctxt.is_null() {
                std::ptr::null_mut()
            } else {
                x::xmlSchemaSetParserStructuredErrors(
                    pctxt,
                    Some(collect),
                    &mut problems as *mut Vec<Problem> as *mut c_void,
                );
                let s = x::xmlSchemaParse(pctxt);
                x::xmlSchemaFreeParserCtxt(pctxt);
                s
            }
        };
        problems.retain(|p| p.level != Level::Warning);
        for p in &mut problems {
            p.file.get_or_insert_with(|| name.to_string());
        }
        if !schema.is_null() && problems.is_empty() {
            return Ok(Schema {
                compiled: Mutex::new(Compiled(schema)),
            });
        }
        if !schema.is_null() {
            drop(Compiled(schema));
        }
        if problems.is_empty() {
            problems.push(Problem::own(
                DOMAIN_SCHEMA,
                name,
                "libxml2 couldn't compile the schema, and said nothing of \
                 why"
                .to_string(),
            ));
        }
        Err(problems)
    }

    /// Checks a document against the schema.
    ///
    /// # Arguments
    ///
    /// * `text` - The document's text, in UTF-8; an encoding its XML
    ///            declaration names is ignored.
    /// * `name` - Its name, such as its file's, for messages.
    ///
    /// # Returns
    ///
    /// Nothing, if the document is well-formed XML that the schema
    /// allows.
    ///
    /// # Errors
    ///
    /// Every problem found, in the order found: if the XML can't be
    /// read, those libxml2 found before it stopped (domain
    /// [`DOMAIN_PARSER`]), and the document isn't checked; otherwise
    /// each place the schema doesn't allow (domain [`DOMAIN_VALIDITY`]).
    /// Warnings are left out.
    ///
    /// # Safety
    ///
    /// Safe to call: the tree and the validation context it makes are its
    /// own, and are freed before it returns, and the schema is used under
    /// its lock.
    pub fn validate(
        &self,
        text: &[u8],
        name: &str,
    ) -> Result<(), Vec<Problem>> {
        init();
        let mut problems = Vec::new();
        let doc = read_document(text, name, &mut problems);
        problems.retain(|p| p.level != Level::Warning);
        if doc.is_null() || !problems.is_empty() {
            if !doc.is_null() {
                // SAFETY: the tree is ours, and unused after this.
                unsafe { x::xmlFreeDoc(doc) };
            }
            if problems.is_empty() {
                problems.push(Problem::own(
                    DOMAIN_PARSER,
                    name,
                    "libxml2 couldn't read the document, and said nothing \
                     of why"
                        .to_string(),
                ));
            }
            return Err(problems);
        }
        let compiled = self
            .compiled
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // SAFETY: the schema is held under the lock; the validation
        // context is made, used and freed here, and its handler's data,
        // problems, outlives it; the tree is ours, freed after.
        let made = unsafe {
            let vctxt = x::xmlSchemaNewValidCtxt(compiled.0);
            if !vctxt.is_null() {
                x::xmlSchemaSetValidStructuredErrors(
                    vctxt,
                    Some(collect),
                    &mut problems as *mut Vec<Problem> as *mut c_void,
                );
                x::xmlSchemaValidateDoc(vctxt, doc);
                x::xmlSchemaFreeValidCtxt(vctxt);
            }
            x::xmlFreeDoc(doc);
            !vctxt.is_null()
        };
        drop(compiled);
        if !made {
            problems.push(Problem::own(
                DOMAIN_VALIDITY,
                name,
                "libxml2 couldn't make a validation context, for want of \
                 memory"
                    .to_string(),
            ));
        }
        problems.retain(|p| p.level != Level::Warning);
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }
}

// What is shared between threads can be.
const _: () = {
    /// Fails to compile unless a type is Send and Sync.
    const fn send_sync<T: Send + Sync>() {}
    send_sync::<Schema>();
    send_sync::<Problem>();
};

//! Reading an XTCE document into a tree of C structs, or by typed
//! callbacks, and writing a C tree back as XML.
//!
//! The structs, and the table of callbacks, `xtce_observer`, are
//! [`generated`](crate::generated): one struct for each element type, made
//! while tcsxtce-parse reads the document, by the handler [`CTree`], which
//! calls each callback with each element's struct as it is made. A tree
//! the library makes is the library's to free, with `xtce_tree_free`; a
//! tree C makes itself, in its own memory, may be written as XML too.
//!
//! Threads: a tree is plain data, which any number of threads may read
//! at once, and which one thread frees. Reading calls the callbacks on the
//! thread that reads.

use core::ffi::{c_int, c_void};

use safer_ffi::prelude::*;
use tcsxtce_parse::buffer::{Buffer, DEFAULT_CAPACITY};
use tcsxtce_parse::generated::ROOT_ELEMENT;
use tcsxtce_parse::{handler, to_xml, Error, Result};

use crate::error::{give, xtce_parse_error, XTCE_PARSE_FAILED, XTCE_PARSE_OK};
use crate::generated::{rs_root, xtce_observer, Root};

/// The handler that makes the C tree while tcsxtce-parse reads a
/// document, calling C's callbacks with each element.
///
/// It holds C's context pointer, so it isn't `Send`: it lives for one
/// call, on the thread that made it.
pub struct CTree<'o> {
    /// The callbacks, if C gave any.
    obs: Option<&'o xtce_observer>,
    /// What C gave to pass to each callback.
    ctx: *mut c_void,
    /// The status with which a callback stopped reading, or 0.
    stop: c_int,
}

impl<'o> CTree<'o> {
    /// Gives the callbacks.
    ///
    /// # Returns
    ///
    /// The callbacks, if C gave any.
    pub fn observer(&self) -> Option<&'o xtce_observer> {
        self.obs
    }

    /// Calls a callback, if C gave it, with an element just made.
    ///
    /// # Arguments
    ///
    /// * `f` - The callback, or `None`.
    /// * `v` - The element.
    ///
    /// # Errors
    ///
    /// Fails if the callback returns a status other than 0, which stops
    /// reading; the status is kept.
    pub fn see<T>(
        &mut self,
        f: Option<extern "C" fn(*mut c_void, *const T) -> c_int>,
        v: &T,
    ) -> Result<()> {
        let status = f.map_or(0, |f| f(self.ctx, v));
        if status == 0 {
            return Ok(());
        }
        self.stop = status;
        Err(Error::new(format!(
            "a callback stopped reading, with status {status}"
        )))
    }
}

/// Reads a document into a C tree.
///
/// # Arguments
///
/// * `xml` - The document.
/// * `obs` - The callbacks, if any.
/// * `ctx` - What to pass to each callback.
///
/// # Returns
///
/// The tree, or why it couldn't be read, and the status with which a
/// callback stopped reading, or 0.
fn read(
    xml: &[u8],
    obs: Option<&xtce_observer>,
    ctx: *mut c_void,
) -> (Result<Root>, c_int) {
    let mut h = CTree { obs, ctx, stop: 0 };
    let r = handler::parse(xml, &mut h);
    (r, h.stop)
}

/// Reads an XTCE document into a tree of C structs, calling the
/// callbacks C gives, if any, with each element as it is made.
///
/// # Arguments
///
/// * `xml` - The document.
/// * `obs` - The callbacks, or NULL.
/// * `ctx` - What to pass to each callback.
/// * `err` - Filled in on failure; may be NULL.
///
/// # Returns
///
/// The tree, to free with `xtce_tree_free`; NULL, after filling in
/// `err`, if the document couldn't be read or a callback stopped reading.
#[ffi_export]
pub fn xtce_read(
    xml: c_slice::Ref<'_, u8>,
    obs: Option<&xtce_observer>,
    ctx: *mut c_void,
    err: Option<&mut xtce_parse_error>,
) -> Option<repr_c::Box<Root>> {
    let (r, _) = read(xml.as_slice(), obs, ctx);
    give(r.map(|t| Some(Box::new(t).into())), err, None)
}

/// Reads the XTCE document in a file into a tree of C structs, as
/// `xtce_read` does.
///
/// # Arguments
///
/// * `path` - The file's name.
/// * `obs`  - The callbacks, or NULL.
/// * `ctx`  - What to pass to each callback.
/// * `err`  - Filled in on failure; may be NULL.
///
/// # Returns
///
/// The tree, to free with `xtce_tree_free`; NULL, after filling in
/// `err`, if the file or the document couldn't be read or a callback
/// stopped reading.
#[ffi_export]
pub fn xtce_read_file(
    path: char_p::Ref<'_>,
    obs: Option<&xtce_observer>,
    ctx: *mut c_void,
    err: Option<&mut xtce_parse_error>,
) -> Option<repr_c::Box<Root>> {
    let name = String::from_utf8_lossy(path.to_bytes()).into_owned();
    let r = std::fs::read(&name)
        .map_err(|e| Error::new(format!("{name}: {e}")))
        .and_then(|xml| read(&xml, obs, ctx).0);
    give(r.map(|t| Some(Box::new(t).into())), err, None)
}

/// Reads an XTCE document by its callbacks alone, freeing each element
/// once its parent has been seen.
///
/// # Arguments
///
/// * `xml` - The document.
/// * `obs` - The callbacks.
/// * `ctx` - What to pass to each callback.
/// * `err` - Filled in on failure; may be NULL.
///
/// # Returns
///
/// `XTCE_PARSE_OK`; the status a callback stopped reading with; or
/// `XTCE_PARSE_FAILED`, after filling in `err`, if the document couldn't
/// be read.
#[ffi_export]
pub fn xtce_observe(
    xml: c_slice::Ref<'_, u8>,
    obs: &xtce_observer,
    ctx: *mut c_void,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    match read(xml.as_slice(), Some(obs), ctx) {
        (Ok(_), _) => XTCE_PARSE_OK,
        (Err(e), stop) => {
            crate::error::fill(err, &e);
            if stop != 0 {
                stop
            } else {
                XTCE_PARSE_FAILED
            }
        }
    }
}

/// Frees a tree that `xtce_read` or `xtce_read_file` made, and every
/// string and struct it holds.
///
/// # Arguments
///
/// * `tree` - The tree, or NULL.
#[ffi_export]
pub fn xtce_tree_free(tree: Option<repr_c::Box<Root>>) {
    drop(tree);
}

/// XML that the library wrote.
#[derive_ReprC]
#[repr(C)]
pub struct xtce_xml {
    /// The XML's bytes, not NUL-terminated.
    pub bytes: c_slice::Box<u8>,
}

/// Writes a tree as an XTCE document.
///
/// # Arguments
///
/// * `tree`   - The tree: one the library made, or C's own.
/// * `indent` - Whether to lay the XML out on indented lines.
/// * `err`    - Filled in on failure; may be NULL.
///
/// # Returns
///
/// The XML, to free with `xtce_xml_free`; NULL, after filling in `err`,
/// if the tree holds what it may not: a string that isn't UTF-8, a value
/// that is no enumeration's, or a choice whose kind doesn't match its
/// pointers.
#[ffi_export]
pub fn xtce_write(
    tree: &Root,
    indent: bool,
    err: Option<&mut xtce_parse_error>,
) -> Option<repr_c::Box<xtce_xml>> {
    let r = rs_root(tree).and_then(|t| {
        let mut buf = Buffer::with_capacity(DEFAULT_CAPACITY);
        to_xml(&t, ROOT_ELEMENT, &mut buf, indent)?;
        Ok(buf.as_bytes().to_vec())
    });
    let xml = |b: Vec<u8>| {
        let bytes = b.into_boxed_slice().into();
        Some(Box::new(xtce_xml { bytes }).into())
    };
    give(r.map(xml), err, None)
}

/// Frees XML that `xtce_write` wrote.
///
/// # Arguments
///
/// * `xml` - The XML, or NULL.
#[ffi_export]
pub fn xtce_xml_free(xml: Option<repr_c::Box<xtce_xml>>) {
    drop(xml);
}

/// Says whether two trees hold the same document.
///
/// # Arguments
///
/// * `a`   - One tree.
/// * `b`   - The other.
/// * `err` - Filled in on failure; may be NULL.
///
/// # Returns
///
/// 1 if they do, 0 if not, or `XTCE_PARSE_FAILED`, after filling in
/// `err`, if either holds what it may not (see `xtce_write`).
#[ffi_export]
pub fn xtce_tree_equal(
    a: &Root,
    b: &Root,
    err: Option<&mut xtce_parse_error>,
) -> c_int {
    let r = rs_root(a).and_then(|a| Ok(c_int::from(a == rs_root(b)?)));
    give(r, err, XTCE_PARSE_FAILED)
}

/// Copies a string into memory of the library's, which a tree it frees
/// may hold.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The copy, which `xtce_tree_free` frees with the tree that holds it,
/// or `xtce_string_free` frees.
#[ffi_export]
pub fn xtce_string_new(s: char_p::Ref<'_>) -> char_p::Box {
    s.to_owned()
}

/// Frees a string that `xtce_string_new` made, or that a tree held.
///
/// # Arguments
///
/// * `s` - The string, or NULL.
#[ffi_export]
pub fn xtce_string_free(s: Option<char_p::Box>) {
    drop(s);
}

/// Gives the version of the XTCE schema that the tree's structs were made
/// from.
///
/// # Returns
///
/// The version, such as "1.3".
#[ffi_export]
pub fn xtce_schema_version() -> char_p::Ref<'static> {
    crate::generated::SCHEMA_VERSION
}

/// Gives the XML namespace of the XTCE schema.
///
/// # Returns
///
/// The namespace.
#[ffi_export]
pub fn xtce_namespace() -> char_p::Ref<'static> {
    crate::generated::NAMESPACE
}

/// Gives the name of a document's root element.
///
/// # Returns
///
/// The name, "SpaceSystem".
#[ffi_export]
pub fn xtce_root_element() -> char_p::Ref<'static> {
    crate::generated::ROOT_ELEMENT
}

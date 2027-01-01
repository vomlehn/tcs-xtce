//! XTCE documents bound to managed input and output buffers.

use std::path::Path;
use std::sync::Arc;

use crate::buffer::{Buffer, DEFAULT_CAPACITY};
use crate::generated::{SpaceSystemType, NAMESPACE, ROOT_ELEMENT};
use crate::resolve::Resolutions;
use crate::xinclude::Origins;
use crate::xml::{decode, Error, Reader, Result, Writer, XmlElement};

/// Serializes `value` as the element `tag` into `buf`, replacing its contents.
///
/// # Arguments
///
/// * `value`  - The value to serialize.
/// * `tag`    - The name of the root element.
/// * `buf`    - Receives the XML declaration and the element.
/// * `indent` - Whether to pretty-print the output.
///
/// # Errors
///
/// Fails if `value` can't be written as XML.
pub fn to_xml<T: XmlElement>(
    value: &T,
    tag: &str,
    buf: &mut Buffer,
    indent: bool,
) -> Result<()> {
    buf.clear();
    let mut w = Writer::new(buf, indent);
    w.declaration();
    w.set_root_namespace(NAMESPACE);
    value.write_xml(&mut w, tag)?;
    w.finish();
    Ok(())
}

/// Deserializes an element named `tag` from `bytes`.
///
/// # Arguments
///
/// * `bytes` - The XML text of a whole document, in UTF-8 or UTF-16, as
///             [`decode`] reads it.
/// * `tag`   - The local name the root element must have.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// Fails if the XML is malformed, the root element is not `tag`, the
/// element is not a valid `T`, or anything follows it; and refuses an
/// `xi:include`, as `--resolve-open xinclude:reject` does, since a
/// document given as bytes has no file to find what it includes from
/// ([`Document::read_at`] reads one that has).
pub fn from_xml<T: XmlElement>(bytes: &[u8], tag: &str) -> Result<T> {
    from_xml_resolved(bytes, tag, &Resolutions::default())
}

/// Deserializes an element named `tag` from `bytes`, as [`from_xml`]
/// does, reading its numbers as `--resolve-open` says: a finite number
/// too large for a double is refused unless `double-overflow:infinity`
/// reads it as an infinity (undefined 99).
///
/// # Arguments
///
/// * `bytes`   - The XML text of a whole document, in UTF-8 or UTF-16.
/// * `tag`     - The local name the root element must have.
/// * `resolve` - How to resolve what XTCE leaves open; an `xi:include`
///               is refused whatever it says, as in [`from_xml`].
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// As [`from_xml`]'s, and a number too large for a double under
/// `double-overflow:reject`, the default.  A whole XTCE document, whose
/// root is a `SpaceSystem`, is checked against OMG's schema for its
/// version first, and refused, listing each place the schema refuses,
/// if it breaks it, or if the schema isn't on this machine; see
/// [`crate::validate`].
pub fn from_xml_resolved<T: XmlElement>(
    bytes: &[u8],
    tag: &str,
    resolve: &Resolutions,
) -> Result<T> {
    read_checked(bytes, tag, resolve, None)
}

/// Deserializes an element named `tag` from `bytes`, as
/// [`from_xml_resolved`] does, checking a whole XTCE document against its
/// schema first.
///
/// # Arguments
///
/// * `bytes`   - The XML text, in UTF-8 or UTF-16.
/// * `tag`     - The local name the root element must have; a document
///               whose root is a `SpaceSystem` is checked against its
///               schema first (see [`crate::validate`]).
/// * `resolve` - How to resolve what XTCE leaves open, and where the
///               schema is looked for first.
/// * `origins` - Where each place in the text came from, for a document
///               whose includes were put in place, or `None`; errors are
///               given at their places in those files.
///
/// # Returns
///
/// The value.
///
/// # Errors
///
/// As [`from_xml_resolved`]'s, and the refusal of a document its schema
/// doesn't allow, listing each place, or whose schema isn't on this
/// machine.
fn read_checked<T: XmlElement>(
    bytes: &[u8],
    tag: &str,
    resolve: &Resolutions,
    origins: Option<&Origins>,
) -> Result<T> {
    let text = decode(bytes)?;
    crate::xinclude::refuse(&text, &Resolutions::default())?;
    let read = || {
        let mut r = Reader::new(&text)?;
        r.resolve_open(resolve);
        let root = r.root()?;
        if root.local_name() != tag {
            return Err(Error::new(format!(
                "root element is <{}>, expected <{tag}>",
                root.name
            )));
        }
        let value = T::read_xml(&mut r, &root)?;
        r.finish()?;
        Ok(value)
    };
    if tag == ROOT_ELEMENT {
        crate::validate::checked(&text, resolve, origins, read)
    } else {
        read().map_err(|e| match origins {
            Some(o) => o.relocate(text.text(), e),
            None => e,
        })
    }
}

/// An XTCE `SpaceSystem` together with the buffers used to (de)serialize it.
///
/// Both buffers are preallocated when the document is created and are reused
/// by every subsequent [`Document::load`] and [`Document::serialize`]; they are
/// released when the document is dropped.
#[derive(Debug, Clone)]
pub struct Document {
    /// The deserialized (or to-be-serialized) root `SpaceSystem`.
    pub root: SpaceSystemType,
    input: Buffer,
    output: Buffer,
    /// Pretty-print serialized output (the default).
    pub indent: bool,
    /// Where each place in the input came from, when includes were put
    /// in place in it; `None` when the input is the document as read.
    origins: Option<Arc<Origins>>,
    /// The earlier XTCE version, such as `1.2`, the document was written
    /// in and converted from; `None` for a document written in XTCE 1.3.
    converted_from: Option<String>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new(SpaceSystemType::default())
    }
}

impl Document {
    /// Wraps `root`, preallocating [`DEFAULT_CAPACITY`] bytes per buffer.
    pub fn new(root: SpaceSystemType) -> Self {
        Self::with_capacity(root, DEFAULT_CAPACITY, DEFAULT_CAPACITY)
    }

    /// Wraps `root` with explicitly sized input and output buffers.
    ///
    /// # Arguments
    ///
    /// * `root`   - The `SpaceSystem` the document holds.
    /// * `input`  - The input buffer's initial capacity in bytes.
    /// * `output` - The output buffer's initial capacity in bytes.
    ///
    /// # Returns
    ///
    /// The document, set to pretty-print its output.
    pub fn with_capacity(
        root: SpaceSystemType,
        input: usize,
        output: usize,
    ) -> Self {
        Self {
            root,
            input: Buffer::with_capacity(input),
            output: Buffer::with_capacity(output),
            indent: true,
            origins: None,
            converted_from: None,
        }
    }

    /// Deserializes a document; the input buffer is sized to fit `bytes`.
    ///
    /// # Arguments
    ///
    /// * `bytes` - The XML text of an XTCE `SpaceSystem`.
    ///
    /// # Returns
    ///
    /// The document.
    ///
    /// # Errors
    ///
    /// Fails if `bytes` is not a valid `SpaceSystem`.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let mut doc = Self::with_capacity(
            SpaceSystemType::default(),
            bytes.len().max(DEFAULT_CAPACITY),
            bytes.len().max(DEFAULT_CAPACITY),
        );
        doc.load(bytes)?;
        Ok(doc)
    }

    /// Deserializes a document read from a file, or given as bytes, with
    /// its includes read as `--resolve-open xinclude` says.
    ///
    /// # Arguments
    ///
    /// * `bytes`   - The XML text of an XTCE `SpaceSystem`.
    /// * `path`    - The file it was read from, which what it includes is
    ///               found from, and messages name it and those by; `None`
    ///               for bytes from no file, whose includes are refused.
    /// * `resolve` - How to resolve what XTCE leaves open; `xinclude`
    ///               says how an `xi:include` is read, and
    ///               `double-overflow` how a number too large for a
    ///               double is.
    ///
    /// # Returns
    ///
    /// The document; its input is the text read, with what it includes in
    /// place, and [`Document::origins`] says where each part came from.
    ///
    /// # Errors
    ///
    /// Fails if `bytes`, or a file included, is not a valid `SpaceSystem`,
    /// naming the file and its line; if an include is refused or can't be
    /// read; or if includes form a loop, naming each.
    pub fn read_at(
        bytes: &[u8],
        path: Option<&Path>,
        resolve: &Resolutions,
    ) -> Result<Self> {
        let mut doc = Self::with_capacity(
            SpaceSystemType::default(),
            bytes.len().max(DEFAULT_CAPACITY),
            bytes.len().max(DEFAULT_CAPACITY),
        );
        doc.load_at(bytes, path, resolve)?;
        Ok(doc)
    }

    /// Reads a document made from another one, an XTCE document of an
    /// earlier version converted to 1.3, so that its messages name the
    /// places in the document as it was written.
    ///
    /// # Arguments
    ///
    /// * `bytes`   - The XML text made, an XTCE 1.3 `SpaceSystem`.
    /// * `origins` - Where each place in it came from, as
    ///               [`Origins::mapped`] gives them.
    /// * `resolve` - How to resolve what XTCE leaves open.
    ///
    /// # Returns
    ///
    /// The document, whose [`Document::origins`] are `origins`.
    ///
    /// # Errors
    ///
    /// Fails if `bytes` is not a valid `SpaceSystem`, naming the line of
    /// the document as it was written; or if it holds an `xi:include`,
    /// which a converted document can't have yet.
    pub fn read_mapped(
        bytes: &[u8],
        origins: Origins,
        resolve: &Resolutions,
    ) -> Result<Self> {
        let mut doc = Self::with_capacity(
            SpaceSystemType::default(),
            bytes.len().max(DEFAULT_CAPACITY),
            bytes.len().max(DEFAULT_CAPACITY),
        );
        let text = decode(bytes)?;
        if crate::xinclude::expand(&text, None, resolve)
            .map_err(|e| origins.relocate(text.text(), e))?
            .is_some()
        {
            return Err(Error::new(
                "an xi:include in a document of an earlier XTCE version: \
                 tcs-xtce reads the includes of XTCE 1.3 documents only; \
                 convert the document and what it includes to XTCE 1.3 \
                 with tcs-xtcee convert FILE --to 1.3",
            ));
        }
        doc.input.load(bytes);
        doc.root =
            from_xml_resolved(doc.input.as_bytes(), ROOT_ELEMENT, resolve)
                .map_err(|e| origins.relocate(text.text(), e))?;
        doc.origins = Some(Arc::new(origins));
        Ok(doc)
    }

    /// Replaces the root by deserializing `bytes`, reusing the input buffer.
    pub fn load(&mut self, bytes: &[u8]) -> Result<()> {
        self.load_at(bytes, None, &Resolutions::default())
    }

    /// Replaces the root by deserializing `bytes`, as [`Document::read_at`]
    /// reads them, reusing the input buffer.
    ///
    /// # Arguments
    ///
    /// * `bytes`   - The XML text of an XTCE `SpaceSystem`.
    /// * `path`    - The file it was read from, or `None`.
    /// * `resolve` - How to resolve what XTCE leaves open.
    ///
    /// # Errors
    ///
    /// As [`Document::read_at`]'s.
    pub fn load_at(
        &mut self,
        bytes: &[u8],
        path: Option<&Path>,
        resolve: &Resolutions,
    ) -> Result<()> {
        self.origins = None;
        let text = decode(bytes)?;
        match crate::xinclude::expand(&text, path, resolve)? {
            None => {
                self.input.load(bytes);
                self.root = from_xml_resolved(
                    self.input.as_bytes(),
                    ROOT_ELEMENT,
                    resolve,
                )?;
                Ok(())
            }
            Some(x) => {
                self.input.load(x.text.as_bytes());
                self.root = read_checked(
                    x.text.as_bytes(),
                    ROOT_ELEMENT,
                    resolve,
                    Some(&x.origins),
                )?;
                self.origins = Some(Arc::new(x.origins));
                Ok(())
            }
        }
    }

    /// Says where each place in the input came from, for a document whose
    /// includes were put in place.
    ///
    /// # Returns
    ///
    /// The origins, or `None` when the input is the document as read.
    pub fn origins(&self) -> Option<&Arc<Origins>> {
        self.origins.as_ref()
    }

    /// Records that the document was written in an earlier XTCE version
    /// and converted to XTCE 1.3, so that a point that version settles
    /// and XTCE 1.3 leaves open is read as the earlier version says.
    ///
    /// # Arguments
    ///
    /// * `version` - The version, such as `1.2`.
    pub fn set_converted_from(&mut self, version: &str) {
        self.converted_from = Some(version.to_string());
    }

    /// Says which earlier XTCE version the document was converted from.
    ///
    /// # Returns
    ///
    /// The version, such as `1.2`, or `None` for a document written in
    /// XTCE 1.3.
    pub fn converted_from(&self) -> Option<&str> {
        self.converted_from.as_deref()
    }

    /// Replaces the root by deserializing everything `reader` yields.
    ///
    /// # Arguments
    ///
    /// * `reader` - The source of the XML text, read to its end.
    ///
    /// # Errors
    ///
    /// Fails if reading fails or the text is not a valid `SpaceSystem`.
    pub fn read_from<R: std::io::Read>(&mut self, reader: R) -> Result<()> {
        self.origins = None;
        self.input
            .load_from(reader)
            .map_err(|e| Error::new(format!("read failed: {e}")))?;
        self.parse_input()
    }

    fn parse_input(&mut self) -> Result<()> {
        self.root = from_xml(self.input.as_bytes(), ROOT_ELEMENT)?;
        Ok(())
    }

    /// Serializes the root into the output buffer and returns its bytes.
    /// The slice is valid until the document is next modified.
    pub fn serialize(&mut self) -> Result<&[u8]> {
        to_xml(&self.root, ROOT_ELEMENT, &mut self.output, self.indent)?;
        Ok(self.output.as_bytes())
    }

    /// Serializes the root and writes it to `writer`.
    ///
    /// # Arguments
    ///
    /// * `writer` - Where the XML text goes.
    ///
    /// # Errors
    ///
    /// Fails if serializing or writing fails.
    pub fn write_to<W: std::io::Write>(&mut self, mut writer: W) -> Result<()> {
        let bytes = self.serialize()?;
        writer
            .write_all(bytes)
            .map_err(|e| Error::new(format!("write failed: {e}")))
    }

    /// The bytes most recently loaded.
    pub fn input(&self) -> &Buffer {
        &self.input
    }

    /// The bytes most recently serialized.
    pub fn output(&self) -> &Buffer {
        &self.output
    }
}

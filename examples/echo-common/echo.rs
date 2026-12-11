//! What the two echo examples, echo-callbacks and echo-tree, share: the
//! XML text an echoed element is written as, the walk over each element
//! type the sample holds, and the check that the echo matches the input.
//! Each example's Rust program includes this file as its module `echo`,
//! with `#[path]`, so that there is one copy of it. `c/echo.c` and
//! `python/echo.py` are its C and Python forms, and every language's
//! echo of a document is the same, byte for byte.
//!
//! The walk for an element type writes the element's attributes and
//! text, and asks a [`Children`] for each child element's text: echo-tree
//! answers by walking the child in turn, echo-callbacks with what the
//! child's callback wrote before its parent's was called.
//!
//! What the library keeps of a document, and so what an echo can
//! reproduce, is each element, its attributes' values and its text. The
//! rest the echo writes in one fixed way, and the sample is written that
//! way too, so that the comparison is exact:
//!
//! - the XML declaration, `<?xml version="1.0" encoding="UTF-8"?>`;
//! - no namespace prefix, and the XTCE namespace declared on the root;
//! - attributes in the order the schema declares them, each in double
//!   quotes, all on the line of their start tag;
//! - two spaces of indentation per level, one element to a line, an
//!   element with only text on one line, an empty element as `<a/>`;
//! - `&`, `<` and `>` escaped in text, and `"` in attributes too;
//! - each value in its canonical form, as the library writes it:
//!   `true`/`false`, integers without a sign or leading zeros, and so on.
//!
//! Comments are not kept, so they are taken out of the input before it
//! is compared with the echo: that is the one thing the comparison
//! leaves out.

use std::any::type_name;
use std::process::ExitCode;

use tcsxtce_parse::{
    ContainerSetType, EntryListChoice, EntryListType,
    EnumeratedParameterChoice, EnumeratedParameterType, EnumerationListType,
    Error, FloatDataEncodingType, FloatParameterChoice, FloatParameterType,
    HeaderType, IntegerDataEncodingType, IntegerParameterChoice,
    IntegerParameterType, ParameterPropertiesType, ParameterRefEntryType,
    ParameterSetChoice, ParameterSetType, ParameterType,
    ParameterTypeSetChoice, ParameterTypeSetType, Pos, Result,
    SequenceContainerType, SpaceSystemType, TelemetryMetaDataType, UnitSetType,
    UnitType, Value, ValueEnumerationType, NAMESPACE,
};

/// The XML declaration that starts the echo: the library doesn't keep the
/// input's.
const DECLARATION: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";

/// The indentation of one level of nesting.
const INDENT: &str = "  ";

/// An element echoed, all but its name, which its parent gives when it
/// writes the element.
pub struct Piece {
    /// The Rust type the element was read as, which echo-callbacks checks
    /// a piece against when the parent's walk takes it.
    kind: &'static str,
    /// The start tag's attributes, each written as ` name="value"`.
    attrs: String,
    /// The element's text, escaped, if it has any.
    text: Option<String>,
    /// Each child element, written whole, as at the top level.
    children: Vec<String>,
}

impl Piece {
    /// Starts the piece of an element read as a `T`.
    ///
    /// # Returns
    ///
    /// A piece with no attributes, text or children.
    pub fn of<T>() -> Self {
        Piece {
            kind: type_name::<T>(),
            attrs: String::new(),
            text: None,
            children: Vec::new(),
        }
    }

    /// Gives the Rust type the element was read as.
    ///
    /// # Returns
    ///
    /// The name of the type.
    pub fn kind(&self) -> &'static str {
        self.kind
    }

    /// Adds an attribute, writing its value in the form the library
    /// writes it in.
    ///
    /// # Arguments
    ///
    /// * `name`  - The attribute's name.
    /// * `value` - Its value.
    ///
    /// # Returns
    ///
    /// The piece, with the attribute.
    fn attr<V: Value>(mut self, name: &str, value: &V) -> Self {
        let mut text = String::new();
        value.fmt_xml(&mut text);
        self.attrs.push(' ');
        self.attrs.push_str(name);
        self.attrs.push_str("=\"");
        escape(&mut self.attrs, &text, true);
        self.attrs.push('"');
        self
    }

    /// Adds an attribute if it was given.
    ///
    /// # Arguments
    ///
    /// * `name`  - The attribute's name.
    /// * `value` - Its value, if given.
    ///
    /// # Returns
    ///
    /// The piece, with the attribute if it was given.
    fn opt_attr<V: Value>(self, name: &str, value: &Option<V>) -> Self {
        match value {
            Some(v) => self.attr(name, v),
            None => self,
        }
    }

    /// Sets the element's text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text, as read, unescaped.
    ///
    /// # Returns
    ///
    /// The piece, with the text.
    fn text(mut self, text: &str) -> Self {
        let mut t = String::new();
        escape(&mut t, text, false);
        self.text = Some(t);
        self
    }

    /// Adds a child element.
    ///
    /// # Arguments
    ///
    /// * `name`  - The child's element name.
    /// * `child` - The child.
    ///
    /// # Returns
    ///
    /// The piece, with the child last.
    fn child(mut self, name: &str, child: Piece) -> Self {
        self.children.push(child.write(name));
        self
    }

    /// Adds a child element that holds only text, if it was given.
    ///
    /// # Arguments
    ///
    /// * `name` - The child's element name.
    /// * `text` - Its text, if it was given.
    ///
    /// # Returns
    ///
    /// The piece, with the child last if it was given.
    fn text_child(self, name: &str, text: &Option<String>) -> Self {
        match text {
            Some(t) => self.child(name, Piece::of::<String>().text(t)),
            None => self,
        }
    }

    /// Writes the element, as at the top level: its children indented one
    /// level, with no newline after its end tag.
    ///
    /// # Arguments
    ///
    /// * `name` - The element's name.
    ///
    /// # Returns
    ///
    /// The element's text.
    fn write(&self, name: &str) -> String {
        let mut out = format!("<{name}{}", self.attrs);
        if let Some(t) = &self.text {
            out.push('>');
            out.push_str(t);
        } else if self.children.is_empty() {
            out.push_str("/>");
            return out;
        } else {
            out.push('>');
            for child in &self.children {
                for line in child.lines() {
                    out.push('\n');
                    out.push_str(INDENT);
                    out.push_str(line);
                }
            }
            out.push('\n');
        }
        out.push_str(&format!("</{name}>"));
        out
    }
}

/// Appends text to a string, escaping what XML needs escaped.
///
/// # Arguments
///
/// * `out`  - The string appended to.
/// * `text` - The text, unescaped.
/// * `attr` - Whether the text is an attribute's value, in double quotes,
///            which escapes `"` too.
fn escape(out: &mut String, text: &str, attr: bool) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attr => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

/// Where a walk gets the echo of each child element from.
pub trait Children {
    /// Gives the echo of a child element.
    ///
    /// # Arguments
    ///
    /// * `at`   - Where the child's start tag is in the input.
    /// * `v`    - The child, as the library read it.
    /// * `walk` - The walk for the child's type.
    ///
    /// # Returns
    ///
    /// The child's piece.
    ///
    /// # Errors
    ///
    /// An error if the child can't be echoed.
    fn child<T>(
        &mut self,
        at: Pos,
        v: &T,
        walk: fn(&T, &mut Self) -> Result<Piece>,
    ) -> Result<Piece>;
}

/// The error for an element the examples don't echo.
///
/// # Arguments
///
/// * `name` - The element's name.
///
/// # Returns
///
/// The error.
fn unsupported(name: &str) -> Error {
    Error::new(format!(
        "the echo examples don't echo <{name}>; add it to echo.rs"
    ))
}

/// Echoes a `SpaceSystem` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn space_system<C: Children>(
    v: &SpaceSystemType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<SpaceSystemType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("name", &v.name)
        .opt_attr("type", &v.system_type)
        .opt_attr("assetType", &v.asset_type)
        .opt_attr("operationalStatus", &v.operational_status)
        .opt_attr("xml:base", &v.xml_base)
        .text_child("LongDescription", &v.long_description);
    if let Some(h) = &v.header {
        p = p.child("Header", c.child(h.at, h, header)?);
    }
    if let Some(t) = &v.telemetry_meta_data {
        p = p.child("TelemetryMetaData", c.child(t.at, t, telemetry)?);
    }
    for s in &v.space_system {
        p = p.child("SpaceSystem", c.child(s.at, s, space_system)?);
    }
    Ok(p)
}

/// Echoes a `Header` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: it has none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn header<C: Children>(v: &HeaderType, _: &mut C) -> Result<Piece> {
    Ok(Piece::of::<HeaderType>()
        .opt_attr("version", &v.version)
        .opt_attr("date", &v.date)
        .opt_attr("classification", &v.classification)
        .opt_attr("classificationInstructions", &v.classification_instructions)
        .attr("validationStatus", &v.validation_status))
}

/// Echoes a `TelemetryMetaData` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn telemetry<C: Children>(
    v: &TelemetryMetaDataType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<TelemetryMetaDataType>();
    if let Some(s) = &v.parameter_type_set {
        p = p.child("ParameterTypeSet", c.child(s.at, s, parameter_types)?);
    }
    if let Some(s) = &v.parameter_set {
        p = p.child("ParameterSet", c.child(s.at, s, parameters)?);
    }
    if let Some(s) = &v.container_set {
        p = p.child("ContainerSet", c.child(s.at, s, containers)?);
    }
    Ok(p)
}

/// Echoes a `ParameterTypeSet` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn parameter_types<C: Children>(
    v: &ParameterTypeSetType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<ParameterTypeSetType>();
    for item in &v.items {
        p = match item {
            ParameterTypeSetChoice::IntegerParameterType(t) => {
                p.child("IntegerParameterType", c.child(t.at, t, integer_type)?)
            }
            ParameterTypeSetChoice::FloatParameterType(t) => {
                p.child("FloatParameterType", c.child(t.at, t, float_type)?)
            }
            ParameterTypeSetChoice::EnumeratedParameterType(t) => p.child(
                "EnumeratedParameterType",
                c.child(t.at, t, enumerated_type)?,
            ),
            _ => return Err(unsupported("ParameterTypeSet's child")),
        };
    }
    Ok(p)
}

/// Echoes a `UnitSet` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn units<C: Children>(v: &UnitSetType, c: &mut C) -> Result<Piece> {
    let mut p = Piece::of::<UnitSetType>();
    for u in &v.unit {
        p = p.child("Unit", c.child(u.at, u, unit)?);
    }
    Ok(p)
}

/// Echoes a `Unit` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: it has none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn unit<C: Children>(v: &UnitType, _: &mut C) -> Result<Piece> {
    Ok(Piece::of::<UnitType>()
        .opt_attr("power", &v.power)
        .opt_attr("factor", &v.factor)
        .opt_attr("description", &v.description)
        .opt_attr("form", &v.form)
        .text(&v.value))
}

/// Adds the data encoding a parameter type gives, the `choice` of the
/// integer, float and enumerated parameter types.
///
/// # Arguments
///
/// * `p`       - The parameter type's piece.
/// * `integer` - Its `IntegerDataEncoding`, if it has that one.
/// * `float`   - Its `FloatDataEncoding`, if it has that one.
/// * `other`   - Whether it has an encoding of another kind.
/// * `c`       - Where the encoding's echo comes from.
///
/// # Returns
///
/// The piece, with the encoding last.
///
/// # Errors
///
/// An error if the encoding is of a kind the examples don't echo.
fn encoding<C: Children>(
    p: Piece,
    integer: Option<&IntegerDataEncodingType>,
    float: Option<&FloatDataEncodingType>,
    other: bool,
    c: &mut C,
) -> Result<Piece> {
    if other {
        return Err(unsupported("BinaryDataEncoding or StringDataEncoding"));
    }
    Ok(match (integer, float) {
        (Some(e), _) => {
            p.child("IntegerDataEncoding", c.child(e.at, e, integer_encoding)?)
        }
        (None, Some(e)) => {
            p.child("FloatDataEncoding", c.child(e.at, e, float_encoding)?)
        }
        (None, None) => p,
    })
}

/// Echoes an `IntegerParameterType` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn integer_type<C: Children>(
    v: &IntegerParameterType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<IntegerParameterType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("name", &v.name)
        .opt_attr("baseType", &v.base_type)
        .opt_attr("initialValue", &v.initial_value)
        .opt_attr("sizeInBits", &v.size_in_bits)
        .opt_attr("signed", &v.signed)
        .text_child("LongDescription", &v.long_description);
    if let Some(u) = &v.unit_set {
        p = p.child("UnitSet", c.child(u.at, u, units)?);
    }
    use IntegerParameterChoice as E;
    let (i, f) = match &v.choice {
        Some(E::IntegerDataEncoding(e)) => (Some(e), None),
        Some(E::FloatDataEncoding(e)) => (None, Some(e)),
        _ => (None, None),
    };
    let other = v.choice.is_some() && i.is_none() && f.is_none();
    encoding(p, i, f, other, c)
}

/// Echoes a `FloatParameterType` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn float_type<C: Children>(
    v: &FloatParameterType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<FloatParameterType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("name", &v.name)
        .opt_attr("baseType", &v.base_type)
        .opt_attr("initialValue", &v.initial_value)
        .opt_attr("sizeInBits", &v.size_in_bits)
        .text_child("LongDescription", &v.long_description);
    if let Some(u) = &v.unit_set {
        p = p.child("UnitSet", c.child(u.at, u, units)?);
    }
    use FloatParameterChoice as E;
    let (i, f) = match &v.choice {
        Some(E::IntegerDataEncoding(e)) => (Some(e), None),
        Some(E::FloatDataEncoding(e)) => (None, Some(e)),
        _ => (None, None),
    };
    let other = v.choice.is_some() && i.is_none() && f.is_none();
    encoding(p, i, f, other, c)
}

/// Echoes an `EnumeratedParameterType` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn enumerated_type<C: Children>(
    v: &EnumeratedParameterType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<EnumeratedParameterType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("name", &v.name)
        .opt_attr("baseType", &v.base_type)
        .opt_attr("initialValue", &v.initial_value)
        .text_child("LongDescription", &v.long_description);
    if let Some(u) = &v.unit_set {
        p = p.child("UnitSet", c.child(u.at, u, units)?);
    }
    use EnumeratedParameterChoice as E;
    let (i, f) = match &v.choice {
        Some(E::IntegerDataEncoding(e)) => (Some(e), None),
        Some(E::FloatDataEncoding(e)) => (None, Some(e)),
        _ => (None, None),
    };
    let other = v.choice.is_some() && i.is_none() && f.is_none();
    p = encoding(p, i, f, other, c)?;
    let l = &v.enumeration_list;
    Ok(p.child("EnumerationList", c.child(l.at, l, enumerations)?))
}

/// Echoes an `IntegerDataEncoding` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: the examples echo
///         none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn integer_encoding<C: Children>(
    v: &IntegerDataEncodingType,
    _: &mut C,
) -> Result<Piece> {
    Ok(Piece::of::<IntegerDataEncodingType>()
        .opt_attr("bitOrder", &v.bit_order)
        .opt_attr("byteOrder", &v.byte_order)
        .opt_attr("encoding", &v.encoding)
        .opt_attr("sizeInBits", &v.size_in_bits)
        .opt_attr("changeThreshold", &v.change_threshold))
}

/// Echoes a `FloatDataEncoding` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: the examples echo
///         none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn float_encoding<C: Children>(
    v: &FloatDataEncodingType,
    _: &mut C,
) -> Result<Piece> {
    Ok(Piece::of::<FloatDataEncodingType>()
        .opt_attr("bitOrder", &v.bit_order)
        .opt_attr("byteOrder", &v.byte_order)
        .opt_attr("encoding", &v.encoding)
        .opt_attr("sizeInBits", &v.size_in_bits)
        .opt_attr("changeThreshold", &v.change_threshold))
}

/// Echoes an `EnumerationList` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn enumerations<C: Children>(
    v: &EnumerationListType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<EnumerationListType>();
    for e in &v.enumeration {
        p = p.child("Enumeration", c.child(e.at, e, enumeration)?);
    }
    Ok(p)
}

/// Echoes an `Enumeration` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: it has none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn enumeration<C: Children>(
    v: &ValueEnumerationType,
    _: &mut C,
) -> Result<Piece> {
    Ok(Piece::of::<ValueEnumerationType>()
        .attr("value", &v.value)
        .opt_attr("maxValue", &v.max_value)
        .attr("label", &v.label)
        .opt_attr("shortDescription", &v.short_description))
}

/// Echoes a `ParameterSet` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn parameters<C: Children>(
    v: &ParameterSetType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<ParameterSetType>();
    for item in &v.items {
        p = match item {
            ParameterSetChoice::Parameter(e) => {
                p.child("Parameter", c.child(e.at, e, parameter)?)
            }
            _ => return Err(unsupported("ParameterRef")),
        };
    }
    Ok(p)
}

/// Echoes a `Parameter` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn parameter<C: Children>(v: &ParameterType, c: &mut C) -> Result<Piece> {
    let mut p = Piece::of::<ParameterType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("name", &v.name)
        .attr("parameterTypeRef", &v.parameter_type_ref)
        .opt_attr("initialValue", &v.initial_value)
        .text_child("LongDescription", &v.long_description);
    if let Some(e) = &v.parameter_properties {
        p = p.child("ParameterProperties", c.child(e.at, e, properties)?);
    }
    Ok(p)
}

/// Echoes a `ParameterProperties` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: the examples echo
///         none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn properties<C: Children>(
    v: &ParameterPropertiesType,
    _: &mut C,
) -> Result<Piece> {
    Ok(Piece::of::<ParameterPropertiesType>()
        .opt_attr("dataSource", &v.data_source)
        .opt_attr("readOnly", &v.read_only)
        .opt_attr("persistence", &v.persistence))
}

/// Echoes a `ContainerSet` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn containers<C: Children>(
    v: &ContainerSetType,
    c: &mut C,
) -> Result<Piece> {
    let mut p = Piece::of::<ContainerSetType>();
    for s in &v.sequence_container {
        p = p.child("SequenceContainer", c.child(s.at, s, container)?);
    }
    Ok(p)
}

/// Echoes a `SequenceContainer` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn container<C: Children>(
    v: &SequenceContainerType,
    c: &mut C,
) -> Result<Piece> {
    let p = Piece::of::<SequenceContainerType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("name", &v.name)
        .opt_attr("abstract", &v.abstract_)
        .opt_attr("idlePattern", &v.idle_pattern)
        .text_child("LongDescription", &v.long_description);
    let l = &v.entry_list;
    Ok(p.child("EntryList", c.child(l.at, l, entries)?))
}

/// Echoes an `EntryList` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `c` - Where its children's echoes come from.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// An error if a child can't be echoed.
pub fn entries<C: Children>(v: &EntryListType, c: &mut C) -> Result<Piece> {
    let mut p = Piece::of::<EntryListType>();
    for item in &v.items {
        p = match item {
            EntryListChoice::ParameterRefEntry(e) => {
                p.child("ParameterRefEntry", c.child(e.at, e, entry)?)
            }
            _ => return Err(unsupported("EntryList's child")),
        };
    }
    Ok(p)
}

/// Echoes a `ParameterRefEntry` element.
///
/// # Arguments
///
/// * `v` - The element.
/// * `_` - Where its children's echoes come from: the examples echo
///         none.
///
/// # Returns
///
/// The element's piece.
///
/// # Errors
///
/// None: it has the signature of a walk.
pub fn entry<C: Children>(
    v: &ParameterRefEntryType,
    _: &mut C,
) -> Result<Piece> {
    Ok(Piece::of::<ParameterRefEntryType>()
        .opt_attr("shortDescription", &v.short_description)
        .attr("parameterRef", &v.parameter_ref))
}

/// Writes the whole document: the XML declaration, then the root element,
/// with the XTCE namespace declared on it.
///
/// # Arguments
///
/// * `root` - The root `SpaceSystem` element's piece.
///
/// # Returns
///
/// The document's text, ending in a newline.
pub fn document(root: Piece) -> String {
    let root = Piece {
        attrs: format!(" xmlns=\"{NAMESPACE}\"{}", root.attrs),
        ..root
    };
    format!("{DECLARATION}\n{}\n", root.write("SpaceSystem"))
}

/// Takes the comments out of a document, and each line that held only a
/// comment: they are what the library doesn't keep.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The document without its comments.
pub fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        let end = rest[start..]
            .find("-->")
            .map_or(rest.len(), |e| start + e + 3);
        let before = &rest[..start];
        let after = &rest[end..];
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);
        if before[line_start..].trim().is_empty() && after.starts_with('\n') {
            out.push_str(&before[..line_start]);
            rest = &after[1..];
        } else {
            out.push_str(before);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Compares the echo with the input, line by line.
///
/// # Arguments
///
/// * `input` - The input, without its comments.
/// * `echo`  - The echo.
///
/// # Returns
///
/// `None` if they are the same, or where they first differ: the line
/// number, the input's line and the echo's, each `None` past its end.
pub fn first_difference<'a>(
    input: &'a str,
    echo: &'a str,
) -> Option<(usize, Option<&'a str>, Option<&'a str>)> {
    if input == echo {
        return None;
    }
    let mut a = input.split_inclusive('\n');
    let mut b = echo.split_inclusive('\n');
    for n in 1.. {
        let (x, y) = (a.next(), b.next());
        if x != y {
            return Some((n, x, y));
        }
    }
    unreachable!("two different texts differ on some line")
}

/// Runs an echo example: reads the document named on the command line,
/// echoes it, writes the echo to standard output, and compares it with the
/// input, saying on standard error whether they match.
///
/// # Arguments
///
/// * `program` - The example's name, for its messages.
/// * `echo`    - Echoes a document's text.
///
/// # Returns
///
/// Success if the echo matches the input; failure, with a message, if it
/// doesn't, or the input can't be read or echoed.
pub fn main(program: &str, echo: fn(&[u8]) -> Result<String>) -> ExitCode {
    let mut args = std::env::args().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        eprintln!("usage: {program} FILE.xtce");
        return ExitCode::FAILURE;
    };
    let input = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{program}: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let output = match echo(input.as_bytes()) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{program}: {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    print!("{output}");
    let expected = without_comments(&input);
    match first_difference(&expected, &output) {
        None => {
            eprintln!("{program}: the echo matches {path}, its comments aside");
            ExitCode::SUCCESS
        }
        Some((n, x, y)) => {
            let show = |l: Option<&str>| {
                l.map_or("(nothing)".to_owned(), |l| format!("{l:?}"))
            };
            eprintln!(
                "{program}: the echo differs from {path} at line {n} \
                 (counting without comments):\n  input: {}\n  echo:  {}",
                show(x),
                show(y)
            );
            ExitCode::FAILURE
        }
    }
}

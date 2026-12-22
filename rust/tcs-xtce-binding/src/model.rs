//! The language-neutral model of the XTCE schema.
//!
//! The XSD is read (see [`crate::xsd`]) into the types below. Inheritance
//! is flattened, so every complex type carries all of its attributes and
//! its full content model; the emitters then only have to map this model
//! to a language.

use indexmap::IndexMap;

/// The `maxOccurs` of a particle that may occur any number of times.
pub const UNBOUNDED: i64 = -1;

/// The builtin scalar kinds that the emitters know how to map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Text: `xs:string` and the lexical-only types, kept as written.
    String,
    /// `xs:boolean`.
    Bool,
    /// `xs:int`: 32 bits.
    Int,
    /// `xs:long` and `xs:integer`: 64 bits.
    Long,
    /// `xs:unsignedShort`.
    UShort,
    /// `xs:double`.
    Double,
}

/// Gives the scalar kind of an XSD builtin type. Lexical-only types
/// (dates, durations, hexBinary, URIs, tokens) are kept as strings so that
/// they round-trip exactly.
///
/// # Arguments
///
/// * `name` - The builtin's local name, such as `int`.
///
/// # Returns
///
/// Its kind, or `None` if it isn't a builtin the binding supports.
pub fn builtin(name: &str) -> Option<Kind> {
    Some(match name {
        "string" | "normalizedString" | "token" | "anyURI" | "dateTime"
        | "date" | "duration" | "hexBinary" => Kind::String,
        "boolean" => Kind::Bool,
        "int" => Kind::Int,
        "long" | "integer" => Kind::Long,
        "unsignedShort" => Kind::UShort,
        "double" => Kind::Double,
        _ => return None,
    })
}

/// A simple type restricted to a set of string values.
#[derive(Debug, Clone, PartialEq)]
pub struct EnumType {
    /// The type's name.
    pub name: String,
    /// Its values, in schema order.
    pub values: Vec<String>,
    /// Its description.
    pub doc: String,
}

/// A reference to a builtin scalar, possibly through a restricted simple
/// type.
#[derive(Debug, Clone, PartialEq)]
pub struct ScalarRef {
    /// The scalar's kind.
    pub kind: Kind,
    /// The XSD simple type it came from, if any.
    pub simple_name: Option<String>,
    /// The underlying XSD builtin type's name.
    pub builtin: String,
}

impl ScalarRef {
    /// Makes a reference to a scalar of kind `kind`.
    ///
    /// # Arguments
    ///
    /// * `kind`        - The scalar's kind.
    /// * `simple_name` - The simple type it came from, if any.
    /// * `builtin`     - The underlying builtin type's name.
    ///
    /// # Returns
    ///
    /// The reference.
    pub fn new(kind: Kind, simple_name: Option<&str>, builtin: &str) -> Self {
        Self {
            kind,
            simple_name: simple_name.map(str::to_string),
            builtin: builtin.to_string(),
        }
    }

    /// Makes a reference to a plain string, of no named simple type.
    ///
    /// # Returns
    ///
    /// The reference.
    pub fn string() -> Self {
        Self::new(Kind::String, None, "string")
    }
}

/// The type of an attribute, element or text.
#[derive(Debug, Clone, PartialEq)]
pub enum TypeRef {
    /// A builtin scalar, possibly restricted.
    Scalar(ScalarRef),
    /// An enumerated simple type, by name.
    Enum(String),
    /// A complex type, by name.
    Complex(String),
}

impl TypeRef {
    /// Gives the name of the complex type this refers to.
    ///
    /// # Returns
    ///
    /// The name, or `None` if this isn't a complex type.
    pub fn complex(&self) -> Option<&str> {
        match self {
            TypeRef::Complex(n) => Some(n),
            _ => None,
        }
    }

    /// Tells whether this is XTCE 1.3's `ExpandedNameReferenceWithPathType`,
    /// the type of every `parameterRef` and `outputParameterRef`, whose
    /// values the reader judges by the readings of its pattern and its
    /// annotation, which contradict each other (contradictory 89), after
    /// checking them for white space as it does every name reference's
    /// (see [`TypeRef::is_name_reference`]).
    ///
    /// # Returns
    ///
    /// Whether it is.
    pub fn is_expanded_path_reference(&self) -> bool {
        matches!(
            self,
            TypeRef::Scalar(ScalarRef {
                simple_name: Some(n),
                ..
            }) if n == "ExpandedNameReferenceWithPathType"
        )
    }

    /// Tells whether this is one of XTCE 1.3's name reference types,
    /// whose values the reader checks for white space.
    ///
    /// The schema restricts each of them, an `xs:normalizedString`, by a
    /// pattern none of whose parts matches a space or a tab, and
    /// `xs:normalizedString` turns a tab or a line break into a space
    /// before the pattern is applied; so no value holding white space is
    /// valid. The schema's `NameType` is restricted the same way, but a
    /// name is checked where the model is compiled, so it isn't listed.
    /// `ExpandedNameReferenceWithPathType` is checked further; see
    /// [`TypeRef::is_expanded_path_reference`].
    ///
    /// # Returns
    ///
    /// Whether it is `NameReferenceNoPathType`,
    /// `ExpandedNameReferenceNoPathType`, `NameReferenceWithPathType` or
    /// `ExpandedNameReferenceWithPathType`.
    pub fn is_name_reference(&self) -> bool {
        const REFERENCES: [&str; 4] = [
            "ExpandedNameReferenceNoPathType",
            "ExpandedNameReferenceWithPathType",
            "NameReferenceNoPathType",
            "NameReferenceWithPathType",
        ];
        matches!(
            self,
            TypeRef::Scalar(ScalarRef {
                simple_name: Some(n),
                ..
            }) if REFERENCES.contains(&n.as_str())
        )
    }
}

/// An attribute of a complex type.
#[derive(Debug, Clone, PartialEq)]
pub struct Attribute {
    /// Its XML name.
    pub name: String,
    /// Its type.
    pub ty: TypeRef,
    /// Whether it must be given.
    pub required: bool,
    /// The schema's default, if any.
    pub default: Option<String>,
    /// Its description.
    pub doc: String,
}

/// An element particle.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
    /// Its XML name.
    pub name: String,
    /// Its type.
    pub ty: TypeRef,
    /// The fewest times it occurs.
    pub min: i64,
    /// The most times it occurs, or [`UNBOUNDED`].
    pub max: i64,
    /// Its fixed value, if the schema gives one.
    pub fixed: Option<String>,
    /// Its description.
    pub doc: String,
}

/// The items and bounds of an `xs:sequence` or `xs:choice`.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// The particles in it.
    pub items: Vec<Particle>,
    /// The fewest times it occurs.
    pub min: i64,
    /// The most times it occurs, or [`UNBOUNDED`].
    pub max: i64,
}

impl Group {
    /// Makes a group that occurs exactly once.
    ///
    /// # Arguments
    ///
    /// * `items` - The particles in it.
    ///
    /// # Returns
    ///
    /// The group.
    pub fn once(items: Vec<Particle>) -> Self {
        Self {
            items,
            min: 1,
            max: 1,
        }
    }
}

/// A particle of a content model.
#[derive(Debug, Clone, PartialEq)]
pub enum Particle {
    /// An element.
    Element(Element),
    /// An `xs:sequence`.
    Sequence(Group),
    /// An `xs:choice`.
    Choice(Group),
}

impl Particle {
    /// Gives the particle's bounds.
    ///
    /// # Returns
    ///
    /// Its minOccurs and maxOccurs.
    pub fn bounds(&self) -> (i64, i64) {
        match self {
            Particle::Element(e) => (e.min, e.max),
            Particle::Sequence(g) | Particle::Choice(g) => (g.min, g.max),
        }
    }

    /// Gives the particle with other bounds.
    ///
    /// # Arguments
    ///
    /// * `min` - The new minOccurs.
    /// * `max` - The new maxOccurs.
    ///
    /// # Returns
    ///
    /// The particle.
    pub fn with_bounds(mut self, min: i64, max: i64) -> Self {
        match &mut self {
            Particle::Element(e) => (e.min, e.max) = (min, max),
            Particle::Sequence(g) | Particle::Choice(g) => {
                (g.min, g.max) = (min, max)
            }
        }
        self
    }
}

/// A complex type.
#[derive(Debug, Clone, PartialEq)]
pub struct ComplexType {
    /// Its name, or the name made up for an anonymous one.
    pub name: String,
    /// Whether it is abstract.
    pub abstract_: bool,
    /// The complex type it extends, before flattening.
    pub base: Option<String>,
    /// Its attributes.
    pub attributes: Vec<Attribute>,
    /// Its content: always a top-level sequence, if any.
    pub content: Option<Group>,
    /// Its simple or mixed text content, if any.
    pub text: Option<ScalarRef>,
    /// Its description.
    pub doc: String,
    /// Whether it is anonymous.
    pub anonymous: bool,
}

/// The whole schema.
#[derive(Debug, Clone, PartialEq)]
pub struct Schema {
    /// Its target namespace.
    pub namespace: String,
    /// Its version.
    pub version: String,
    /// Its enumerated simple types, in the order they were defined.
    pub enums: IndexMap<String, EnumType>,
    /// Its other simple types, in the order they were defined.
    pub simple: IndexMap<String, ScalarRef>,
    /// Its complex types, flattened, in name order.
    pub complex: IndexMap<String, ComplexType>,
    /// Its root elements' names and types, in schema order.
    pub roots: IndexMap<String, String>,
}

impl Schema {
    /// Gives the first root element.
    ///
    /// # Returns
    ///
    /// Its name and its type's name.
    ///
    /// # Panics
    ///
    /// Panics if the schema has no root element.
    pub fn root(&self) -> (&str, &str) {
        let (tag, ty) = self.roots.first().expect("schema has no root");
        (tag, ty)
    }
}

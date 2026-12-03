//! Writes the Python binding's dataclasses and enumerations.
//!
//! The tcsxtce-parse crate reads and writes the XML, through the extension
//! module `tcsxtce_parse._native`; this module only defines the classes the
//! objects it reads are of (see [`crate::emit_pyo3`]).

use std::collections::{HashMap, HashSet};

use crate::binding::{
    pascal_ident, snake, Binding, Card, ChoiceType, ContentField, Record,
};
use crate::model::{Kind, TypeRef};
use crate::py::repr;
use crate::{header_lines, sorted, Lines};

/// Python's keywords, as `keyword.iskeyword` knows them.
const KEYWORDS: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break",
    "class", "continue", "def", "del", "elif", "else", "except", "finally",
    "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
];

/// Gives the Python identifier for a name: the name, with `_` after a
/// keyword, `self` or `cls`.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// The identifier.
pub fn ident(name: &str) -> String {
    if KEYWORDS.contains(&name) || name == "self" || name == "cls" {
        format!("{name}_")
    } else {
        name.to_string()
    }
}

/// Gives the Python type of a scalar.
///
/// # Arguments
///
/// * `k` - The scalar's kind.
///
/// # Returns
///
/// The type's name.
fn kind_type(k: Kind) -> &'static str {
    match k {
        Kind::String => "str",
        Kind::Bool => "bool",
        Kind::Int | Kind::Long | Kind::UShort => "int",
        Kind::Double => "float",
    }
}

/// Gives the zero value of a scalar, the default of a required one.
///
/// # Arguments
///
/// * `k` - The scalar's kind.
///
/// # Returns
///
/// The value's expression.
fn zero(k: Kind) -> &'static str {
    match k {
        Kind::String => "\"\"",
        Kind::Bool => "False",
        Kind::Int | Kind::Long | Kind::UShort => "0",
        Kind::Double => "0.0",
    }
}

/// Makes a one-line docstring.
///
/// # Arguments
///
/// * `text`   - What the docstring says.
/// * `indent` - Its indentation.
///
/// # Returns
///
/// The docstring's line, or no lines if `text` is empty.
fn doc(text: &str, indent: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let text = text.replace('\\', "\\\\").replace("\"\"\"", "\\\"\\\"\\\"");
    vec![format!("{indent}\"\"\"{text}\"\"\"")]
}

/// Gives the Python type of a value of a schema type.
///
/// # Arguments
///
/// * `t` - The schema type.
///
/// # Returns
///
/// A scalar's Python type, or an enumeration's or record's name.
fn py_type(t: &TypeRef) -> String {
    match t {
        TypeRef::Scalar(s) => kind_type(s.kind).to_string(),
        TypeRef::Enum(n) | TypeRef::Complex(n) => n.clone(),
    }
}

/// Names the members of an enumerated type.
///
/// # Arguments
///
/// * `values` - The type's values, in schema order.
///
/// # Returns
///
/// An upper-case name for each value, unique within the type.
fn member_names(values: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut used = HashSet::new();
    for v in values {
        let mut base = snake(&pascal_ident(v)).to_uppercase();
        if base.is_empty() {
            base = "EMPTY".to_string();
        }
        if base.starts_with(|c: char| c.is_ascii_digit()) {
            base.insert(0, 'V');
        }
        let mut name = base.clone();
        let mut n = 2;
        while used.contains(&name) {
            name = format!("{base}_{n}");
            n += 1;
        }
        used.insert(name.clone());
        out.push(name);
    }
    out
}

/// Gives a dataclass field's annotation.
///
/// # Arguments
///
/// * `t`    - The Python type of one value.
/// * `card` - The field's cardinality.
///
/// # Returns
///
/// `t`, in `Optional` or `list` as needed.
fn annotation(t: &str, card: Card) -> String {
    match card {
        Card::Opt => format!("Optional[{t}]"),
        Card::Many => format!("list[{t}]"),
        Card::One => t.to_string(),
    }
}

/// Writes the Python module for a binding.
struct PythonEmitter<'b> {
    /// The binding.
    b: &'b Binding,
    /// The module's lines so far.
    out: Lines,
    /// The names of each enumeration's members.
    enum_members: HashMap<String, Vec<String>>,
}

impl PythonEmitter<'_> {
    /// Writes the whole module.
    fn emit(&mut self) {
        let s = &self.b.schema;
        let (root_tag, root_type) = s.root();
        for line in header_lines() {
            w!(self.out, "# {line}");
        }
        w!(
            self.out,
            "\"\"\"Data structures for XTCE {} (``{}``).\"\"\"",
            s.version,
            s.namespace
        );
        for line in [
            "",
            "from __future__ import annotations",
            "",
            "import enum",
            "from dataclasses import dataclass, field",
            "from typing import Any, ClassVar, Optional",
            "",
        ] {
            self.out.w(line);
        }
        w!(self.out, "NAMESPACE = {}", repr(&s.namespace));
        w!(self.out, "SCHEMA_VERSION = {}", repr(&s.version));
        w!(self.out, "ROOT_ELEMENT = {}", repr(root_tag));
        w!(self.out, "ROOT_TYPE_NAME = {}", repr(root_type));
        w!(self.out);
        let enums = sorted(s.enums.keys());
        let records = sorted(self.b.records.keys());
        let choices = sorted(self.b.choices.keys());
        for name in &enums {
            self.enumeration(name);
        }
        for name in &records {
            self.record(&self.b.records[*name]);
        }
        for name in &choices {
            self.choice(&self.b.choices[*name]);
        }
        w!(self.out, "__all__ = [");
        let fixed = ["NAMESPACE", "SCHEMA_VERSION", "ROOT_ELEMENT"];
        let names = enums.iter().chain(&records).chain(&choices);
        for n in fixed.into_iter().chain(names.map(|n| n.as_str())) {
            w!(self.out, "    {},", repr(n));
        }
        w!(self.out, "]");
    }

    // -- types ----------------------------------------------------------

    /// Writes the Enum for an enumerated simple type.
    ///
    /// # Arguments
    ///
    /// * `name` - The simple type's name.
    fn enumeration(&mut self, name: &str) {
        let e = &self.b.schema.enums[name];
        w!(self.out);
        w!(self.out);
        w!(self.out, "class {name}(str, enum.Enum):");
        let d = doc(&e.doc, "    ");
        if d.is_empty() {
            w!(self.out, "    \"\"\"XTCE enumeration.\"\"\"");
        }
        self.out.add(d);
        w!(self.out);
        for (m, v) in self.enum_members[name].iter().zip(&e.values) {
            w!(self.out, "    {m} = {}", repr(v));
        }
    }

    /// Gives a dataclass field's default.
    ///
    /// # Arguments
    ///
    /// * `t`    - The field's type; unused for `Opt` and `Many` fields.
    /// * `card` - The field's cardinality.
    ///
    /// # Returns
    ///
    /// The default's expression: an empty list, None, a zero value, an
    /// enumeration's first member or a new default instance.
    fn default(&self, t: Option<&TypeRef>, card: Card) -> String {
        match (card, t) {
            (Card::Many, _) => "field(default_factory=list)".to_string(),
            (Card::Opt, _) | (Card::One, None) => "None".to_string(),
            (Card::One, Some(TypeRef::Scalar(s))) => zero(s.kind).to_string(),
            (Card::One, Some(TypeRef::Enum(n))) => {
                format!("{n}.{}", self.enum_members[n][0])
            }
            (Card::One, Some(TypeRef::Complex(n))) => {
                format!("field(default_factory=lambda: {n}())")
            }
        }
    }

    /// Writes the dataclass for a complex type.
    ///
    /// # Arguments
    ///
    /// * `r` - The complex type's record.
    fn record(&mut self, r: &Record) {
        w!(self.out);
        w!(self.out);
        w!(self.out, "@dataclass(slots=True)");
        w!(self.out, "class {}:", r.name);
        let d = doc(&r.doc, "    ");
        if d.is_empty() {
            w!(self.out, "    \"\"\"XTCE type.\"\"\"");
        }
        self.out.add(d);
        let mut lines = Vec::new();
        for a in &r.attrs {
            let card = if a.required { Card::One } else { Card::Opt };
            let mut note = format!("  # attribute {}", repr(&a.xml));
            if let Some(default) = &a.default {
                note += &format!(", schema default {}", repr(default));
            }
            lines.push(format!(
                "    {}: {} = {}{note}",
                ident(&a.ident),
                annotation(&py_type(&a.ty), card),
                self.default(Some(&a.ty), card)
            ));
        }
        if let Some(t) = &r.text {
            lines.push(format!(
                "    {}: {} = {}  # text content",
                ident(&t.ident),
                kind_type(t.ty.kind),
                zero(t.ty.kind)
            ));
        }
        for f in &r.content {
            match f {
                ContentField::Elem(e) => lines.push(format!(
                    "    {}: {} = {}  # element {}",
                    ident(&e.ident),
                    annotation(&py_type(&e.ty), e.card),
                    self.default(Some(&e.ty), e.card),
                    repr(&e.xml)
                )),
                ContentField::Choice(c) => {
                    let dflt = if c.card == Card::One {
                        format!("field(default_factory=lambda: {}())", c.choice)
                    } else {
                        self.default(None, c.card)
                    };
                    lines.push(format!(
                        "    {}: {} = {dflt}",
                        ident(&c.ident),
                        annotation(&c.choice, c.card)
                    ));
                }
            }
        }
        if !lines.is_empty() {
            w!(self.out);
            self.out.add(lines);
        }
    }

    /// Writes the dataclass for a `<choice>`, with a constructor for each
    /// alternative.
    ///
    /// # Arguments
    ///
    /// * `c` - The choice.
    fn choice(&mut self, c: &ChoiceType) {
        let d = &c.variants[c.default_variant];
        let value = match &d.ty {
            TypeRef::Complex(n) => {
                format!("field(default_factory=lambda: {n}())")
            }
            t => self.default(Some(t), Card::One),
        };
        let o = &mut self.out;
        w!(o);
        w!(o);
        w!(o, "@dataclass(slots=True)");
        w!(o, "class {}:", c.name);
        w!(
            o,
            "    \"\"\"One alternative of a ``<choice>`` in :class:`{}`.",
            c.owner
        );
        w!(o);
        w!(
            o,
            "    ``name`` is the element name of the alternative and \
             ``value`` its value;"
        );
        w!(o, "    use the class-method constructors to build one.");
        w!(o, "    \"\"\"");
        w!(o);
        w!(o, "    name: str = {}", repr(&d.xml));
        w!(o, "    value: Any = {value}");
        let names: Vec<String> =
            c.variants.iter().map(|v| repr(&v.xml)).collect();
        w!(
            o,
            "    NAMES: ClassVar[frozenset[str]] = frozenset({{{}}})",
            names.join(", ")
        );
        let mut used = HashSet::new();
        for v in &c.variants {
            let mut m = ident(&v.snake);
            if used.contains(&m) || m == "name" || m == "value" {
                m.push('_');
            }
            used.insert(m.clone());
            w!(o);
            w!(o, "    @classmethod");
            w!(
                o,
                "    def {m}(cls, value: {}) -> {}:",
                py_type(&v.ty),
                c.name
            );
            w!(
                o,
                "        \"\"\"Builds the ``{}`` alternative.\"\"\"",
                v.xml
            );
            w!(o, "        return cls({}, value)", repr(&v.xml));
        }
    }
}

/// Writes the Python module for a binding.
///
/// # Arguments
///
/// * `b` - The binding.
///
/// # Returns
///
/// The module's text, before it is wrapped.
pub fn emit(b: &Binding) -> String {
    let mut e = PythonEmitter {
        b,
        out: Lines::default(),
        enum_members: b
            .schema
            .enums
            .iter()
            .map(|(n, e)| (n.clone(), member_names(&e.values)))
            .collect(),
    };
    e.emit();
    e.out.text()
}

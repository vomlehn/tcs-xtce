//! Writes the Rust data structures and their XML reading and writing:
//! tcsxtce-parse's `generated` module.

use std::collections::{HashMap, HashSet};

use crate::binding::{
    pascal_ident, snake, Binding, Card, ChoiceType, ContentField, Record,
};
use crate::docs::{self, Fails};
use crate::emit_rust_handler::HandlerEmitter;
use crate::model::{
    Facet, Kind, Number, ScalarRef, Schema, Space, TypeRef, UNBOUNDED,
};
use crate::{header_lines, sorted, Error, Lines};

/// Rust's keywords, strict and reserved, which a field can't be named.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn",
    "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in", "let",
    "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self",
    "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "abstract", "become", "box", "do", "final", "gen",
    "macro", "override", "priv", "try", "typeof", "unsized", "virtual",
    "yield",
];

/// Gives the Rust identifier for a name: the name, with `_` after a
/// keyword.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// The identifier.
pub fn ident(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("{name}_")
    } else {
        name.to_string()
    }
}

/// Quotes a name as code in a doc comment: in backticks.
///
/// # Arguments
///
/// * `s` - The name.
///
/// # Returns
///
/// The quoted name.
pub fn code(s: &str) -> String {
    format!("`{s}`")
}

/// Gives a Rust string literal.
///
/// # Arguments
///
/// * `s` - The literal's value.
///
/// # Returns
///
/// The literal.
pub fn lit(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Writes an optional string as a Rust expression, a long one as pieces
/// joined by `concat!`, so that no line of it is wider than the
/// project's limit.
///
/// # Arguments
///
/// * `s` - The string, or `None`.
///
/// # Returns
///
/// The expression: `None`, or `Some` of the string.
fn opt_str(s: Option<&str>) -> String {
    let Some(s) = s else {
        return "None".to_string();
    };
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= 40 {
        return format!("Some({})", lit(s));
    }
    let parts: Vec<String> = chars
        .chunks(40)
        .map(|c| lit(&c.iter().collect::<String>()))
        .collect();
    format!("Some(concat!({}))", parts.join(", "))
}

/// Makes a one-line doc comment.
///
/// # Arguments
///
/// * `text`   - What it says.
/// * `indent` - Its indentation.
///
/// # Returns
///
/// The comment's line, or none if `text` is empty.
fn doc(text: &str, indent: &str) -> Vec<String> {
    if text.is_empty() {
        Vec::new()
    } else {
        vec![format!("{indent}/// {text}")]
    }
}

/// Gives the identifiers of an enumeration's values, as the Rust enum's
/// variants name them.
///
/// # Arguments
///
/// * `values` - The values, as the schema spells them.
///
/// # Returns
///
/// An identifier for each value, in order: its [`pascal_ident`], with a
/// number after it where an earlier value has the same.
pub fn enum_idents(values: &[String]) -> Vec<String> {
    let mut idents = Vec::new();
    let mut used = HashSet::new();
    for v in values {
        let base = pascal_ident(v);
        let mut i = base.clone();
        let mut n = 2;
        while used.contains(&i) {
            i = format!("{base}{n}");
            n += 1;
        }
        used.insert(i.clone());
        idents.push(i);
    }
    idents
}

/// Gives the Rust type of a value of a schema type, before boxing.
///
/// # Arguments
///
/// * `t` - The schema type.
///
/// # Returns
///
/// The Rust type: a scalar's, or an enumeration's or record's name.
pub fn base_type(t: &TypeRef) -> String {
    match t {
        TypeRef::Scalar(s) => match s.kind {
            Kind::String => "String",
            Kind::Bool => "bool",
            Kind::Int => "i32",
            Kind::Long => "i64",
            Kind::UShort => "u16",
            Kind::Double => "f64",
        }
        .to_string(),
        TypeRef::Enum(n) | TypeRef::Complex(n) => n.clone(),
    }
}

/// Gives the type of a struct field.
///
/// # Arguments
///
/// * `t`     - The Rust type of one value.
/// * `card`  - The field's cardinality.
/// * `boxed` - Whether each value is boxed, to break a type cycle.
///
/// # Returns
///
/// `t`, boxed and wrapped in `Option` or `Vec` as needed.
fn field_type(t: &str, card: Card, boxed: bool) -> String {
    let t = if boxed {
        format!("Box<{t}>")
    } else {
        t.to_string()
    };
    match card {
        Card::Opt => format!("Option<{t}>"),
        Card::Many => format!("Vec<{t}>"),
        Card::One => t,
    }
}

/// Gives the facets the reader checks a value of a type against, if the
/// type has any but enumerations.
///
/// # Arguments
///
/// * `s` - The schema.
/// * `t` - The type.
///
/// # Returns
///
/// The facets, or `None`.
fn facet_of<'s>(s: &'s Schema, t: &TypeRef) -> Option<&'s Facet> {
    match t {
        TypeRef::Scalar(sc) => s.facets.get(sc.simple_name.as_ref()?),
        _ => None,
    }
}

/// Gives the name of the static that holds a simple type's facets in the
/// `facets` module.
///
/// # Arguments
///
/// * `name` - The simple type's name.
///
/// # Returns
///
/// The name, in upper snake case.
fn facet_static(name: &str) -> String {
    snake(name).to_uppercase()
}

/// Gives the expression that reads an attribute's value, checked against
/// its type's facets if it has any.
///
/// # Arguments
///
/// * `s` - The schema.
/// * `t` - The attribute's type.
///
/// # Returns
///
/// The expression, which reads from `r` the attribute `k`, whose value
/// is `raw`, on the start tag `tag`.
pub(crate) fn read_attr(s: &Schema, t: &TypeRef) -> String {
    match facet_of(s, t) {
        Some(f) => format!(
            "r.attr_checked(tag, k, raw, &facets::{})?",
            facet_static(&f.name)
        ),
        None => "r.attr_value(tag, k, raw)?".to_string(),
    }
}

/// Gives the expression that reads an element's text, checked against
/// its type's facets if it has any.
///
/// # Arguments
///
/// * `s` - The schema.
/// * `t` - The text's type.
///
/// # Returns
///
/// The expression, which reads from `r` the text of the element whose
/// start tag is `tag`.
pub(crate) fn read_text(s: &Schema, t: &ScalarRef) -> String {
    match facet_of(s, &TypeRef::Scalar(t.clone())) {
        Some(f) => format!(
            "r.read_value_checked(tag, &facets::{})?",
            facet_static(&f.name)
        ),
        None => "r.read_value()?".to_string(),
    }
}

/// Gives the expression that reads a child element holding a value,
/// checked against its type's facets if it has any.
///
/// # Arguments
///
/// * `s` - The schema.
/// * `t` - The element's type, which isn't complex.
///
/// # Returns
///
/// The expression.
pub(crate) fn read_leaf(s: &Schema, t: &TypeRef) -> String {
    match facet_of(s, t) {
        Some(f) => {
            format!("r.read_leaf_checked(&facets::{})?", facet_static(&f.name))
        }
        None => "r.read_leaf()?".to_string(),
    }
}

/// Gives the expression that reads a child element.
///
/// # Arguments
///
/// * `s` - The schema.
/// * `t` - The element's type.
///
/// # Returns
///
/// The expression.
fn read_value(s: &Schema, t: &TypeRef) -> String {
    match t {
        TypeRef::Complex(_) => "r.read_child()?".to_string(),
        _ => read_leaf(s, t),
    }
}

/// Writes the Rust module for a binding.
struct RustEmitter<'b> {
    /// The binding.
    b: &'b Binding,
    /// The module's lines so far.
    out: Lines,
    /// The types whose writers can fail, and why.
    fails: HashMap<String, Fails>,
    /// The records the handler reads.
    handled: HashSet<String>,
    /// The choices the handler reads.
    handled_choices: HashSet<String>,
}

impl RustEmitter<'_> {
    /// Writes the whole module but the handler.
    fn emit(&mut self) {
        let s = &self.b.schema;
        for line in header_lines() {
            w!(self.out, "// {line}");
        }
        w!(self.out);
        w!(
            self.out,
            "//! Data structures for XTCE {} (`{}`).",
            s.version,
            s.namespace
        );
        w!(self.out);
        w!(
            self.out,
            "#![allow(clippy::all, non_camel_case_types, \
             clippy::upper_case_acronyms)]"
        );
        w!(self.out);
        w!(self.out, "use crate::value::Value;");
        w!(
            self.out,
            "use crate::xml::{{check_count, Pos, Reader, Result, Tag, \
             Writer, XmlElement}};"
        );
        w!(self.out);
        w!(
            self.out,
            "/// XML namespace of the XTCE schema these types were generated \
             from."
        );
        w!(
            self.out,
            "pub const NAMESPACE: &str = {};",
            lit(&s.namespace)
        );
        w!(
            self.out,
            "/// XTCE version of the schema these types were generated from."
        );
        w!(
            self.out,
            "pub const SCHEMA_VERSION: &str = {};",
            lit(&s.version)
        );
        w!(self.out, "/// Name of the document root element.");
        w!(
            self.out,
            "pub const ROOT_ELEMENT: &str = {};",
            lit(s.root().0)
        );
        w!(self.out);
        let enums = sorted(s.enums.keys());
        for name in enums {
            self.enumeration(name);
        }
        self.facets();
        let records = sorted(self.b.records.keys());
        for name in records {
            self.record(&self.b.records[name]);
        }
        let choices = sorted(self.b.choices.keys());
        for name in choices {
            self.choice(&self.b.choices[name]);
        }
    }

    // -- facets ---------------------------------------------------------

    /// Writes the `facets` module: for each simple type with facets other
    /// than enumerations, a static holding them, which the reader checks
    /// a value of the type against, and `ALL`, which lists them.
    fn facets(&mut self) {
        let s = &self.b.schema;
        let o = &mut self.out;
        w!(
            o,
            "/// The patterns and bounds of the schema's simple types, which \
             the reader"
        );
        w!(o, "/// checks each value of those types against.");
        w!(o, "pub mod facets {{");
        w!(o, "    use crate::facet::{{Alt, Facet, Number, Space}};");
        for f in s.facets.values() {
            w!(o);
            w!(o, "    /// The facets of `{}`.", f.name);
            w!(
                o,
                "    pub static {}: Facet = Facet::new({}, &[",
                facet_static(&f.name),
                lit(&f.name)
            );
            for a in &f.alts {
                let space = match a.space {
                    Space::Preserve => "Preserve",
                    Space::Replace => "Replace",
                    Space::Collapse => "Collapse",
                };
                let number = match a.number {
                    Number::Whole => "Whole",
                    Number::Double => "Double",
                };
                w!(o, "        Alt {{");
                w!(o, "            space: Space::{space},");
                w!(
                    o,
                    "            pattern: {},",
                    opt_str(a.pattern.as_deref())
                );
                w!(o, "            min: {},", opt_str(a.min.as_deref()));
                w!(o, "            max: {},", opt_str(a.max.as_deref()));
                w!(o, "            number: Number::{number},");
                w!(o, "        }},");
            }
            w!(o, "    ]);");
        }
        w!(o);
        w!(o, "    /// Every simple type's facets, in schema order.");
        w!(o, "    pub static ALL: &[&Facet] = &[");
        for f in s.facets.values() {
            w!(o, "        &{},", facet_static(&f.name));
        }
        w!(o, "    ];");
        w!(o, "}}");
        w!(o);
    }

    // -- enumerations ---------------------------------------------------

    /// Writes the enum for an enumerated simple type, with its methods and
    /// its `Value` and `Display` implementations.
    ///
    /// # Arguments
    ///
    /// * `name` - The simple type's name.
    fn enumeration(&mut self, name: &str) {
        let e = &self.b.schema.enums[name];
        let idents = enum_idents(&e.values);
        let o = &mut self.out;
        o.add(doc(&e.doc, ""));
        w!(
            o,
            "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]"
        );
        w!(o, "pub enum {name} {{");
        for (k, (i, v)) in idents.iter().zip(&e.values).enumerate() {
            w!(o, "    /// `{v}`");
            if k == 0 {
                w!(o, "    #[default]");
            }
            w!(o, "    {i},");
        }
        w!(o, "}}");
        w!(o);
        w!(o, "impl {name} {{");
        let all: Vec<String> =
            idents.iter().map(|i| format!("Self::{i}")).collect();
        w!(
            o,
            "    pub const ALL: &'static [Self] = &[{}];",
            all.join(", ")
        );
        w!(o);
        let values: Vec<String> = e.values.iter().map(|v| code(v)).collect();
        let values = docs::series(&values, "or");
        o.add(docs::rust(
            &format!(
                "Gives the XML lexical value of this `{name}` value, spelled \
                 as the schema spells it."
            ),
            &[],
            Some(&format!("The value: {values}.")),
            None,
            "    ",
        ));
        w!(o, "    pub fn as_str(self) -> &'static str {{");
        w!(o, "        match self {{");
        for (i, v) in idents.iter().zip(&e.values) {
            w!(o, "            Self::{i} => {},", lit(v));
        }
        w!(o, "        }}");
        w!(o, "    }}");
        w!(o, "}}");
        w!(o);
        w!(o, "impl Value for {name} {{");
        w!(
            o,
            "    fn parse_xml(s: &str) -> std::result::Result<Self, String> {{"
        );
        w!(o, "        Ok(match s.trim() {{");
        for (i, v) in idents.iter().zip(&e.values) {
            w!(o, "            {} => Self::{i},", lit(v.trim()));
        }
        w!(o, "            other => {{");
        w!(o, "                return Err(crate::xml::not_one_of(");
        w!(o, "                    other,");
        w!(o, "                    {},", lit(name));
        w!(
            o,
            "                    Self::ALL.iter().map(|v| v.as_str()),"
        );
        w!(o, "                ))");
        w!(o, "            }}");
        w!(o, "        }})");
        w!(o, "    }}");
        w!(o);
        w!(o, "    fn fmt_xml(&self, out: &mut String) {{");
        w!(o, "        out.push_str(self.as_str());");
        w!(o, "    }}");
        w!(o, "}}");
        w!(o);
        w!(o, "impl std::fmt::Display for {name} {{");
        w!(
            o,
            "    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> \
             std::fmt::Result {{"
        );
        w!(o, "        f.write_str(self.as_str())");
        w!(o, "    }}");
        w!(o, "}}");
        w!(o);
    }

    // -- records --------------------------------------------------------

    /// Writes the struct for a complex type and its `XmlElement`
    /// implementation, whose methods the trait documents.
    ///
    /// # Arguments
    ///
    /// * `r` - The complex type's record.
    fn record(&mut self, r: &Record) {
        let o = &mut self.out;
        o.add(doc(&r.doc, ""));
        w!(o, "#[derive(Debug, Clone, PartialEq, Default)]");
        w!(o, "pub struct {} {{", r.name);
        w!(
            o,
            "    /// Where the element starts in the document it was read"
        );
        w!(o, "    /// from; never compared.");
        w!(o, "    pub at: Pos,");
        for a in &r.attrs {
            let d = if a.doc.is_empty() {
                format!("Attribute `{}`.", a.xml)
            } else {
                a.doc.clone()
            };
            o.add(doc(&d, "    "));
            if let Some(default) = &a.default {
                w!(o, "    ///");
                w!(o, "    /// Schema default: `{default}`.");
            }
            let t = base_type(&a.ty);
            let t = if a.required {
                t
            } else {
                format!("Option<{t}>")
            };
            w!(o, "    pub {}: {t},", ident(&a.ident));
        }
        if let Some(text) = &r.text {
            w!(o, "    /// Text content.");
            w!(
                o,
                "    pub {}: {},",
                ident(&text.ident),
                base_type(&TypeRef::Scalar(text.ty.clone()))
            );
        }
        for f in &r.content {
            match f {
                ContentField::Elem(f) => {
                    let d = if f.doc.is_empty() {
                        format!("Element `{}`.", f.xml)
                    } else {
                        f.doc.clone()
                    };
                    o.add(doc(&d, "    "));
                    w!(
                        o,
                        "    pub {}: {},",
                        ident(&f.ident),
                        field_type(&base_type(&f.ty), f.card, f.boxed)
                    );
                }
                ContentField::Choice(f) => {
                    let c = self.b.choice(f);
                    let alts: Vec<String> =
                        c.variants.iter().map(|v| code(&v.xml)).collect();
                    w!(o, "    /// One of: {}.", alts.join(", "));
                    w!(
                        o,
                        "    pub {}: {},",
                        ident(&f.ident),
                        field_type(&c.name, f.card, f.boxed)
                    );
                }
            }
        }
        w!(o, "}}");
        w!(o);
        w!(o, "impl XmlElement for {} {{", r.name);
        self.write_fn(r);
        w!(self.out);
        if self.handled.contains(&r.name) {
            w!(
                self.out,
                "    fn read_xml<'a>(r: &mut Reader<'a>, tag: &Tag<'a>) -> \
                 Result<Self> {{"
            );
            w!(
                self.out,
                "        handler::read_{}(r, tag, &mut handler::Tree)",
                snake(&r.name)
            );
            w!(self.out, "    }}");
        } else {
            // An abstract base type, which no document holds as it is.
            self.read_fn(r);
        }
        w!(self.out, "}}");
        w!(self.out);
        if r.attrs.iter().any(|a| a.xml == "baseType") {
            self.inherit_fn(r);
        }
    }

    /// Writes the `inherit` method of a type with a `baseType`, which
    /// gives it what it leaves out from its base type.
    ///
    /// # Arguments
    ///
    /// * `r` - The complex type's record, which has a `baseType`.
    fn inherit_fn(&mut self, r: &Record) {
        let o = &mut self.out;
        w!(o, "impl {} {{", r.name);
        for line in [
            "    /// Fills in what this type leaves out from its base type, as",
            "    /// XTCE's `baseType` does: each attribute and optional \
             element it",
            "    /// gives is its own, and each it leaves out is the base's; \
             the",
            "    /// elements it must give, and its lists, are its own.",
            "    ///",
            "    /// # Arguments",
            "    ///",
            "    /// * `base` - The base type, its own inheritance filled in.",
            "    ///",
            "    /// # Returns",
            "    ///",
            "    /// The type with its inheritance filled in, and no \
             `baseType`.",
            "    pub fn inherit(&self, base: &Self) -> Self {",
            "        Self {",
            "            at: self.at,",
        ] {
            o.w(line);
        }
        let mut fields: Vec<(String, bool)> = r
            .attrs
            .iter()
            .map(|a| (ident(&a.ident), !a.required && a.xml != "baseType"))
            .collect();
        if let Some(t) = &r.text {
            fields.push((ident(&t.ident), false));
        }
        fields.extend(
            r.content
                .iter()
                .map(|f| (ident(f.ident()), f.occurs().0 == Card::Opt)),
        );
        for (name, opt) in fields {
            if name == "base_type" {
                w!(o, "            base_type: None,");
            } else if opt {
                w!(
                    o,
                    "            {name}: self.{name}.clone().or_else(|| \
                     base.{name}.clone()),"
                );
            } else {
                w!(o, "            {name}: self.{name}.clone(),");
            }
        }
        w!(o, "        }}");
        w!(o, "    }}");
        w!(o, "}}");
        w!(o);
    }

    /// Writes the statement that writes one child element.
    ///
    /// # Arguments
    ///
    /// * `xml`  - The element's name.
    /// * `t`    - Its type.
    /// * `expr` - The Rust expression for its value.
    /// * `ind`  - The statement's indentation.
    fn write_value(&mut self, xml: &str, t: &TypeRef, expr: &str, ind: &str) {
        if t.complex().is_some() {
            w!(self.out, "{ind}{expr}.write_xml(w, {})?;", lit(xml));
        } else {
            w!(self.out, "{ind}w.leaf({}, {expr});", lit(xml));
        }
    }

    /// Writes a record's `write_xml`: its attributes, its text and its
    /// child elements in schema order.
    ///
    /// # Arguments
    ///
    /// * `r` - The record.
    fn write_fn(&mut self, r: &Record) {
        w!(
            self.out,
            "    fn write_xml(&self, w: &mut Writer<'_>, tag: &str) -> \
             Result<()> {{"
        );
        w!(self.out, "        w.start(tag);");
        for a in &r.attrs {
            let f = ident(&a.ident);
            if a.required {
                w!(self.out, "        w.attr({}, &self.{f});", lit(&a.xml));
            } else {
                w!(self.out, "        if let Some(v) = &self.{f} {{");
                w!(self.out, "            w.attr({}, v);", lit(&a.xml));
                w!(self.out, "        }}");
            }
        }
        if let Some(t) = &r.text {
            w!(self.out, "        w.text(&self.{});", ident(&t.ident));
        }
        for f in &r.content {
            let name = ident(f.ident());
            match f {
                ContentField::Elem(e) => match e.card {
                    Card::One => {
                        let expr = if e.ty.complex().is_some() {
                            format!("self.{name}")
                        } else {
                            format!("&self.{name}")
                        };
                        self.write_value(&e.xml, &e.ty, &expr, "        ");
                    }
                    Card::Opt => {
                        w!(
                            self.out,
                            "        if let Some(v) = &self.{name} {{"
                        );
                        self.write_value(&e.xml, &e.ty, "v", "            ");
                        w!(self.out, "        }}");
                    }
                    Card::Many => {
                        self.count_check(r, f, &e.xml);
                        w!(self.out, "        for v in &self.{name} {{");
                        self.write_value(&e.xml, &e.ty, "v", "            ");
                        w!(self.out, "        }}");
                    }
                },
                ContentField::Choice(c) => match c.card {
                    Card::One => {
                        w!(self.out, "        self.{name}.write_xml(w)?;")
                    }
                    Card::Opt => {
                        w!(
                            self.out,
                            "        if let Some(v) = &self.{name} {{"
                        );
                        w!(self.out, "            v.write_xml(w)?;");
                        w!(self.out, "        }}");
                    }
                    Card::Many => {
                        self.count_check(r, f, &c.choice);
                        w!(self.out, "        for v in &self.{name} {{");
                        w!(self.out, "            v.write_xml(w)?;");
                        w!(self.out, "        }}");
                    }
                },
            }
        }
        w!(self.out, "        w.end(tag);");
        w!(self.out, "        Ok(())");
        w!(self.out, "    }}");
    }

    /// Writes the check that a repeated field holds as many items as the
    /// schema allows, unless it allows any number.
    ///
    /// # Arguments
    ///
    /// * `r`    - The record.
    /// * `f`    - The repeated field.
    /// * `what` - What the error message calls the field's items.
    fn count_check(&mut self, r: &Record, f: &ContentField, what: &str) {
        let (_, min, max) = f.occurs();
        if min == 0 && max == UNBOUNDED {
            return;
        }
        let mx = if max == UNBOUNDED {
            "None".to_string()
        } else {
            format!("Some({max})")
        };
        w!(
            self.out,
            "        check_count(self.{}.len(), {min}, {mx}, {})?;",
            ident(f.ident()),
            lit(&format!("{}.{what}", r.name))
        );
    }

    /// Writes a record's `read_xml`: its attributes, then its text or its
    /// child elements, checked against the content model.
    ///
    /// # Arguments
    ///
    /// * `r` - The record.
    fn read_fn(&mut self, r: &Record) {
        let o = &mut self.out;
        w!(
            o,
            "    fn read_xml<'a>(r: &mut Reader<'a>, tag: &Tag<'a>) -> \
             Result<Self> {{"
        );
        w!(o, "        let mut v = Self::default();");
        w!(o, "        v.at = Pos::of(tag);");
        for a in r.attrs.iter().filter(|a| a.required) {
            w!(o, "        let mut seen_{} = false;", a.ident);
        }
        w!(o, "        for a in tag.attrs() {{");
        if !r.attrs.is_empty() {
            w!(o, "            let (k, raw) = a?;");
            w!(o, "            match k {{");
            for a in &r.attrs {
                let f = ident(&a.ident);
                if a.required {
                    w!(o, "                {} => {{", lit(&a.xml));
                    w!(
                        o,
                        "                    v.{f} = {};",
                        read_attr(&self.b.schema, &a.ty)
                    );
                    w!(o, "                    seen_{} = true;", a.ident);
                    w!(o, "                }}");
                } else {
                    w!(
                        o,
                        "                {} => v.{f} = Some({}),",
                        lit(&a.xml),
                        read_attr(&self.b.schema, &a.ty)
                    );
                }
            }
            w!(o, "                _ => r.unknown_attr(tag, k)?,");
            w!(o, "            }}");
        } else {
            w!(o, "            let (k, _) = a?;");
            w!(o, "            r.unknown_attr(tag, k)?;");
        }
        w!(o, "        }}");
        for a in r.attrs.iter().filter(|a| a.required) {
            w!(o, "        if !seen_{} {{", a.ident);
            w!(
                o,
                "            return Err(r.missing_attr(tag, {}));",
                lit(&a.xml)
            );
            w!(o, "        }}");
        }
        if let Some(t) = &r.text {
            w!(
                o,
                "        v.{} = {};",
                ident(&t.ident),
                read_text(&self.b.schema, &t.ty)
            );
            w!(o, "        Ok(v)");
            w!(o, "    }}");
            return;
        }
        for f in &r.content {
            let name = ident(f.ident());
            match f {
                ContentField::Elem(e) => {
                    let x = lit(&e.xml);
                    let rd = read_value(&self.b.schema, &e.ty);
                    match e.card {
                        Card::One => {
                            w!(o, "        if r.peek_child()? != Some({x}) {{");
                            w!(o, "            return Err(r.expected({x}));");
                            w!(o, "        }}");
                            w!(o, "        v.{name} = {rd};");
                        }
                        Card::Opt => {
                            w!(o, "        if r.peek_child()? == Some({x}) {{");
                            w!(o, "            v.{name} = Some({rd});");
                            w!(o, "        }}");
                        }
                        Card::Many => {
                            let mut cond =
                                format!("r.peek_child()? == Some({x})");
                            if e.max != UNBOUNDED {
                                cond = format!(
                                    "v.{name}.len() < {} && {cond}",
                                    e.max
                                );
                            }
                            w!(o, "        while {cond} {{");
                            w!(o, "            v.{name}.push({rd});");
                            w!(o, "        }}");
                            if e.min > 0 {
                                too_few(o, &name, &x, e.min);
                            }
                        }
                    }
                }
                ContentField::Choice(cf) => {
                    let c = &cf.choice;
                    let mut rd = format!("{c}::read_xml(r)?");
                    if cf.boxed {
                        rd = format!("Box::new({rd})");
                    }
                    match cf.card {
                        Card::One => w!(o, "        v.{name} = {rd};"),
                        Card::Opt => {
                            w!(
                                o,
                                "        if \
                                 r.peek_child()?.is_some_and({c}::accepts) {{"
                            );
                            w!(o, "            v.{name} = Some({rd});");
                            w!(o, "        }}");
                        }
                        Card::Many => {
                            let mut cond = format!(
                                "r.peek_child()?.is_some_and({c}::accepts)"
                            );
                            if cf.max != UNBOUNDED {
                                cond = format!(
                                    "v.{name}.len() < {} && {cond}",
                                    cf.max
                                );
                            }
                            w!(o, "        while {cond} {{");
                            w!(o, "            v.{name}.push({rd});");
                            w!(o, "        }}");
                            if cf.min > 0 {
                                let names: Vec<&str> = self
                                    .b
                                    .choice(cf)
                                    .variants
                                    .iter()
                                    .map(|v| v.xml.as_str())
                                    .collect();
                                let what = lit(&names.join("|"));
                                too_few(o, &name, &what, cf.min);
                            }
                        }
                    }
                }
            }
        }
        w!(o, "        r.close()?;");
        w!(o, "        Ok(v)");
        w!(o, "    }}");
    }

    // -- choices --------------------------------------------------------

    /// Writes the enum for a `<choice>` and its methods.
    ///
    /// # Arguments
    ///
    /// * `c` - The choice.
    fn choice(&mut self, c: &ChoiceType) {
        let how = self.fails.get(&c.name).copied();
        let read_by_handler = self.handled_choices.contains(&c.name);
        let o = &mut self.out;
        w!(o, "/// Alternatives of a `<choice>` in [`{}`].", c.owner);
        w!(o, "#[derive(Debug, Clone, PartialEq)]");
        w!(o, "pub enum {} {{", c.name);
        for v in &c.variants {
            o.add(doc(&v.doc, "    "));
            let t = base_type(&v.ty);
            let t = if v.boxed { format!("Box<{t}>") } else { t };
            w!(o, "    {}({t}),", v.ident);
        }
        w!(o, "}}");
        w!(o);
        let d = &c.variants[c.default_variant];
        w!(o, "impl Default for {} {{", c.name);
        w!(o, "    fn default() -> Self {{");
        w!(o, "        Self::{}(Default::default())", d.ident);
        w!(o, "    }}");
        w!(o, "}}");
        w!(o);
        let names: Vec<String> =
            c.variants.iter().map(|v| lit(&v.xml)).collect();
        let names = names.join(" | ");
        let alts = docs::choice_names(c, code, "or");
        let ind = "    ";
        w!(o, "impl {} {{", c.name);
        o.add(docs::rust(
            &format!(
                "Says whether an element named `name` starts an alternative \
                 of the `<choice>` in [`{}`].",
                c.owner
            ),
            &[("name", "An element's local name.")],
            Some(&format!("`true` if `name` is {alts}; otherwise `false`.")),
            None,
            ind,
        ));
        w!(o, "    pub fn accepts(name: &str) -> bool {{");
        w!(o, "        matches!(name, {names})");
        w!(o, "    }}");
        w!(o);
        o.add(docs::rust(
            "Gives the element name of the selected alternative.",
            &[],
            Some(&format!("The name: {alts}.")),
            None,
            ind,
        ));
        w!(o, "    pub fn xml_name(&self) -> &'static str {{");
        w!(o, "        match self {{");
        for v in &c.variants {
            w!(o, "            Self::{}(_) => {},", v.ident, lit(&v.xml));
        }
        w!(o, "        }}");
        w!(o, "    }}");
        w!(o);
        let errors = match how {
            Some(how) => format!(
                "An error {}.",
                docs::write_error(how, "the alternative")
            ),
            None => "Never fails; it returns a `Result` as the writers of \
                     other choices do."
                .to_string(),
        };
        o.add(docs::rust(
            &format!("Writes the selected alternative as its element, {alts}."),
            &[("w", "The writer that receives the XML.")],
            None,
            Some(&errors),
            ind,
        ));
        w!(
            o,
            "    pub fn write_xml(&self, w: &mut Writer<'_>) -> Result<()> {{"
        );
        w!(o, "        match self {{");
        for v in &c.variants {
            if v.ty.complex().is_some() {
                w!(
                    o,
                    "            Self::{}(v) => v.write_xml(w, {})?,",
                    v.ident,
                    lit(&v.xml)
                );
            } else {
                w!(
                    o,
                    "            Self::{}(v) => w.leaf({}, v),",
                    v.ident,
                    lit(&v.xml)
                );
            }
        }
        w!(o, "        }}");
        w!(o, "        Ok(())");
        w!(o, "    }}");
        w!(o);
        o.add(docs::rust(
            &format!(
                "Reads the alternative that the reader's next child element \
                 starts, which must be {alts}."
            ),
            &[(
                "r",
                "The reader, positioned before the child element; it is left \
                 after the child's end tag.",
            )],
            Some("The alternative read."),
            Some(&format!(
                "An error if there is no next child or it is none of {}, if \
                 the alternative's element is invalid (see the `read_xml` of \
                 its type) or if the XML is malformed.",
                docs::choice_names(c, code, "and")
            )),
            ind,
        ));
        w!(
            o,
            "    pub fn read_xml(r: &mut Reader<'_>) -> Result<Self> {{"
        );
        if read_by_handler {
            w!(
                o,
                "        Ok(Self::from(handler::read_{}(r, &mut \
                 handler::Tree)?))",
                snake(&c.name)
            );
            w!(o, "    }}");
            w!(o, "}}");
            w!(o);
            return;
        }
        w!(o, "        Ok(match r.peek_child()? {{");
        for v in &c.variants {
            w!(
                o,
                "            Some({}) => Self::{}({}),",
                lit(&v.xml),
                v.ident,
                read_value(&self.b.schema, &v.ty)
            );
        }
        let all: Vec<&str> =
            c.variants.iter().map(|v| v.xml.as_str()).collect();
        w!(
            o,
            "            _ => return Err(r.expected({})),",
            lit(&all.join("|"))
        );
        w!(o, "        }})");
        w!(o, "    }}");
        w!(o, "}}");
        w!(o);
    }
}

/// Writes the check that a repeated field read at least as many items as
/// the schema needs.
///
/// # Arguments
///
/// * `o`    - Where the lines go.
/// * `name` - The field's identifier.
/// * `what` - The literal that names the field's elements.
/// * `min`  - The fewest items allowed.
fn too_few(o: &mut Lines, name: &str, what: &str, min: i64) {
    w!(o, "        if v.{name}.len() < {min} {{");
    w!(o, "            let n = v.{name}.len();");
    w!(o, "            return Err(r.too_few({what}, {min}, n));");
    w!(o, "        }}");
}

/// Writes the Rust module for a binding.
///
/// # Arguments
///
/// * `b` - The binding.
///
/// # Returns
///
/// The module's text, before rustfmt lays it out.
///
/// # Errors
///
/// Fails if two element types have the same snake-case name, so that
/// their callbacks would clash.
pub fn emit(b: &Binding) -> Result<String, Error> {
    let handler = HandlerEmitter::new(b)?;
    let mut e = RustEmitter {
        b,
        out: Lines::default(),
        fails: docs::write_failures(b, false, true),
        handled: handler.records.iter().cloned().collect(),
        handled_choices: handler.choices.iter().cloned().collect(),
    };
    e.emit();
    e.out.add(handler.emit());
    Ok(e.out.text())
}

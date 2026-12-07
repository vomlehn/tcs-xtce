//! Writes the C binding of the XTCE tree, which libtcsxtce-parse gives C
//! and C++: a C struct for each element type a document can hold, a C
//! struct for each `<choice>` they hold, the values of each enumerated
//! simple type, and a table of callbacks, one for each element type.
//!
//! Two files are written from the same description of each field:
//!
//! - the Rust of tcsxtce-parse-c's `generated` module ([`emit_rust`]):
//!   the structs as safer_ffi lays them out, the handler that makes them
//!   while tcsxtce-parse reads a document, calling the callbacks, and the
//!   conversion of a C tree back to tcsxtce-parse's, which writes XML;
//! - the C declarations of the same structs ([`emit_header`]), which go
//!   between two marker lines of `cpp/include/tcsxtce.h` ([`splice`]).
//!
//! A struct holds its fields by value where it holds exactly one, and
//! through a pointer where it holds one that may be absent, or that the
//! Rust binding boxes to break a cycle. Repeated fields are a pointer and
//! a count. Strings are NUL-terminated UTF-8; an absent optional value is
//! a NULL pointer. A choice is a struct of a `kind`, saying which
//! alternative it holds, and a pointer for each alternative, all NULL but
//! that one.
//!
//! safer_ffi can't lay out types that hold themselves, so every pointer to
//! a struct goes through a Rust wrapper of it (in the module `o`), which
//! safer_ffi treats as opaque: it has the struct's layout, and its C name
//! is the struct's with `__ref` after it, which `make tcsxtce-h-check`
//! takes to be the struct's.

use std::collections::{BTreeSet, HashSet};

use crate::binding::{snake, Binding, Card, ChoiceType, ContentField, Record};
use crate::docs;
use crate::emit_rust::{enum_idents, ident as rust_ident};
use crate::emit_rust_handler::HandlerEmitter;
use crate::model::{Kind, TypeRef, UNBOUNDED};
use crate::{header_lines, Error, Lines};

/// The keywords of C and C++, and the names their standard headers
/// define as macros, which a member can't be named.
const C_KEYWORDS: &[&str] = &[
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "assert",
    "auto",
    "bitand",
    "bitor",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "char16_t",
    "char32_t",
    "char8_t",
    "class",
    "co_await",
    "co_return",
    "co_yield",
    "compl",
    "complex",
    "concept",
    "const",
    "const_cast",
    "consteval",
    "constexpr",
    "constinit",
    "continue",
    "decltype",
    "default",
    "delete",
    "do",
    "double",
    "dynamic_cast",
    "else",
    "enum",
    "errno",
    "explicit",
    "export",
    "extern",
    "false",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "imaginary",
    "inline",
    "int",
    "long",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "nullptr",
    "operator",
    "or",
    "or_eq",
    "private",
    "protected",
    "public",
    "register",
    "reinterpret_cast",
    "requires",
    "restrict",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "static_assert",
    "static_cast",
    "struct",
    "switch",
    "template",
    "this",
    "thread_local",
    "throw",
    "true",
    "try",
    "typedef",
    "typeid",
    "typename",
    "union",
    "unsigned",
    "using",
    "virtual",
    "void",
    "volatile",
    "wchar_t",
    "while",
    "xor",
    "xor_eq",
];

/// The marker line before the generated declarations in `tcsxtce.h`.
pub const BEGIN: &str = "/* @generated-begin: the XTCE tree (make generate) */";
/// The marker line after them.
pub const END: &str = "/* @generated-end: the XTCE tree */";

/// Gives the C name of a record, choice or enumeration.
///
/// # Arguments
///
/// * `name` - Its schema name.
///
/// # Returns
///
/// `xtce_` and the name in snake case.
pub fn cname(name: &str) -> String {
    format!("xtce_{}", snake(name))
}

/// Gives the name of a member, which is the same in C and Rust.
///
/// # Arguments
///
/// * `name` - The field's name in the binding, in snake case.
///
/// # Returns
///
/// The name, with `_` after it if it is a keyword of Rust, C or C++.
pub fn member(name: &str) -> String {
    let r = rust_ident(name);
    if C_KEYWORDS.contains(&r.as_str()) {
        format!("{r}_")
    } else {
        r
    }
}

/// Gives the name of a constant: in upper case.
///
/// # Arguments
///
/// * `parts` - The words, each in snake case.
///
/// # Returns
///
/// `XTCE_` and the words, joined by `_`, in upper case.
fn constant(parts: &[&str]) -> String {
    format!("XTCE_{}", parts.join("_").to_uppercase())
}

/// What one value of a field is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Val<'b> {
    /// A builtin scalar.
    Scalar(Kind),
    /// A value of an enumerated simple type, by name.
    Enum(&'b str),
    /// An element of a complex type, by its record's name.
    Record(&'b str),
    /// An alternative of a `<choice>`, by the choice's name.
    Choice(&'b str),
}

impl<'b> Val<'b> {
    /// Gives the value of a schema type.
    ///
    /// # Arguments
    ///
    /// * `t` - The type.
    ///
    /// # Returns
    ///
    /// The value.
    fn of(t: &'b TypeRef) -> Self {
        match t {
            TypeRef::Scalar(s) => Val::Scalar(s.kind),
            TypeRef::Enum(n) => Val::Enum(n),
            TypeRef::Complex(n) => Val::Record(n),
        }
    }

    /// Says whether a value is a struct: a record's or a choice's.
    ///
    /// # Returns
    ///
    /// Whether it is.
    fn is_struct(self) -> bool {
        matches!(self, Val::Record(_) | Val::Choice(_))
    }

    /// Gives the Rust type of one value in a C struct, unwrapped.
    ///
    /// # Returns
    ///
    /// The type.
    fn rust(self) -> String {
        match self {
            Val::Scalar(Kind::String) => "char_p::Box".to_string(),
            Val::Scalar(k) => prim(k).0.to_string(),
            Val::Enum(n) | Val::Record(n) | Val::Choice(n) => cname(n),
        }
    }

    /// Gives the C type of one value.
    ///
    /// # Returns
    ///
    /// The type.
    fn c(self) -> String {
        match self {
            Val::Scalar(Kind::String) => "char*".to_string(),
            Val::Scalar(k) => prim(k).1.to_string(),
            Val::Enum(n) | Val::Record(n) | Val::Choice(n) => cname(n),
        }
    }
}

/// Gives the Rust and C types of a scalar other than a string.
///
/// # Arguments
///
/// * `k` - The scalar's kind.
///
/// # Returns
///
/// The Rust type and the C type.
fn prim(k: Kind) -> (&'static str, &'static str) {
    match k {
        Kind::String => ("char_p::Box", "char*"),
        Kind::Bool => ("bool", "bool"),
        Kind::Int => ("i32", "int32_t"),
        Kind::Long => ("i64", "int64_t"),
        Kind::UShort => ("u16", "uint16_t"),
        Kind::Double => ("f64", "double"),
    }
}

/// One field of a record's C struct.
#[derive(Debug, Clone)]
struct Field<'b> {
    /// Its member's name in C and Rust.
    name: String,
    /// The name of the field in tcsxtce-parse's struct and its parts.
    rust: String,
    /// What each value is.
    val: Val<'b>,
    /// How many there are.
    card: Card,
    /// Whether the C struct holds its one value through a pointer, as
    /// tcsxtce-parse's boxes it.
    boxed: bool,
    /// Whether tcsxtce-parse's struct boxes each value.
    rbox: bool,
    /// What it is, for its comment.
    doc: String,
}

impl Field<'_> {
    /// Gives the Rust type of the member.
    ///
    /// # Returns
    ///
    /// The type.
    fn rust_type(&self) -> String {
        let one = self.val.rust();
        let wrapped = if self.val.is_struct() {
            format!("o::{one}")
        } else {
            one.clone()
        };
        match self.card {
            Card::One if self.boxed => format!("repr_c::Box<{wrapped}>"),
            Card::One => one,
            Card::Opt if self.val == Val::Scalar(Kind::String) => {
                "Option<char_p::Box>".to_string()
            }
            Card::Opt => format!("Option<repr_c::Box<{wrapped}>>"),
            Card::Many => format!("c_slice::Box<{wrapped}>"),
        }
    }

    /// Gives the C declarations of the member: one, or a pointer and a
    /// count for a repeated field.
    ///
    /// # Returns
    ///
    /// Each member's type and name.
    fn c_members(&self) -> Vec<(String, String)> {
        let one = self.val.c();
        let pointer = self.boxed
            || self.card == Card::Opt && self.val != Val::Scalar(Kind::String);
        match self.card {
            Card::Many => vec![
                (format!("{one}*"), self.name.clone()),
                ("size_t".to_string(), format!("{}_len", self.name)),
            ],
            _ if pointer => vec![(format!("{one}*"), self.name.clone())],
            _ => vec![(one, self.name.clone())],
        }
    }

    /// Gives the expression that makes the member from the field of a
    /// record's parts, `p`, read with the C tree's handler.
    ///
    /// # Returns
    ///
    /// The expression, which may use `?`.
    fn from_parts(&self) -> String {
        let x = format!("p.{}", self.rust);
        let wrap = |v: &str| match self.val {
            Val::Record(n) | Val::Choice(n) => {
                format!("bx(o::{}({v}))", cname(n))
            }
            _ => format!("bx({v})"),
        };
        // Makes one value of the member from one of the parts'.
        let make = |v: &str| match self.val {
            Val::Scalar(Kind::String) => format!("cs({v})?"),
            Val::Enum(_) => format!("{v} as i32"),
            Val::Choice(n) => format!("mk_{}({v})?", snake(n)),
            _ => v.to_string(),
        };
        match self.card {
            Card::One if self.boxed => wrap(&make(&x)),
            Card::One => make(&x),
            Card::Opt => match self.val {
                Val::Scalar(Kind::String) => {
                    format!("{x}.map(cs).transpose()?")
                }
                Val::Choice(_) => format!(
                    "{x}.map(|v| Ok::<_, Error>({})).transpose()?",
                    wrap(&make("v"))
                ),
                _ => format!("{x}.map(|v| {})", wrap(&make("v"))),
            },
            Card::Many => match self.val {
                Val::Scalar(Kind::String) => format!("strs({x})?"),
                Val::Scalar(_) => format!("{x}.into_boxed_slice().into()"),
                Val::Enum(_) => format!("sl({x}, |v| v as i32)"),
                Val::Record(n) => format!("sl({x}, o::{})", cname(n)),
                Val::Choice(n) => format!(
                    "sl({x}.into_iter().map(mk_{}).collect::<Result<_>>()?, \
                     o::{})",
                    snake(n),
                    cname(n)
                ),
            },
        }
    }

    /// Gives the expression that makes tcsxtce-parse's field from the
    /// member of a C struct, `c`.
    ///
    /// # Returns
    ///
    /// The expression, which may use `?`.
    fn to_rust(&self) -> String {
        let x = format!("c.{}", self.name);
        // Makes tcsxtce-parse's value from a reference to one in C, of
        // the member's type unwrapped.
        let make = |v: &str| -> String {
            let r = match self.val {
                Val::Scalar(Kind::String) => format!("rs({v})"),
                Val::Scalar(_) => return format!("*{v}"),
                Val::Enum(n) => format!(
                    "en(*{v}, tp::{n}::ALL, {})",
                    crate::emit_rust::lit(n)
                ),
                Val::Record(n) | Val::Choice(n) => {
                    format!("rs_{}({v})", snake(n))
                }
            };
            if self.rbox {
                format!("{r}.map(Box::new)")
            } else {
                r
            }
        };
        let inner = if self.val.is_struct() { "&v.0" } else { "v" };
        match self.card {
            Card::One => {
                let v = match (self.val, self.boxed) {
                    (Val::Scalar(Kind::String), _) => format!("&{x}"),
                    (Val::Scalar(_) | Val::Enum(_), _) => format!("&{x}"),
                    (_, true) => format!("&{x}.0"),
                    (_, false) => format!("&{x}"),
                };
                match self.val {
                    Val::Scalar(Kind::String) => format!("{}?", make(&v)),
                    Val::Scalar(_) => x,
                    _ => format!("{}?", make(&v)),
                }
            }
            Card::Opt => match self.val {
                Val::Scalar(Kind::String) => {
                    format!("{x}.as_ref().map(rs).transpose()?")
                }
                Val::Scalar(_) => format!("{x}.as_deref().copied()"),
                _ => format!(
                    "{x}.as_deref().map(|v| {}).transpose()?",
                    make(inner)
                ),
            },
            Card::Many => match self.val {
                Val::Scalar(Kind::String) => {
                    format!("{x}.iter().map(rs).collect::<Result<_>>()?")
                }
                Val::Scalar(_) => format!("{x}.to_vec()"),
                _ => format!(
                    "{x}.iter().map(|v| {}).collect::<Result<_>>()?",
                    make(inner)
                ),
            },
        }
    }
}

/// Lists the fields of a record's C struct.
///
/// # Arguments
///
/// * `b` - The binding.
/// * `r` - The record.
///
/// # Returns
///
/// The fields, in the order of tcsxtce-parse's struct.
fn fields<'b>(b: &'b Binding, r: &'b Record) -> Vec<Field<'b>> {
    let mut out = Vec::new();
    for a in &r.attrs {
        let doc = if a.doc.is_empty() {
            format!("The `{}` attribute.", a.xml)
        } else {
            a.doc.clone()
        };
        let doc = if a.required {
            doc
        } else {
            format!("{doc} NULL if it isn't given.")
        };
        out.push(Field {
            name: member(&a.ident),
            rust: rust_ident(&a.ident),
            val: Val::of(&a.ty),
            card: if a.required { Card::One } else { Card::Opt },
            boxed: false,
            rbox: false,
            doc,
        });
    }
    if let Some(t) = &r.text {
        out.push(Field {
            name: member(&t.ident),
            rust: rust_ident(&t.ident),
            val: Val::Scalar(t.ty.kind),
            card: Card::One,
            boxed: false,
            rbox: false,
            doc: "The element's text.".to_string(),
        });
    }
    for f in &r.content {
        let (val, doc) = match f {
            ContentField::Elem(e) => {
                let doc = if e.doc.is_empty() {
                    format!("The `{}` element.", e.xml)
                } else {
                    e.doc.clone()
                };
                (Val::of(&e.ty), doc)
            }
            ContentField::Choice(c) => {
                let alts =
                    docs::choice_names(b.choice(c), |s| format!("`{s}`"), "or");
                (Val::Choice(&c.choice), format!("One of: {alts}."))
            }
        };
        let (card, min, max) = f.occurs();
        let doc = match card {
            Card::One => doc,
            Card::Opt => format!("{doc} NULL if there is none."),
            Card::Many => format!(
                "{doc} {}, `{}_len` of them.",
                count(min, max),
                member(f.ident())
            ),
        };
        out.push(Field {
            name: member(f.ident()),
            rust: rust_ident(f.ident()),
            val,
            card,
            boxed: f.boxed() && card == Card::One,
            rbox: f.boxed(),
            doc,
        });
    }
    out
}

/// Says how many times a repeated field may occur.
///
/// # Arguments
///
/// * `min` - The fewest.
/// * `max` - The most, or [`UNBOUNDED`].
///
/// # Returns
///
/// The phrase, capitalized.
fn count(min: i64, max: i64) -> String {
    match (min, max) {
        (0, UNBOUNDED) => "Any number".to_string(),
        (m, UNBOUNDED) => format!("At least {m}"),
        (m, x) => format!("From {m} to {x}"),
    }
}

/// The alternatives of a choice, as its C struct holds them.
#[derive(Debug, Clone)]
struct Alt<'b> {
    /// Its member's name, in C and Rust.
    name: String,
    /// Its variant's name in tcsxtce-parse's enum and its parts.
    ident: String,
    /// What its value is.
    val: Val<'b>,
    /// Whether tcsxtce-parse's enum boxes it.
    boxed: bool,
    /// Its kind's constant.
    kind: String,
    /// Its element's name.
    xml: String,
}

/// Lists the alternatives of a choice.
///
/// # Arguments
///
/// * `c` - The choice.
///
/// # Returns
///
/// The alternatives, in schema order.
fn alts(c: &ChoiceType) -> Vec<Alt<'_>> {
    c.variants
        .iter()
        .map(|v| Alt {
            name: member(&v.snake),
            ident: v.ident.clone(),
            val: Val::of(&v.ty),
            boxed: v.boxed,
            kind: constant(&[&snake(&c.name), &v.snake]),
            xml: v.xml.clone(),
        })
        .collect()
}

/// What both files are written from: the records and choices a document
/// can hold, in an order that defines what a struct holds by value
/// before the struct.
struct Plan<'b> {
    /// The binding.
    b: &'b Binding,
    /// The records and choices, dependencies first.
    order: Vec<&'b str>,
    /// The records a document can hold.
    records: HashSet<&'b str>,
    /// The enumerations their fields use, in name order.
    enums: BTreeSet<&'b str>,
    /// The records whose parts depend on the handler.
    generic: HashSet<String>,
    /// The choices whose parts depend on the handler.
    generic_choices: HashSet<String>,
}

impl<'b> Plan<'b> {
    /// Plans the C binding of a binding.
    ///
    /// # Arguments
    ///
    /// * `b` - The binding.
    ///
    /// # Returns
    ///
    /// The plan.
    ///
    /// # Errors
    ///
    /// Fails if two element types have the same snake-case name, or two
    /// constants or members would have the same name.
    fn new(b: &'b Binding) -> Result<Self, Error> {
        let h = HandlerEmitter::new(b)?;
        let records: HashSet<&str> = b
            .records
            .keys()
            .filter(|k| h.records.contains(k))
            .map(String::as_str)
            .collect();
        let choices: HashSet<&str> = b
            .choices
            .keys()
            .filter(|k| h.choices.contains(k))
            .map(String::as_str)
            .collect();
        let order: Vec<&str> = b
            .order
            .iter()
            .map(String::as_str)
            .filter(|n| records.contains(n) || choices.contains(n))
            .collect();
        let mut enums = BTreeSet::new();
        let mut used = HashSet::new();
        let mut taken = |name: String| -> Result<(), Error> {
            if used.insert(name.clone()) {
                Ok(())
            } else {
                Err(Error::Binding(format!("two C names {name}")))
            }
        };
        for n in &order {
            taken(cname(n))?;
            if let Some(r) = b.records.get(*n) {
                let mut members = HashSet::new();
                for f in fields(b, r) {
                    if let Val::Enum(e) = f.val {
                        enums.insert(e);
                    }
                    for (_, m) in f.c_members() {
                        if !members.insert(m.clone()) {
                            return Err(Error::Binding(format!(
                                "{n}: two members {m}"
                            )));
                        }
                    }
                }
            } else {
                for a in alts(&b.choices[*n]) {
                    if let Val::Enum(e) = a.val {
                        enums.insert(e);
                    }
                    taken(a.kind)?;
                }
            }
        }
        for e in &enums {
            taken(cname(e))?;
            let values = &b.schema.enums[*e].values;
            for i in enum_idents(values) {
                taken(constant(&[&snake(e), &snake(&i)]))?;
            }
        }
        Ok(Self {
            b,
            order,
            records,
            enums,
            generic: h.generic,
            generic_choices: h.generic_choices,
        })
    }

    /// Gives the type of the parts of a record or choice, read with the C
    /// tree's handler.
    ///
    /// # Arguments
    ///
    /// * `name` - The record's or choice's name.
    ///
    /// # Returns
    ///
    /// The type.
    fn parts(&self, name: &str) -> String {
        let g =
            self.generic.contains(name) || self.generic_choices.contains(name);
        format!("h::{}", HandlerEmitter::parts(name, g, "CTree<'_>"))
    }

    /// Gives the records a document can hold, in name order.
    ///
    /// # Returns
    ///
    /// Their names.
    fn records_sorted(&self) -> Vec<&'b str> {
        let mut v: Vec<&str> = self.records.iter().copied().collect();
        v.sort();
        v
    }
}

// -- Rust -------------------------------------------------------------------

/// Writes the Rust of tcsxtce-parse-c's `generated` module.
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
/// Fails as the plan does (see `Plan::new`).
pub fn emit_rust(b: &Binding) -> Result<String, Error> {
    let p = Plan::new(b)?;
    let mut o = Lines::default();
    for line in header_lines() {
        w!(o, "// {line}");
    }
    w!(o);
    w!(
        o,
        "//! The C binding of the XTCE {} tree: a C struct for each element \
         type, the handler that makes them while a document is read, and \
         the conversion of a C tree to tcsxtce-parse's.",
        b.schema.version
    );
    w!(o);
    w!(o, "#![allow(clippy::all, non_camel_case_types)]");
    w!(o);
    w!(o, "use core::ffi::{{c_int, c_void}};");
    w!(o);
    w!(o, "use safer_ffi::prelude::*;");
    w!(o, "use tcsxtce_parse::generated as tp;");
    w!(o, "use tcsxtce_parse::handler as h;");
    w!(o, "use tcsxtce_parse::{{Error, Result}};");
    w!(o);
    w!(
        o,
        "use crate::convert::{{bad_kind, bx, cs, en, rs, sl, strs}};"
    );
    w!(o, "use crate::tree::CTree;");
    w!(o);
    for (name, what, value) in [
        (
            "SCHEMA_VERSION",
            "version of the XTCE schema these types were made from",
            b.schema.version.as_str(),
        ),
        (
            "NAMESPACE",
            "XML namespace of the XTCE schema",
            b.schema.namespace.as_str(),
        ),
        (
            "ROOT_ELEMENT",
            "name of a document's root element",
            b.schema.root().0,
        ),
    ] {
        w!(o, "/// The {what}, as a C string.");
        w!(
            o,
            "pub const {name}: char_p::Ref<'static> = c!({});",
            crate::emit_rust::lit(value)
        );
    }
    w!(o);
    w!(o, "/// The C struct of a document's root element.");
    w!(o, "pub type Root = {};", cname(b.schema.root().1));
    w!(o);
    for e in &p.enums {
        rust_enum(&mut o, b, e);
    }
    for n in &p.order {
        if let Some(r) = b.records.get(*n) {
            rust_record(&mut o, &p, r);
        } else {
            rust_choice(&mut o, &p, &b.choices[*n]);
        }
    }
    rust_wrappers(&mut o, &p);
    rust_observer(&mut o, &p);
    rust_handler(&mut o, &p);
    w!(
        o,
        "/// Gives tcsxtce-parse's tree of a document from its C tree, which \
         writes it as XML."
    );
    w!(o, "///");
    w!(o, "/// # Arguments");
    w!(o, "///");
    w!(o, "/// * `c` - The C tree's root.");
    w!(o, "///");
    w!(o, "/// # Returns");
    w!(o, "///");
    w!(o, "/// tcsxtce-parse's tree.");
    w!(o, "///");
    w!(o, "/// # Errors");
    w!(o, "///");
    w!(
        o,
        "/// Fails if the C tree holds what C may not give: a string that \
         isn't UTF-8, a value that is no enumeration's, or a choice whose \
         kind doesn't match its pointers."
    );
    w!(
        o,
        "pub fn rs_root(c: &Root) -> Result<tp::{}> {{",
        b.schema.root().1
    );
    w!(o, "    rs_{}(c)", snake(b.schema.root().1));
    w!(o, "}}");
    Ok(o.text())
}

/// Writes the Rust of an enumeration: its type, and a constant for each
/// value.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `b` - The binding.
/// * `e` - The enumeration's name.
fn rust_enum(o: &mut Lines, b: &Binding, e: &str) {
    let t = &b.schema.enums[e];
    w!(
        o,
        "/// A value of the XTCE type `{e}`: one of the `{}_` constants.",
        constant(&[&snake(e)])
    );
    w!(o, "pub type {} = i32;", cname(e));
    w!(o);
    for (k, (i, v)) in enum_idents(&t.values).iter().zip(&t.values).enumerate()
    {
        w!(o, "/// `{v}`, a value of `{e}`.");
        w!(
            o,
            "pub const {}: {} = {k};",
            constant(&[&snake(e), &snake(i)]),
            cname(e)
        );
    }
    w!(o);
}

/// Writes the Rust of a record: its C struct, the function that makes it
/// from its parts, and the function that gives tcsxtce-parse's struct.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `p` - The plan.
/// * `r` - The record.
fn rust_record(o: &mut Lines, p: &Plan, r: &Record) {
    let c = cname(&r.name);
    let s = snake(&r.name);
    let fs = fields(p.b, r);
    w!(o, "/// An element of the XTCE type `{}`.", r.name);
    w!(o, "#[derive_ReprC]");
    w!(o, "#[repr(C)]");
    w!(o, "pub struct {c} {{");
    for f in &fs {
        w!(o, "    /// {}", f.doc);
        w!(o, "    pub {}: {},", f.name, f.rust_type());
    }
    if fs.is_empty() {
        w!(o, "    /// Nothing: C needs a member.");
        w!(o, "    pub unused: u8,");
    }
    w!(o, "}}");
    w!(o);
    o.add(docs::rust(
        &format!(
            "Makes the C struct of a `{}` element from its parts.",
            r.name
        ),
        &[("p", "The parts, read with the C tree's handler.")],
        Some("The struct."),
        Some("Fails if a string holds a NUL."),
        "",
    ));
    let used = if fs.is_empty() { "_p" } else { "p" };
    w!(
        o,
        "pub fn mk_{s}({used}: {}) -> Result<{c}> {{",
        p.parts(&r.name)
    );
    w!(o, "    Ok({c} {{");
    for f in &fs {
        w!(o, "        {}: {},", f.name, f.from_parts());
    }
    if fs.is_empty() {
        w!(o, "        unused: 0,");
    }
    w!(o, "    }})");
    w!(o, "}}");
    w!(o);
    o.add(docs::rust(
        &format!("Gives tcsxtce-parse's struct of a `{}` element.", r.name),
        &[("c", "The element's C struct.")],
        Some("The struct."),
        Some(
            "Fails if the struct holds a string that isn't UTF-8, a value \
             that is no enumeration's, or a choice whose kind doesn't match \
             its pointers.",
        ),
        "",
    ));
    let used = if fs.is_empty() { "_c" } else { "c" };
    w!(
        o,
        "pub fn rs_{s}({used}: &{c}) -> Result<tp::{}> {{",
        r.name
    );
    w!(o, "    Ok(tp::{} {{", r.name);
    // Where it was in a document: nowhere, for one built in C.
    w!(o, "        at: Default::default(),");
    for f in &fs {
        w!(o, "        {}: {},", f.rust, f.to_rust());
    }
    w!(o, "    }})");
    w!(o, "}}");
    w!(o);
}

/// Writes the Rust of a choice: its C struct, the constants of its
/// kinds, the function that makes it from its parts, and the function
/// that gives tcsxtce-parse's enum.
///
/// # Arguments
///
/// * `o`  - Where the lines go.
/// * `p`  - The plan.
/// * `ch` - The choice.
fn rust_choice(o: &mut Lines, p: &Plan, ch: &ChoiceType) {
    let c = cname(&ch.name);
    let s = snake(&ch.name);
    let alts = alts(ch);
    for (k, a) in alts.iter().enumerate() {
        w!(
            o,
            "/// The kind of a `{c}` that holds a `{}` element.",
            a.xml
        );
        w!(o, "pub const {}: u32 = {k};", a.kind);
    }
    w!(o);
    w!(
        o,
        "/// An alternative of a `<choice>` in the XTCE type `{}`.",
        ch.owner
    );
    w!(o, "#[derive_ReprC]");
    w!(o, "#[repr(C)]");
    w!(o, "pub struct {c} {{");
    w!(
        o,
        "    /// Which alternative it holds: a `{}_` constant.",
        constant(&[&s])
    );
    w!(o, "    pub kind: u32,");
    for a in &alts {
        w!(
            o,
            "    /// The `{}` element, if it is the one held; else NULL.",
            a.xml
        );
        let t = match a.val {
            Val::Scalar(Kind::String) => "Option<char_p::Box>".to_string(),
            v if v.is_struct() => {
                format!("Option<repr_c::Box<o::{}>>", v.rust())
            }
            v => format!("Option<repr_c::Box<{}>>", v.rust()),
        };
        w!(o, "    pub {}: {t},", a.name);
    }
    w!(o, "}}");
    w!(o);
    o.add(docs::rust(
        &format!(
            "Makes the C struct of an alternative of a `<choice>` in `{}` \
             from its parts.",
            ch.owner
        ),
        &[("p", "The alternative, read with the C tree's handler.")],
        Some("The struct."),
        Some("Fails if a string holds a NUL."),
        "",
    ));
    w!(
        o,
        "pub fn mk_{s}(p: {}) -> Result<{c}> {{",
        p.parts(&ch.name)
    );
    w!(o, "    let mut c = {c} {{");
    w!(o, "        kind: 0,");
    for a in &alts {
        w!(o, "        {}: None,", a.name);
    }
    w!(o, "    }};");
    w!(o, "    match p {{");
    for (k, a) in alts.iter().enumerate() {
        let v = match a.val {
            Val::Scalar(Kind::String) => "cs(v)?".to_string(),
            Val::Enum(_) => "bx(v as i32)".to_string(),
            Val::Record(n) | Val::Choice(n) => {
                format!("bx(o::{}(v))", cname(n))
            }
            Val::Scalar(_) => "bx(v)".to_string(),
        };
        w!(o, "        h::{}Parts::{}(v) => {{", ch.name, a.ident);
        // The kind's number: its constant's name can be too long for a
        // line.
        w!(o, "            c.kind = {k};");
        w!(o, "            c.{} = Some({v});", a.name);
        w!(o, "        }}");
    }
    w!(o, "    }}");
    w!(o, "    Ok(c)");
    w!(o, "}}");
    w!(o);
    o.add(docs::rust(
        &format!(
            "Gives tcsxtce-parse's enum of an alternative of a `<choice>` in \
             `{}`.",
            ch.owner
        ),
        &[("c", "The alternative's C struct.")],
        Some("The enum."),
        Some(
            "Fails if the kind is none of the choice's, its pointer is NULL, \
             or what it points to is invalid.",
        ),
        "",
    ));
    w!(o, "pub fn rs_{s}(c: &{c}) -> Result<tp::{}> {{", ch.name);
    w!(
        o,
        "    let none = || bad_kind({}, c.kind);",
        crate::emit_rust::lit(&c)
    );
    // Each variant's path is short, so that every line fits.
    w!(o, "    use tp::{} as T;", ch.name);
    w!(o, "    Ok(match c.kind {{");
    for (k, a) in alts.iter().enumerate() {
        let v = match a.val {
            Val::Scalar(Kind::String) => "rs(v)?".to_string(),
            Val::Scalar(_) => "*v".to_string(),
            Val::Enum(n) => {
                format!("en(*v, tp::{n}::ALL, {})?", crate::emit_rust::lit(n))
            }
            Val::Record(n) | Val::Choice(n) => {
                format!("rs_{}(&v.0)?", snake(n))
            }
        };
        let v = if a.boxed { format!("Box::new({v})") } else { v };
        let get = if a.val == Val::Scalar(Kind::String) {
            "as_ref"
        } else {
            "as_deref"
        };
        w!(o, "        {k} => match c.{}.{get}() {{", a.name);
        w!(o, "            Some(v) => T::{}({v}),", a.ident);
        w!(o, "            None => return Err(none()),");
        w!(o, "        }},");
    }
    w!(o, "        _ => return Err(none()),");
    w!(o, "    }})");
    w!(o, "}}");
    w!(o);
}

/// Writes the opaque wrappers through which the structs point to each
/// other, in the module `o`.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `p` - The plan.
fn rust_wrappers(o: &mut Lines, p: &Plan) {
    w!(
        o,
        "/// The structs as their pointers to each other hold them: safer_ffi \
         can't lay out a type that holds itself, so each is wrapped in a type \
         that it takes to be opaque, which has the struct's layout, and the \
         struct's C name with `__ref` after it."
    );
    w!(o, "pub mod o {{");
    for n in &p.order {
        let c = cname(n);
        w!(o, "    /// The struct `{c}`, as a pointer holds it.");
        w!(o, "    #[safer_ffi::derive_ReprC(rename = \"{c}__ref\")]");
        w!(o, "    #[repr(opaque)]");
        w!(o, "    #[repr(transparent)]");
        w!(o, "    pub struct {c}(");
        w!(o, "        /// The struct.");
        w!(o, "        pub super::{c},");
        w!(o, "    );");
        w!(o);
    }
    w!(o, "}}");
    w!(o);
    w!(
        o,
        "/// Functions that have safer_ffi's header declare each struct in \
         full, which it would otherwise declare only as the opaque type its \
         pointers point to, for `make tcsxtce-h-check`: built only for the \
         check, never in the library."
    );
    w!(o, "#[cfg(feature = \"headers\")]");
    w!(o, "pub mod declare {{");
    w!(o, "    use safer_ffi::prelude::*;");
    w!(o);
    for (i, n) in p.order.iter().enumerate() {
        let c = cname(n);
        w!(o, "    /// Has safer_ffi's header declare `{c}` in full.");
        w!(o, "    ///");
        w!(o, "    /// # Arguments");
        w!(o, "    ///");
        w!(o, "    /// * `_v` - A struct, which it ignores.");
        w!(o, "    #[ffi_export]");
        w!(
            o,
            "    pub fn tcsxtce_parse_c_declare_{i}(_v: &super::{c}) {{}}"
        );
        w!(o);
    }
    w!(o, "}}");
    w!(o);
}

/// Writes the table of callbacks, one for each element type.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `p` - The plan.
fn rust_observer(o: &mut Lines, p: &Plan) {
    w!(
        o,
        "/// The callbacks that reading a document calls, one for each \
         element type, with each element's C struct as it is made, children \
         before their parents. A NULL one isn't called."
    );
    w!(o, "#[derive_ReprC]");
    w!(o, "#[repr(C)]");
    w!(o, "#[derive(Default)]");
    w!(o, "pub struct xtce_observer {{");
    for n in p.records_sorted() {
        w!(
            o,
            "    /// Sees each `{n}` element: given the context and the \
             element, it returns 0 to go on reading, or a positive status \
             that stops it."
        );
        w!(
            o,
            "    pub {}: Option<extern \"C\" fn(*mut c_void, *const {}) -> \
             c_int>,",
            member(&snake(n)),
            cname(n)
        );
    }
    w!(o, "}}");
    w!(o);
}

/// Writes the handler that makes the C structs while a document is read,
/// calling the callbacks.
///
/// # Arguments
///
/// * `o` - Where the lines go.
/// * `p` - The plan.
fn rust_handler(o: &mut Lines, p: &Plan) {
    w!(o, "impl h::Handler for CTree<'_> {{");
    for n in p.records_sorted() {
        w!(o, "    type {n} = {};", cname(n));
    }
    for n in p.records_sorted() {
        let s = snake(n);
        w!(o);
        w!(
            o,
            "    fn {s}(&mut self, parts: {}) -> Result<{}> {{",
            p.parts(n).replace("CTree<'_>", "Self"),
            cname(n)
        );
        w!(o, "        let v = mk_{s}(parts)?;");
        w!(
            o,
            "        let f = self.observer().and_then(|o| o.{});",
            member(&s)
        );
        w!(o, "        self.see(f, &v)?;");
        w!(o, "        Ok(v)");
        w!(o, "    }}");
    }
    w!(o, "}}");
    w!(o);
}

// -- C ----------------------------------------------------------------------

/// Lays out the declaration of a member, breaking it after its type if
/// it is too long.
///
/// # Arguments
///
/// * `o`    - Where the lines go.
/// * `t`    - Its type.
/// * `name` - Its name.
fn c_member(o: &mut Lines, t: &str, name: &str) {
    let line = format!("        {t} {name};");
    if line.len() <= tcs_xtce_format::wrap::WIDTH {
        o.w(line);
    } else {
        w!(o, "        {t}");
        w!(o, "                {name};");
    }
}

/// Lays out an enumeration's constant, breaking it after its name if it
/// is too long.
///
/// # Arguments
///
/// * `o`     - Where the lines go.
/// * `name`  - Its name.
/// * `value` - Its value.
fn c_constant(o: &mut Lines, name: &str, value: usize) {
    let line = format!("        {name} = {value},");
    if line.len() <= tcs_xtce_format::wrap::WIDTH {
        o.w(line);
    } else if 8 + name.len() + 2 <= tcs_xtce_format::wrap::WIDTH {
        w!(o, "        {name} =");
        w!(o, "                {value},");
    } else {
        w!(o, "        {name}");
        w!(o, "                = {value},");
    }
}

/// Writes the C declarations of the tree, without the marker lines.
///
/// # Arguments
///
/// * `b` - The binding.
///
/// # Returns
///
/// The lines.
///
/// # Errors
///
/// Fails as the plan does (see `Plan::new`).
pub fn emit_header(b: &Binding) -> Result<Vec<String>, Error> {
    let p = Plan::new(b)?;
    let mut o = Lines::default();
    let mut notice = header_lines();
    notice.push(
        "The C structs of the XTCE tree, the values of its enumerations and \
         the callbacks of reading it: see rust/tcs-xtce-binding/src/emit_c.rs."
            .to_string(),
    );
    let mut body = Vec::new();
    for line in notice {
        body.extend(docs::fill(&line, tcs_xtce_format::wrap::WIDTH - 3));
    }
    for (i, line) in body.iter().enumerate() {
        let lead = if i == 0 { "/* " } else { " * " };
        let end = if i + 1 == body.len() { " */" } else { "" };
        w!(o, "{lead}{line}{end}");
    }
    w!(o);
    w!(
        o,
        "/* The structs of the tree, declared before any holds another. */"
    );
    for n in &p.order {
        let c = cname(n);
        let line = format!("typedef struct {c} {c};");
        if line.len() <= tcs_xtce_format::wrap::WIDTH {
            o.w(line);
        } else {
            w!(o, "typedef struct {c}");
            w!(o, "        {c};");
        }
    }
    w!(o);
    for e in &p.enums {
        let t = &b.schema.enums[*e];
        o.add(docs::c_comment(
            &format!(
                "A value of the XTCE type `{e}`: one of the {}_ constants.",
                constant(&[&snake(e)])
            ),
            "",
        ));
        w!(o, "typedef int32_t {};", cname(e));
        o.add(docs::c_comment(&format!("The values of {}.", cname(e)), ""));
        w!(o, "enum {{");
        for (k, (i, v)) in
            enum_idents(&t.values).iter().zip(&t.values).enumerate()
        {
            o.add(docs::c_comment(&format!("`{v}`."), "        "));
            c_constant(&mut o, &constant(&[&snake(e), &snake(i)]), k);
        }
        w!(o, "}};");
        w!(o);
    }
    for n in &p.order {
        let c = cname(n);
        if let Some(r) = b.records.get(*n) {
            o.add(docs::c_comment(
                &format!("An element of the XTCE type `{}`.", r.name),
                "",
            ));
            w!(o, "typedef struct {c} {{");
            let fs = fields(b, r);
            for f in &fs {
                let ms = f.c_members();
                o.add(docs::c_comment(&f.doc, "        "));
                c_member(&mut o, &ms[0].0, &ms[0].1);
                if let Some((t, m)) = ms.get(1) {
                    o.add(docs::c_comment(
                        &format!("How many `{}` there are.", f.name),
                        "        ",
                    ));
                    c_member(&mut o, t, m);
                }
            }
            if fs.is_empty() {
                w!(o, "        /* Nothing: C needs a member. */");
                w!(o, "        uint8_t unused;");
            }
            w!(o, "}} {c};");
            w!(o);
        } else {
            let ch = &b.choices[*n];
            let alts = alts(ch);
            o.add(docs::c_comment(
                &format!("The kinds of a {c}: which alternative it holds."),
                "",
            ));
            w!(o, "enum {{");
            for (k, a) in alts.iter().enumerate() {
                o.add(docs::c_comment(
                    &format!("It holds a `{}` element.", a.xml),
                    "        ",
                ));
                c_constant(&mut o, &a.kind, k);
            }
            w!(o, "}};");
            o.add(docs::c_comment(
                &format!(
                    "An alternative of a `<choice>` in the XTCE type `{}`.",
                    ch.owner
                ),
                "",
            ));
            w!(o, "typedef struct {c} {{");
            o.add(docs::c_comment(
                &format!(
                    "Which alternative it holds: a {}_ constant.",
                    constant(&[&snake(&ch.name)])
                ),
                "        ",
            ));
            w!(o, "        uint32_t kind;");
            for a in &alts {
                o.add(docs::c_comment(
                    &format!(
                        "The `{}` element, if it is the one held; else NULL.",
                        a.xml
                    ),
                    "        ",
                ));
                let t = match a.val {
                    Val::Scalar(Kind::String) => "char*".to_string(),
                    v => format!("{}*", v.c()),
                };
                c_member(&mut o, &t, &a.name);
            }
            w!(o, "}} {c};");
            w!(o);
        }
    }
    o.add(docs::c_comment(
        "The callbacks that reading a document calls, one for each element \
         type, with each element's struct as it is made, children before \
         their parents.  A NULL one isn't called.  Each is given the context \
         that reading was given and the element, which it may read but not \
         keep: the element belongs to the tree being made.  It returns 0 to \
         go on reading, or a positive status, which stops it.",
        "",
    ));
    w!(o, "typedef struct xtce_observer {{");
    for n in p.records_sorted() {
        o.add(docs::c_comment(
            &format!("Sees each `{n}` element."),
            "        ",
        ));
        let m = member(&snake(n));
        let one =
            format!("        int (*{m})(void* ctx, const {}* v);", cname(n));
        if one.len() <= tcs_xtce_format::wrap::WIDTH {
            o.w(one);
        } else {
            w!(o, "        int (*{m})(void* ctx,");
            let pad = " ".repeat(16 + m.len());
            let second = format!("{pad}const {}* v);", cname(n));
            if second.len() <= tcs_xtce_format::wrap::WIDTH {
                o.w(second);
            } else {
                w!(o, "                const {}* v);", cname(n));
            }
        }
    }
    w!(o, "}} xtce_observer;");
    Ok(o.0)
}

/// Puts the C declarations of the tree between the marker lines of a
/// header, in place of what is there.
///
/// # Arguments
///
/// * `header` - The header's text.
/// * `lines`  - The declarations.
///
/// # Returns
///
/// The header's new text.
///
/// # Errors
///
/// Fails if the header hasn't each marker line once, the first first.
pub fn splice(header: &str, lines: &[String]) -> Result<String, Error> {
    let missing = || {
        Error::Binding(format!(
            "the header needs the lines {BEGIN:?} and {END:?}, in that order"
        ))
    };
    let start = header.find(BEGIN).ok_or_else(missing)?;
    let body = start + BEGIN.len();
    let end = header[body..].find(END).ok_or_else(missing)? + body;
    if header[end + END.len()..].contains(BEGIN) {
        return Err(missing());
    }
    let mut out = header[..body].to_string();
    out.push('\n');
    for line in lines {
        out.push_str(line);
        out.push('\n');
    }
    out.push_str(&header[end..]);
    Ok(out)
}

//! Writes the Rust callback interface for reading XTCE: the `handler`
//! module of the generated binding.
//!
//! The reader calls a handler once for each element it reads, bottom-up:
//! it reads the element's attributes and children, calling the handler
//! for each child first, then calls the handler for the element with its
//! parts, which hold the attributes as values and what the handler made
//! of each child. What a handler makes of each element type is its own
//! type, one associated type of the `Handler` trait for each element
//! type. The `Tree` handler makes the binding's structs, so reading a
//! document into them is reading it with `Tree`.

use std::collections::{BTreeSet, HashSet};

use crate::binding::{
    snake, upper_first, Binding, Card, ChoiceType, ContentField, Record,
};
use crate::docs;
use crate::emit_rust::{base_type, code, ident, lit, read_attr, read_value};
use crate::model::{TypeRef, UNBOUNDED};
use crate::{Error, Lines};

/// Lists the records that can occur in a document: the root's type and
/// the types of the elements in them, in name order.
///
/// # Arguments
///
/// * `b` - The binding.
///
/// # Returns
///
/// The records' names.
pub fn reachable(b: &Binding) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![b.schema.root().1.to_string()];
    while let Some(n) = stack.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        for f in &b.records[&n].content {
            match f {
                ContentField::Elem(e) => {
                    stack.extend(e.ty.complex().map(str::to_string))
                }
                ContentField::Choice(c) => stack.extend(
                    b.choice(c)
                        .variants
                        .iter()
                        .filter_map(|v| v.ty.complex().map(str::to_string)),
                ),
            }
        }
    }
    seen.into_iter().collect()
}

/// Writes the `handler` module of the Rust binding.
pub struct HandlerEmitter<'b> {
    /// The binding.
    b: &'b Binding,
    /// The module's lines so far.
    out: Lines,
    /// The records that can occur in a document, in name order.
    pub records: Vec<String>,
    /// The choices that those records hold, in name order.
    pub choices: Vec<String>,
    /// The choices whose parts depend on the handler: those with an
    /// alternative of a complex type.
    pub generic_choices: HashSet<String>,
    /// The records whose parts depend on the handler: those holding an
    /// element of a complex type, or a generic choice.
    pub generic: HashSet<String>,
}

impl<'b> HandlerEmitter<'b> {
    /// Starts the module for a binding.
    ///
    /// # Arguments
    ///
    /// * `b` - The binding.
    ///
    /// # Returns
    ///
    /// The emitter.
    ///
    /// # Errors
    ///
    /// Fails if two element types have the same snake-case name, so that
    /// their callbacks would clash.
    pub fn new(b: &'b Binding) -> Result<Self, Error> {
        let records = reachable(b);
        let names: HashSet<String> = records.iter().map(|r| snake(r)).collect();
        if names.len() != records.len() {
            return Err(Error::Binding(
                "two element types have the same snake-case name, so their \
                 callbacks would clash"
                    .to_string(),
            ));
        }
        let choices: BTreeSet<String> = records
            .iter()
            .flat_map(|r| &b.records[r].content)
            .filter_map(|f| match f {
                ContentField::Choice(c) => Some(c.choice.clone()),
                ContentField::Elem(_) => None,
            })
            .collect();
        let generic_choices: HashSet<String> = choices
            .iter()
            .filter(|c| {
                b.choices[*c]
                    .variants
                    .iter()
                    .any(|v| v.ty.complex().is_some())
            })
            .cloned()
            .collect();
        let generic = records
            .iter()
            .filter(|r| {
                b.records[*r].content.iter().any(|f| match f {
                    ContentField::Elem(e) => e.ty.complex().is_some(),
                    ContentField::Choice(c) => {
                        generic_choices.contains(&c.choice)
                    }
                })
            })
            .cloned()
            .collect();
        Ok(Self {
            b,
            out: Lines::default(),
            records,
            choices: choices.into_iter().collect(),
            generic_choices,
            generic,
        })
    }

    /// Gives the type of the parts of a record or choice.
    ///
    /// # Arguments
    ///
    /// * `name`    - The record's or choice's name.
    /// * `generic` - Whether the parts depend on the handler.
    /// * `h`       - The handler type.
    ///
    /// # Returns
    ///
    /// The Rust type.
    pub fn parts(name: &str, generic: bool, h: &str) -> String {
        if generic {
            format!("{name}Parts<{h}>")
        } else {
            format!("{name}Parts")
        }
    }

    /// Gives the type of what the reader passes for one child element.
    ///
    /// # Arguments
    ///
    /// * `t` - The element's type.
    /// * `h` - The handler type.
    ///
    /// # Returns
    ///
    /// What the handler makes of it, for a complex type; the value, for a
    /// scalar or enumerated one.
    fn value(t: &TypeRef, h: &str) -> String {
        match t {
            TypeRef::Complex(n) => format!("{h}::{n}"),
            _ => base_type(t),
        }
    }

    /// Writes the module.
    ///
    /// # Returns
    ///
    /// Its lines.
    pub fn emit(mut self) -> Vec<String> {
        let (rtag, root) = self.b.schema.root();
        for line in [
            "/// Reading XTCE with callbacks. [`parse`](handler::parse) \
             reads a",
            "/// document and calls a [`Handler`](handler::Handler) once \
             for each",
            "/// element, bottom-up: each child before its parent, whose \
             callback",
            "/// gets the element's attributes and what the handler made of \
             each",
            "/// child. A handler chooses what it makes of each element \
             type, as",
            "/// the associated types of `Handler`; \
             [`Tree`](handler::Tree) makes",
            "/// the binding's own structs.",
            "pub mod handler {",
            "    use super::*;",
            "    use crate::xml::{Pos, Reader, Result, Tag};",
            "",
        ] {
            self.out.w(line);
        }
        self.trait_();
        self.parse(root, rtag);
        let b = self.b;
        for name in &self.records.clone() {
            self.parts_struct(&b.records[name]);
            self.read_fn(&b.records[name]);
        }
        for name in &self.choices.clone() {
            self.choice_parts(&b.choices[name]);
            self.choice_read(&b.choices[name]);
        }
        self.tree();
        self.observer();
        w!(self.out, "}}");
        self.out.0
    }

    // -- the trait ------------------------------------------------------

    /// Writes the `Handler` trait.
    fn trait_(&mut self) {
        let o = &mut self.out;
        w!(
            o,
            "    /// What a reader calls for each element it reads. Each \
             associated type"
        );
        w!(
            o,
            "    /// is what the handler makes of one element type, and each \
             method"
        );
        w!(o, "    /// makes it from the element's parts.");
        w!(o, "    pub trait Handler {{");
        for name in &self.records {
            w!(
                o,
                "        /// What the handler makes of an element of type \
                 `{name}`."
            );
            w!(o, "        type {name};");
        }
        for name in &self.records {
            w!(o);
            o.add(docs::rust(
                &format!(
                    "Makes what the handler makes of an element of type \
                     `{name}`, from its parts."
                ),
                &[(
                    "parts",
                    "The element's attributes, text and what the handler made \
                     of each of its children.",
                )],
                Some("What the handler makes of the element."),
                Some(
                    "An error the handler gives; reading the document stops \
                     with it.",
                ),
                "        ",
            ));
            w!(
                o,
                "        fn {}(&mut self, parts: {}) -> Result<Self::{name}>;",
                snake(name),
                Self::parts(name, self.generic.contains(name), "Self")
            );
        }
        w!(o, "    }}");
        w!(o);
    }

    /// Writes `parse`, which reads a document with a handler.
    ///
    /// # Arguments
    ///
    /// * `root` - The root element's type.
    /// * `tag`  - The root element's name.
    fn parse(&mut self, root: &str, tag: &str) {
        let o = &mut self.out;
        o.add(docs::rust(
            &format!(
                "Reads an XTCE document, calling a handler for each element, \
                 and gives what the handler makes of its root, the `{tag}` \
                 element."
            ),
            &[
                ("bytes", "The XML text of the whole document."),
                ("h", "The handler."),
            ],
            Some("What the handler makes of the root."),
            Some(&format!(
                "An error if the XML is malformed, the document breaks the \
                 XTCE schema, which it is checked against first, or the \
                 schema isn't on this machine (see `crate::validate`), the \
                 root element is not `{tag}`, anything follows the root, or \
                 the handler gives one."
            )),
            "    ",
        ));
        w!(
            o,
            "    pub fn parse<H: Handler + ?Sized>(bytes: &[u8], h: &mut H) \
             -> Result<H::{root}> {{"
        );
        w!(o, "        let text = crate::xml::decode(bytes)?;");
        w!(
            o,
            "        let settings = crate::resolve::Resolutions::default();"
        );
        w!(
            o,
            "        crate::validate::checked(&text, &settings, None, || {{"
        );
        w!(o, "            let mut r = Reader::new(&text)?;");
        w!(o, "            let root = r.root()?;");
        w!(o, "            if root.local_name() != {} {{", lit(tag));
        w!(
            o,
            "                return Err(crate::xml::Error::new(format!("
        );
        w!(
            o,
            "                    \"root element is <{{}}>, expected <{tag}>\","
        );
        w!(o, "                    root.name");
        w!(o, "                )));");
        w!(o, "            }}");
        w!(
            o,
            "            let v = read_{}(&mut r, &root, h)?;",
            snake(root)
        );
        w!(o, "            r.finish()?;");
        w!(o, "            Ok(v)");
        w!(o, "        }})");
        w!(o, "    }}");
        w!(o);
    }

    // -- records --------------------------------------------------------

    /// Gives the type of a field of a record's parts.
    ///
    /// # Arguments
    ///
    /// * `f` - The field.
    /// * `h` - The handler type.
    ///
    /// # Returns
    ///
    /// The Rust type: what the reader passes for one item, in an `Option`
    /// or `Vec` as the field's cardinality needs.
    fn field_type(&self, f: &ContentField, h: &str) -> String {
        let t = match f {
            ContentField::Elem(e) => Self::value(&e.ty, h),
            ContentField::Choice(c) => Self::parts(
                &c.choice,
                self.generic_choices.contains(&c.choice),
                h,
            ),
        };
        match f.occurs().0 {
            Card::Opt => format!("Option<{t}>"),
            Card::Many => format!("Vec<{t}>"),
            Card::One => t,
        }
    }

    /// Writes the parts of a record, what its callback gets.
    ///
    /// # Arguments
    ///
    /// * `r` - The record.
    fn parts_struct(&mut self, r: &Record) {
        let g = self.generic.contains(&r.name);
        let mut o = std::mem::take(&mut self.out);
        w!(
            o,
            "    /// The parts of an element of type [`super::{}`]: its \
             attributes,",
            r.name
        );
        w!(
            o,
            "    /// its text, and what the handler made of each of its \
             children."
        );
        if !g {
            w!(o, "    #[derive(Debug, Clone, PartialEq)]");
        }
        let bound = if g { "<H: Handler + ?Sized>" } else { "" };
        w!(o, "    pub struct {}Parts{bound} {{", r.name);
        w!(o, "        /// Where the element starts.");
        w!(o, "        pub at: Pos,");
        for a in &r.attrs {
            w!(
                o,
                "        /// The `{}` attribute{}.",
                a.xml,
                if a.required { "" } else { ", if given" }
            );
            let t = base_type(&a.ty);
            let t = if a.required {
                t
            } else {
                format!("Option<{t}>")
            };
            w!(o, "        pub {}: {t},", ident(&a.ident));
        }
        if let Some(t) = &r.text {
            w!(o, "        /// The text content.");
            w!(
                o,
                "        pub {}: {},",
                ident(&t.ident),
                base_type(&TypeRef::Scalar(t.ty.clone()))
            );
        }
        for f in &r.content {
            let what = match f {
                ContentField::Elem(e) if e.ty.complex().is_some() => {
                    format!("what the handler made of each `{}` element", e.xml)
                }
                ContentField::Elem(e) => {
                    format!("the value of each `{}` element", e.xml)
                }
                ContentField::Choice(c) => {
                    let alts: Vec<String> = self
                        .b
                        .choice(c)
                        .variants
                        .iter()
                        .map(|v| code(&v.xml))
                        .collect();
                    format!("each alternative of: {}", alts.join(", "))
                }
            };
            w!(o, "        /// {}.", upper_first(&what));
            w!(
                o,
                "        pub {}: {},",
                ident(f.ident()),
                self.field_type(f, "H")
            );
        }
        w!(o, "    }}");
        w!(o);
        self.out = o;
    }

    /// Gives the expression that reads one child element.
    ///
    /// # Arguments
    ///
    /// * `t` - The element's type.
    ///
    /// # Returns
    ///
    /// The expression, which calls the handler for a complex type.
    fn read_item(t: &TypeRef) -> String {
        match t {
            TypeRef::Complex(n) => {
                format!("{{ let t = r.open()?; read_{}(r, &t, h)? }}", snake(n))
            }
            _ => read_value(t).to_string(),
        }
    }

    /// Writes the function that reads an element of a record's type and
    /// calls the handler for it.
    ///
    /// # Arguments
    ///
    /// * `r` - The record.
    fn read_fn(&mut self, r: &Record) {
        let s = snake(&r.name);
        let o = &mut self.out;
        o.add(docs::rust(
            &format!(
                "Reads an element of type [`super::{}`] whose start tag has \
                 just been read: its attributes, then its text or its \
                 children, calling the handler for each child and then for \
                 the element.",
                r.name
            ),
            &[
                (
                    "r",
                    "The reader, just after the start tag; the end tag is \
                     read too.",
                ),
                ("tag", "The start tag."),
                ("h", "The handler."),
            ],
            Some("What the handler makes of the element."),
            Some(
                "An error if the XML is malformed, the element breaks the \
                 schema, or the handler gives one.",
            ),
            "    ",
        ));
        w!(o, "    pub fn read_{s}<'a, H: Handler + ?Sized>(");
        w!(o, "        r: &mut Reader<'a>,");
        w!(o, "        tag: &Tag<'a>,");
        w!(o, "        h: &mut H,");
        w!(o, "    ) -> Result<H::{}> {{", r.name);
        for a in &r.attrs {
            w!(
                o,
                "        let mut a_{}: Option<{}> = None;",
                a.ident,
                base_type(&a.ty)
            );
        }
        w!(o, "        for a in tag.attrs() {{");
        if !r.attrs.is_empty() {
            w!(o, "            let (k, raw) = a?;");
            w!(o, "            match k {{");
            for a in &r.attrs {
                w!(
                    o,
                    "                {} => a_{} = Some({}),",
                    lit(&a.xml),
                    a.ident,
                    read_attr(&a.ty)
                );
            }
            w!(o, "                _ => r.unknown_attr(tag, k)?,");
            w!(o, "            }}");
        } else {
            w!(o, "            let (k, _) = a?;");
            w!(o, "            r.unknown_attr(tag, k)?;");
        }
        w!(o, "        }}");
        for a in r.attrs.iter().filter(|a| a.required) {
            w!(o, "        let Some(a_{0}) = a_{0} else {{", a.ident);
            w!(
                o,
                "            return Err(r.missing_attr(tag, {}));",
                lit(&a.xml)
            );
            w!(o, "        }};");
        }
        let mut fields: Vec<String> = vec!["at: Pos::of(tag)".to_string()];
        fields.extend(
            r.attrs
                .iter()
                .map(|a| format!("{}: a_{}", ident(&a.ident), a.ident)),
        );
        if let Some(t) = &r.text {
            w!(o, "        let text = r.read_value()?;");
            fields.push(format!("{}: text", ident(&t.ident)));
        } else {
            for f in &r.content {
                self.read_field(f);
                fields.push(format!("{}: f_{}", ident(f.ident()), f.ident()));
            }
            w!(self.out, "        r.close()?;");
        }
        let o = &mut self.out;
        w!(o, "        h.{s}({}Parts {{", r.name);
        for f in fields {
            w!(o, "            {f},");
        }
        w!(o, "        }})");
        w!(o, "    }}");
        w!(o);
    }

    /// Writes the statements that read the children of one field of a
    /// record, into the variable `f_<field>`.
    ///
    /// # Arguments
    ///
    /// * `f` - The field.
    fn read_field(&mut self, f: &ContentField) {
        let v = format!("f_{}", f.ident());
        let (item, starts, what) = match f {
            ContentField::Elem(e) => {
                let x = lit(&e.xml);
                (
                    Self::read_item(&e.ty),
                    format!("r.peek_child()? == Some({x})"),
                    x,
                )
            }
            ContentField::Choice(c) => {
                let alts: Vec<&str> = self
                    .b
                    .choice(c)
                    .variants
                    .iter()
                    .map(|a| a.xml.as_str())
                    .collect();
                (
                    format!("read_{}(r, h)?", snake(&c.choice)),
                    format!(
                        "r.peek_child()?.is_some_and(super::{}::accepts)",
                        c.choice
                    ),
                    lit(&alts.join("|")),
                )
            }
        };
        let o = &mut self.out;
        let (card, min, max) = f.occurs();
        match card {
            Card::One => {
                if let ContentField::Elem(_) = f {
                    w!(o, "        if r.peek_child()? != Some({what}) {{");
                    w!(o, "            return Err(r.expected({what}));");
                    w!(o, "        }}");
                }
                w!(o, "        let {v} = {item};");
            }
            Card::Opt => {
                w!(o, "        let {v} = if {starts} {{");
                w!(o, "            Some({item})");
                w!(o, "        }} else {{");
                w!(o, "            None");
                w!(o, "        }};");
            }
            Card::Many => {
                w!(o, "        let mut {v} = Vec::new();");
                let cond = if max != UNBOUNDED {
                    format!("{v}.len() < {max} && {starts}")
                } else {
                    starts
                };
                w!(o, "        while {cond} {{");
                w!(o, "            {v}.push({item});");
                w!(o, "        }}");
                if min > 0 {
                    w!(o, "        if {v}.len() < {min} {{");
                    w!(o, "            let n = {v}.len();");
                    w!(
                        o,
                        "            return Err(r.too_few({what}, {min}, n));"
                    );
                    w!(o, "        }}");
                }
            }
        }
    }

    // -- choices --------------------------------------------------------

    /// Writes the parts of a choice: the alternative read, with what the
    /// handler made of it.
    ///
    /// # Arguments
    ///
    /// * `c` - The choice.
    fn choice_parts(&mut self, c: &ChoiceType) {
        let g = self.generic_choices.contains(&c.name);
        let o = &mut self.out;
        w!(
            o,
            "    /// The alternative of a `<choice>` in [`super::{}`] that \
             was read,",
            c.owner
        );
        w!(o, "    /// with what the handler made of its element.");
        if !g {
            w!(o, "    #[derive(Debug, Clone, PartialEq)]");
        }
        let bound = if g { "<H: Handler + ?Sized>" } else { "" };
        w!(o, "    pub enum {}Parts{bound} {{", c.name);
        for v in &c.variants {
            w!(o, "        /// A `{}` element.", v.xml);
            w!(o, "        {}({}),", v.ident, Self::value(&v.ty, "H"));
        }
        w!(o, "    }}");
        w!(o);
    }

    /// Writes the function that reads the alternative of a choice that the
    /// next child element starts.
    ///
    /// # Arguments
    ///
    /// * `c` - The choice.
    fn choice_read(&mut self, c: &ChoiceType) {
        let g = self.generic_choices.contains(&c.name);
        let alts = docs::choice_names(c, code, "or");
        let o = &mut self.out;
        o.add(docs::rust(
            &format!(
                "Reads the alternative of a `<choice>` in [`super::{}`] that \
                 the next child element starts, which must be {alts}, calling \
                 the handler for it.",
                c.owner
            ),
            &[
                (
                    "r",
                    "The reader, before the child element; it is left after \
                     the child's end tag.",
                ),
                ("h", "The handler."),
            ],
            Some("The alternative read."),
            Some(
                "An error if the next child is none of the alternatives, the \
                 XML is malformed, the element breaks the schema, or the \
                 handler gives one.",
            ),
            "    ",
        ));
        let unused = if g { "" } else { "_" };
        w!(
            o,
            "    pub fn read_{}<H: Handler + ?Sized>(",
            snake(&c.name)
        );
        w!(o, "        r: &mut Reader<'_>,");
        w!(o, "        {unused}h: &mut H,");
        w!(o, "    ) -> Result<{}> {{", Self::parts(&c.name, g, "H"));
        w!(o, "        use {}Parts as P;", c.name);
        w!(o, "        Ok(match r.peek_child()? {{");
        for v in &c.variants {
            w!(
                o,
                "            Some({}) => P::{}({}),",
                lit(&v.xml),
                v.ident,
                Self::read_item(&v.ty)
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
        w!(o);
    }

    // -- the tree -------------------------------------------------------

    /// Writes `Tree`, the handler that makes the binding's structs, and
    /// the conversions from parts to structs that it and `Observing`
    /// share.
    fn tree(&mut self) {
        let eqs: Vec<String> = self
            .records
            .iter()
            .map(|n| format!("{n} = super::{n}"))
            .collect();
        let eqs = eqs.join(", ");
        let o = &mut self.out;
        w!(
            o,
            "    /// A handler whose types are the binding's own structs, as \
             those of"
        );
        w!(o, "    /// [`Tree`] and [`Observing`] are.");
        w!(o, "    pub trait TreeTypes: Handler<{eqs}> {{}}");
        w!(o);
        w!(
            o,
            "    impl<H: Handler<{eqs}> + ?Sized> TreeTypes for H {{}}"
        );
        w!(o);
        let b = self.b;
        for name in &self.records.clone() {
            self.tree_fn(&b.records[name]);
        }
        for name in &self.choices.clone() {
            self.choice_from(&b.choices[name]);
        }
        let o = &mut self.out;
        w!(
            o,
            "    /// The handler that makes the binding's own structs: \
             reading a"
        );
        w!(
            o,
            "    /// document with it gives the tree that \
             `XmlElement::read_xml` gives."
        );
        w!(o, "    #[derive(Debug, Clone, Copy, Default)]");
        w!(o, "    pub struct Tree;");
        w!(o);
        w!(o, "    impl Handler for Tree {{");
        for name in &self.records {
            w!(o, "        type {name} = super::{name};");
        }
        for name in &self.records {
            let p = Self::parts(name, self.generic.contains(name), "Self");
            w!(o);
            w!(
                o,
                "        fn {}(&mut self, parts: {p}) -> Result<super::{name}> \
                 {{",
                snake(name)
            );
            w!(o, "            Ok(tree_{}(parts))", snake(name));
            w!(o, "        }}");
        }
        w!(o, "    }}");
        w!(o);
    }

    /// Writes the function that makes a record's struct from its parts,
    /// read with a handler whose types are the binding's structs.
    ///
    /// # Arguments
    ///
    /// * `r` - The record.
    fn tree_fn(&mut self, r: &Record) {
        let g = self.generic.contains(&r.name);
        let mut o = std::mem::take(&mut self.out);
        o.add(docs::rust(
            &format!("Makes a [`super::{}`] from its parts.", r.name),
            &[(
                "parts",
                "The parts, read with a handler whose types are the \
                 binding's structs.",
            )],
            Some("The struct."),
            None,
            "    ",
        ));
        let bound = if g { "<H: TreeTypes + ?Sized>" } else { "" };
        w!(
            o,
            "    pub fn tree_{}{bound}(parts: {}) -> super::{} {{",
            snake(&r.name),
            Self::parts(&r.name, g, "H"),
            r.name
        );
        w!(o, "        super::{} {{", r.name);
        w!(o, "            at: parts.at,");
        for a in &r.attrs {
            let n = ident(&a.ident);
            w!(o, "            {n}: parts.{n},");
        }
        if let Some(t) = &r.text {
            let n = ident(&t.ident);
            w!(o, "            {n}: parts.{n},");
        }
        for f in &r.content {
            let n = ident(f.ident());
            w!(
                o,
                "            {n}: {},",
                self.convert(f, &format!("parts.{n}"))
            );
        }
        w!(o, "        }}");
        w!(o, "    }}");
        w!(o);
        self.out = o;
    }

    /// Gives the expression that turns a field of a record's parts, read
    /// with `Tree`, into the record's field.
    ///
    /// # Arguments
    ///
    /// * `f`    - The field.
    /// * `expr` - The part's expression.
    ///
    /// # Returns
    ///
    /// The expression: boxed where the field is, and a choice's parts
    /// turned into the choice.
    fn convert(&self, f: &ContentField, expr: &str) -> String {
        let (one, many) = match f {
            ContentField::Elem(e) => {
                if !e.boxed {
                    return expr.to_string();
                }
                (format!("Box::new({expr})"), "Box::new".to_string())
            }
            ContentField::Choice(c) => {
                let c = format!("super::{}::from", c.choice);
                if f.boxed() {
                    (
                        format!("Box::new({c}({expr}))"),
                        format!("|c| Box::new({c}(c))"),
                    )
                } else {
                    (format!("{c}({expr})"), c)
                }
            }
        };
        match f.occurs().0 {
            Card::One => one,
            Card::Opt => format!("{expr}.map({many})"),
            Card::Many => format!("{expr}.into_iter().map({many}).collect()"),
        }
    }

    /// Writes the conversion from a choice's parts, read with `Tree`, to
    /// the choice.
    ///
    /// # Arguments
    ///
    /// * `c` - The choice.
    fn choice_from(&mut self, c: &ChoiceType) {
        let g = self.generic_choices.contains(&c.name);
        let p = Self::parts(&c.name, g, "H");
        let bound = if g { "<H: TreeTypes + ?Sized>" } else { "" };
        let o = &mut self.out;
        w!(o, "    impl{bound} From<{p}> for super::{} {{", c.name);
        o.add(docs::rust(
            "Turns the alternative read into the choice.",
            &[(
                "p",
                "The alternative, read with a handler whose types are the \
                 binding's structs.",
            )],
            Some("The choice."),
            None,
            "        ",
        ));
        w!(o, "        fn from(p: {p}) -> Self {{");
        w!(o, "            use {}Parts as P;", c.name);
        w!(o, "            match p {{");
        for v in &c.variants {
            let val = if v.boxed { "Box::new(v)" } else { "v" };
            w!(o, "                P::{0}(v) => Self::{0}({val}),", v.ident);
        }
        w!(o, "            }}");
        w!(o, "        }}");
        w!(o, "    }}");
        w!(o);
    }

    // -- observing the tree ---------------------------------------------

    /// Writes `Observer`, callbacks with defaults that see each element of
    /// the tree as it is made, and `Observing`, the handler that calls
    /// them.
    fn observer(&mut self) {
        let o = &mut self.out;
        w!(
            o,
            "    /// Callbacks that see each element as [`Tree`] makes it, \
             children before"
        );
        w!(
            o,
            "    /// their parents. Each does nothing unless overridden, so an \
             observer"
        );
        w!(
            o,
            "    /// implements only those it needs; [`Observing`] reads with \
             one."
        );
        w!(o, "    pub trait Observer {{");
        for name in &self.records {
            w!(o);
            o.add(docs::rust(
                &format!("Sees an element of type `{name}`, just made."),
                &[("v", "The element.")],
                None,
                Some(
                    "An error the observer gives; reading the document stops \
                     with it.",
                ),
                "        ",
            ));
            w!(
                o,
                "        fn {}(&mut self, v: &super::{name}) -> Result<()> {{",
                snake(name)
            );
            w!(o, "            let _ = v;");
            w!(o, "            Ok(())");
            w!(o, "        }}");
        }
        w!(o, "    }}");
        w!(o);
        w!(
            o,
            "    /// The handler that makes the tree, as [`Tree`] does, and \
             shows each"
        );
        w!(o, "    /// element to an [`Observer`] as it is made.");
        w!(o, "    #[derive(Debug, Clone, Default)]");
        w!(o, "    pub struct Observing<O: Observer>(");
        w!(o, "        /// The observer.");
        w!(o, "        pub O,");
        w!(o, "    );");
        w!(o);
        w!(o, "    impl<O: Observer> Handler for Observing<O> {{");
        for name in &self.records {
            w!(o, "        type {name} = super::{name};");
        }
        for name in &self.records {
            let s = snake(name);
            let p = Self::parts(name, self.generic.contains(name), "Self");
            w!(o);
            w!(
                o,
                "        fn {s}(&mut self, parts: {p}) -> \
                 Result<super::{name}> {{"
            );
            w!(o, "            let v = tree_{s}(parts);");
            w!(o, "            self.0.{s}(&v)?;");
            w!(o, "            Ok(v)");
            w!(o, "        }}");
        }
        w!(o, "    }}");
        w!(o);
    }
}

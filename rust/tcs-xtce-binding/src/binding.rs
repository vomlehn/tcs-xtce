//! Maps the schema model onto language-neutral data-structure layouts.
//!
//! Every complex type becomes a record ("struct") whose fields are its
//! attributes ([`AttrField`]), its simple or mixed text content
//! ([`TextField`]), its child elements ([`ElemField`]) and its `<choice>`
//! groups ([`ChoiceField`], referring to a [`ChoiceType`]).
//!
//! Cardinalities are one of [`Card::One`] (exactly one), [`Card::Opt`]
//! (zero or one) and [`Card::Many`]. The analysis also decides which
//! value-embedded fields must be boxed to break recursive type cycles, a
//! definition order for languages that need one, and a finite default
//! value for every required field.

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use indexmap::IndexMap;
use regex::Regex;

use crate::model::{
    ComplexType, Group, Particle, ScalarRef, Schema, TypeRef, UNBOUNDED,
};
use crate::Error;

/// How many times a field occurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Card {
    /// Exactly once.
    One,
    /// Zero times or once.
    Opt,
    /// Any other number of times.
    Many,
}

/// Classifies an occurrence range.
///
/// # Arguments
///
/// * `lo` - The fewest occurrences allowed.
/// * `hi` - The most allowed, or [`UNBOUNDED`].
///
/// # Returns
///
/// `One` for exactly one, `Opt` for zero or one, otherwise `Many`.
pub fn cardinality(lo: i64, hi: i64) -> Card {
    match (lo, hi) {
        (1, 1) => Card::One,
        (_, 1) => Card::Opt,
        _ => Card::Many,
    }
}

/// Compiles a regular expression the first time it is needed.
///
/// # Arguments
///
/// * `cell` - Where the compiled expression is kept.
/// * `re`   - The expression.
///
/// # Returns
///
/// The compiled expression.
fn regex(cell: &'static OnceLock<Regex>, re: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(re).expect("valid regular expression"))
}

/// Converts an XML name to snake case.
///
/// # Arguments
///
/// * `name` - The name, in camel or Pascal case, which may hold acronyms
///            and characters that aren't allowed in identifiers.
///
/// # Returns
///
/// The name in lower case, with `_` between its words and in place of
/// each run of other characters.
pub fn snake(name: &str) -> String {
    static ACRONYM: OnceLock<Regex> = OnceLock::new();
    static WORD: OnceLock<Regex> = OnceLock::new();
    static OTHER: OnceLock<Regex> = OnceLock::new();
    let s =
        regex(&ACRONYM, "([A-Z]+)([A-Z][a-z])").replace_all(name, "${1}_${2}");
    let s = regex(&WORD, "([a-z0-9])([A-Z])").replace_all(&s, "${1}_${2}");
    let s = regex(&OTHER, "[^A-Za-z0-9]+").replace_all(&s, "_");
    s.trim_matches('_').to_lowercase()
}

/// Gives a string with its first character in upper case.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The string, capitalized.
pub fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// Makes an identifier for an enumeration value, keeping its spelling
/// recognisable.
///
/// # Arguments
///
/// * `value` - The value as the schema spells it.
///
/// # Returns
///
/// Its alphanumeric parts, each capitalized, joined with `_` where digits
/// would otherwise run together; `V` before a leading digit, and `Empty`
/// for a value with no alphanumeric characters.
pub fn pascal_ident(value: &str) -> String {
    let parts: Vec<&str> = value
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    let Some(first) = parts.first() else {
        return "Empty".to_string();
    };
    let mut out = upper_first(first);
    for p in &parts[1..] {
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        if digit(p.chars().next()) || digit(out.chars().last()) {
            out.push('_');
        }
        out += &upper_first(p);
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, 'V');
    }
    out
}

/// A record's field for an attribute.
#[derive(Debug, Clone, PartialEq)]
pub struct AttrField {
    /// The field's name.
    pub ident: String,
    /// The attribute's XML name.
    pub xml: String,
    /// Its type.
    pub ty: TypeRef,
    /// Whether it must be given.
    pub required: bool,
    /// The schema's default, if any.
    pub default: Option<String>,
    /// Its description.
    pub doc: String,
}

/// A record's field for its text content.
#[derive(Debug, Clone, PartialEq)]
pub struct TextField {
    /// The field's name.
    pub ident: String,
    /// The text's type.
    pub ty: ScalarRef,
}

/// A record's field for a child element.
#[derive(Debug, Clone, PartialEq)]
pub struct ElemField {
    /// The field's name.
    pub ident: String,
    /// The element's XML name.
    pub xml: String,
    /// Its type.
    pub ty: TypeRef,
    /// How many times it occurs.
    pub card: Card,
    /// The fewest times it occurs.
    pub min: i64,
    /// The most times it occurs, or [`UNBOUNDED`].
    pub max: i64,
    /// Whether each value is boxed, to break a type cycle.
    pub boxed: bool,
    /// Its description.
    pub doc: String,
    /// Its fixed value, if the schema gives one.
    pub fixed: Option<String>,
}

/// An alternative of a `<choice>`.
#[derive(Debug, Clone, PartialEq)]
pub struct Variant {
    /// Its name in Pascal case.
    pub ident: String,
    /// Its name in snake case.
    pub snake: String,
    /// Its element's XML name.
    pub xml: String,
    /// Its element's type.
    pub ty: TypeRef,
    /// Whether its value is boxed, to break a type cycle.
    pub boxed: bool,
    /// Its description.
    pub doc: String,
    /// Its fixed value, if the schema gives one.
    pub fixed: Option<String>,
}

/// A `<choice>` group, which has a type of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceType {
    /// The choice's type name.
    pub name: String,
    /// The name of the record it is in.
    pub owner: String,
    /// Its alternatives, in schema order.
    pub variants: Vec<Variant>,
    /// The index of the alternative with the smallest default.
    pub default_variant: usize,
}

/// A record's field for a `<choice>` group.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceField {
    /// The field's name.
    pub ident: String,
    /// The name of the choice's type, in [`Binding::choices`].
    pub choice: String,
    /// How many times it occurs.
    pub card: Card,
    /// The fewest times it occurs.
    pub min: i64,
    /// The most times it occurs, or [`UNBOUNDED`].
    pub max: i64,
    /// Whether each value is boxed, to break a type cycle.
    pub boxed: bool,
}

/// A record's field for its content.
#[derive(Debug, Clone, PartialEq)]
pub enum ContentField {
    /// A child element.
    Elem(ElemField),
    /// A `<choice>` group.
    Choice(ChoiceField),
}

impl ContentField {
    /// Gives the field's name.
    ///
    /// # Returns
    ///
    /// The name.
    pub fn ident(&self) -> &str {
        match self {
            ContentField::Elem(f) => &f.ident,
            ContentField::Choice(f) => &f.ident,
        }
    }

    /// Gives the field's cardinality and bounds.
    ///
    /// # Returns
    ///
    /// Its cardinality, minOccurs and maxOccurs.
    pub fn occurs(&self) -> (Card, i64, i64) {
        match self {
            ContentField::Elem(f) => (f.card, f.min, f.max),
            ContentField::Choice(f) => (f.card, f.min, f.max),
        }
    }

    /// Says whether the field's values are boxed.
    ///
    /// # Returns
    ///
    /// Whether they are.
    pub fn boxed(&self) -> bool {
        match self {
            ContentField::Elem(f) => f.boxed,
            ContentField::Choice(f) => f.boxed,
        }
    }
}

/// The layout of one complex type.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    /// The type's name.
    pub name: String,
    /// Its description.
    pub doc: String,
    /// Whether it is abstract.
    pub abstract_: bool,
    /// Its attributes' fields.
    pub attrs: Vec<AttrField>,
    /// Its text content's field, if it has text.
    pub text: Option<TextField>,
    /// Its content's fields, in schema order.
    pub content: Vec<ContentField>,
}

/// The layouts of a whole schema.
#[derive(Debug, Clone, PartialEq)]
pub struct Binding {
    /// The schema.
    pub schema: Schema,
    /// A record for each complex type, in name order.
    pub records: IndexMap<String, Record>,
    /// Each choice, in the order the records made them.
    pub choices: IndexMap<String, ChoiceType>,
    /// The records and choices, dependencies first.
    pub order: Vec<String>,
}

impl Binding {
    /// Gives the choice that a field holds.
    ///
    /// # Arguments
    ///
    /// * `f` - The field.
    ///
    /// # Returns
    ///
    /// The choice.
    pub fn choice(&self, f: &ChoiceField) -> &ChoiceType {
        &self.choices[&f.choice]
    }
}

// -- content-model normalisation ------------------------------------------

/// Multiplies occurrence bounds, either of which may be [`UNBOUNDED`].
///
/// # Arguments
///
/// * `a` - One bound.
/// * `b` - The other.
///
/// # Returns
///
/// The product.
fn mul(a: i64, b: i64) -> i64 {
    if a == UNBOUNDED || b == UNBOUNDED {
        if a == 0 || b == 0 {
            0
        } else {
            UNBOUNDED
        }
    } else {
        a * b
    }
}

/// Simplifies a particle tree without changing the language it accepts.
///
/// Groups of the same kind that occur exactly once are spliced into their
/// parent, and a group with one item becomes that item, with its bounds
/// multiplied by the group's.
///
/// # Arguments
///
/// * `p` - The particle.
///
/// # Returns
///
/// The simplified particle.
fn normalize(p: &Particle) -> Particle {
    let (g, seq) = match p {
        Particle::Element(_) => return p.clone(),
        Particle::Sequence(g) => (g, true),
        Particle::Choice(g) => (g, false),
    };
    let mut items = Vec::new();
    for it in g.items.iter().map(normalize) {
        match it {
            Particle::Sequence(ig) if seq && ig.min == 1 && ig.max == 1 => {
                items.extend(ig.items)
            }
            Particle::Choice(ig) if !seq && ig.min == 1 && ig.max == 1 => {
                items.extend(ig.items)
            }
            it => items.push(it),
        }
    }
    if items.len() == 1 {
        let only = items.pop().expect("one item");
        let (lo, hi) = only.bounds();
        return only.with_bounds(mul(g.min, lo), mul(g.max, hi));
    }
    let g = Group {
        items,
        min: g.min,
        max: g.max,
    };
    if seq {
        Particle::Sequence(g)
    } else {
        Particle::Choice(g)
    }
}

// -- binding construction -------------------------------------------------

/// The state of building a binding.
struct Builder<'s> {
    /// The schema.
    schema: &'s Schema,
    /// The choices made so far.
    choices: IndexMap<String, ChoiceType>,
    /// The type names taken: the schema's and the choices'.
    names: HashSet<String>,
}

/// Reserves a name not yet used.
///
/// # Arguments
///
/// * `used` - The names used, to which the name is added.
/// * `base` - The name wanted.
/// * `sep`  - What goes between `base` and a number.
///
/// # Returns
///
/// `base`, or `base` followed by `sep` and the smallest number from 2 that
/// makes it unique.
fn reserve(used: &mut HashSet<String>, base: &str, sep: &str) -> String {
    let mut name = base.to_string();
    let mut n = 2;
    while used.contains(&name) {
        name = format!("{base}{sep}{n}");
        n += 1;
    }
    used.insert(name.clone());
    name
}

impl Builder<'_> {
    /// Builds the record for one complex type, and the choices in it.
    ///
    /// # Arguments
    ///
    /// * `ct` - The complex type, flattened.
    ///
    /// # Returns
    ///
    /// The record, with a field for each attribute, for text content and
    /// for each item of its top-level sequence.
    ///
    /// # Errors
    ///
    /// Fails if a choice's alternatives aren't single elements or repeat
    /// one, the content has a nested sequence, or one element of lookahead
    /// can't decode it.
    fn record(&mut self, ct: &ComplexType) -> Result<Record, Error> {
        let mut rec = Record {
            name: ct.name.clone(),
            doc: ct.doc.clone(),
            abstract_: ct.abstract_,
            attrs: Vec::new(),
            text: None,
            content: Vec::new(),
        };
        let mut used = HashSet::new();
        for a in &ct.attributes {
            let base = snake(&a.name.replace("xml:", "xml_"));
            rec.attrs.push(AttrField {
                ident: reserve(&mut used, &base, "_"),
                xml: a.name.clone(),
                ty: a.ty.clone(),
                required: a.required,
                default: a.default.clone(),
                doc: a.doc.clone(),
            });
        }
        if let Some(t) = &ct.text {
            rec.text = Some(TextField {
                ident: reserve(&mut used, "value", "_"),
                ty: t.clone(),
            });
        }
        let Some(content) = &ct.content else {
            return Ok(rec);
        };
        let items = match normalize(&Particle::Sequence(content.clone())) {
            Particle::Sequence(g) if g.min == 1 && g.max == 1 => g.items,
            p => vec![p],
        };
        let nchoices = items
            .iter()
            .filter(|i| matches!(i, Particle::Choice(_)))
            .count();
        let mut cindex = 0;
        for item in items {
            match item {
                Particle::Element(e) => {
                    rec.content.push(ContentField::Elem(ElemField {
                        ident: reserve(&mut used, &snake(&e.name), "_"),
                        xml: e.name,
                        ty: e.ty,
                        card: cardinality(e.min, e.max),
                        min: e.min,
                        max: e.max,
                        boxed: false,
                        doc: e.doc,
                        fixed: e.fixed,
                    }))
                }
                Particle::Choice(g) => {
                    cindex += 1;
                    let suffix = if nchoices == 1 {
                        String::new()
                    } else {
                        cindex.to_string()
                    };
                    let stem = ct.name.strip_suffix("Type").unwrap_or(&ct.name);
                    let name = reserve(
                        &mut self.names,
                        &format!("{stem}Choice{suffix}"),
                        "",
                    );
                    let variants = choice_variants(&ct.name, g.items)?;
                    self.choices.insert(
                        name.clone(),
                        ChoiceType {
                            name: name.clone(),
                            owner: ct.name.clone(),
                            variants,
                            default_variant: 0,
                        },
                    );
                    let card = cardinality(g.min, g.max);
                    let base = if card == Card::Many {
                        "items"
                    } else {
                        "choice"
                    };
                    rec.content.push(ContentField::Choice(ChoiceField {
                        ident: reserve(
                            &mut used,
                            &(base.to_string() + &suffix),
                            "_",
                        ),
                        choice: name,
                        card,
                        min: g.min,
                        max: g.max,
                        boxed: false,
                    }));
                }
                Particle::Sequence(_) => {
                    return Err(Error::Binding(format!(
                        "{}: nested sequences are not supported",
                        ct.name
                    )))
                }
            }
        }
        self.check_deterministic(&rec)?;
        Ok(rec)
    }

    /// Verifies that one element of lookahead is enough to decode a
    /// record's content model.
    ///
    /// # Arguments
    ///
    /// * `rec` - The record.
    ///
    /// # Errors
    ///
    /// Fails if an item may start with a name that an earlier, variably
    /// repeated item still accepts.
    fn check_deterministic(&self, rec: &Record) -> Result<(), Error> {
        // Decoding is greedy: an item with min < max keeps accepting its
        // first names, so no later item may start with one of them until
        // a fixed-count item has been read.
        let mut open: HashSet<String> = HashSet::new();
        for f in &rec.content {
            let names: Vec<String> = match f {
                ContentField::Elem(e) => vec![e.xml.clone()],
                ContentField::Choice(c) => self.choices[&c.choice]
                    .variants
                    .iter()
                    .map(|v| v.xml.clone())
                    .collect(),
            };
            let mut clash: Vec<&String> =
                names.iter().filter(|n| open.contains(*n)).collect();
            if !clash.is_empty() {
                clash.sort();
                clash.dedup();
                return Err(Error::Binding(format!(
                    "{}: ambiguous content model at {}",
                    rec.name,
                    crate::py::list(&clash)
                )));
            }
            let (_, min, max) = f.occurs();
            if min == max {
                open.clear();
            } else {
                open.extend(names);
            }
        }
        Ok(())
    }
}

/// Makes the alternatives of a `<choice>`.
///
/// # Arguments
///
/// * `owner` - The name of the complex type the choice is in.
/// * `items` - The choice's particles.
///
/// # Returns
///
/// The alternatives.
///
/// # Errors
///
/// Fails if an alternative isn't a single element, or two have the same
/// element name.
fn choice_variants(
    owner: &str,
    items: Vec<Particle>,
) -> Result<Vec<Variant>, Error> {
    let mut used = HashSet::new();
    let mut out = Vec::new();
    for v in items {
        let v = match v {
            Particle::Element(e) if e.min == 1 && e.max == 1 => e,
            _ => {
                return Err(Error::Binding(format!(
                    "{owner}: choice alternatives must be single elements"
                )))
            }
        };
        if !used.insert(v.name.clone()) {
            return Err(Error::Binding(format!(
                "{owner}: duplicate choice alternative {}",
                v.name
            )));
        }
        out.push(Variant {
            ident: upper_first(&v.name),
            snake: snake(&v.name),
            xml: v.name,
            ty: v.ty,
            boxed: false,
            doc: v.doc,
            fixed: v.fixed,
        });
    }
    Ok(out)
}

// -- analysis: boxing, ordering and defaults ------------------------------

/// What holds an edge of the type graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Holder {
    /// The content field at this index of the record.
    Field(usize),
    /// The alternative at this index of the choice.
    Variant(usize),
}

/// Lists the outgoing edges of a record or choice in the type graph.
///
/// # Arguments
///
/// * `b`    - The binding.
/// * `node` - The record's or choice's name.
///
/// # Returns
///
/// A (target, by value, holder) tuple for each complex type or choice it
/// holds: the target's name, whether it is held by value (not in a list),
/// and the field or alternative that holds it.
fn edges<'b>(b: &'b Binding, node: &str) -> Vec<(&'b str, bool, Holder)> {
    let mut out = Vec::new();
    if let Some(r) = b.records.get(node) {
        for (i, f) in r.content.iter().enumerate() {
            match f {
                ContentField::Elem(e) => {
                    if let Some(t) = e.ty.complex() {
                        out.push((t, e.card != Card::Many, Holder::Field(i)));
                    }
                }
                ContentField::Choice(c) => out.push((
                    c.choice.as_str(),
                    c.card != Card::Many,
                    Holder::Field(i),
                )),
            }
        }
    } else {
        for (i, v) in b.choices[node].variants.iter().enumerate() {
            if let Some(t) = v.ty.complex() {
                out.push((t, true, Holder::Variant(i)));
            }
        }
    }
    out
}

/// Finds the strongly connected components of the type graph, with
/// Tarjan's algorithm, iteratively.
///
/// # Arguments
///
/// * `b`     - The binding.
/// * `nodes` - The records' and choices' names, in the order to visit.
///
/// # Returns
///
/// The components, each sorted, in reverse topological order
/// (dependencies first), and each node's component.
fn tarjan(
    b: &Binding,
    nodes: &[String],
) -> (Vec<Vec<String>>, HashMap<String, usize>) {
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut low: HashMap<String, usize> = HashMap::new();
    let mut on_stack: HashSet<String> = HashSet::new();
    let mut stack: Vec<String> = Vec::new();
    let mut comp: HashMap<String, usize> = HashMap::new();
    let mut sccs: Vec<Vec<String>> = Vec::new();
    let mut counter = 0;
    for root in nodes {
        if index.contains_key(root) {
            continue;
        }
        // Each frame: the node, its edges' targets and the next to visit.
        let targets = |n: &str| -> Vec<String> {
            edges(b, n).into_iter().map(|e| e.0.to_string()).collect()
        };
        let mut work = vec![(root.clone(), targets(root), 0usize)];
        index.insert(root.clone(), counter);
        low.insert(root.clone(), counter);
        counter += 1;
        stack.push(root.clone());
        on_stack.insert(root.clone());
        while let Some((v, ws, pos)) = work.last_mut() {
            let v = v.clone();
            let mut advanced = None;
            while *pos < ws.len() {
                let w = ws[*pos].clone();
                *pos += 1;
                if !index.contains_key(&w) {
                    advanced = Some(w);
                    break;
                }
                if on_stack.contains(&w) {
                    let m = low[&v].min(index[&w]);
                    low.insert(v.clone(), m);
                }
            }
            if let Some(w) = advanced {
                index.insert(w.clone(), counter);
                low.insert(w.clone(), counter);
                counter += 1;
                stack.push(w.clone());
                on_stack.insert(w.clone());
                let t = targets(&w);
                work.push((w, t, 0));
                continue;
            }
            work.pop();
            if let Some((p, _, _)) = work.last() {
                let m = low[p].min(low[&v]);
                low.insert(p.clone(), m);
            }
            if low[&v] == index[&v] {
                let mut members = Vec::new();
                loop {
                    let w = stack.pop().expect("node on the stack");
                    on_stack.remove(&w);
                    comp.insert(w.clone(), sccs.len());
                    let done = w == v;
                    members.push(w);
                    if done {
                        break;
                    }
                }
                members.sort();
                sccs.push(members);
            }
        }
    }
    (sccs, comp)
}

/// Boxes the fields and alternatives that break recursive type cycles,
/// orders records and choices with dependencies first, and picks the
/// choices' defaults.
///
/// # Arguments
///
/// * `b` - The binding, updated in place.
///
/// # Errors
///
/// Fails if a type has no finite instance.
fn analyze(b: &mut Binding) -> Result<(), Error> {
    let mut nodes: Vec<String> = b.records.keys().cloned().collect();
    nodes.sort();
    let mut choices: Vec<String> = b.choices.keys().cloned().collect();
    choices.sort();
    nodes.extend(choices);
    let (sccs, comp) = tarjan(b, &nodes);
    // Box by-value edges that stay inside a cycle.
    let mut boxes = Vec::new();
    for n in &nodes {
        for (target, by_value, holder) in edges(b, n) {
            if by_value && comp[target] == comp[n] {
                boxes.push((n.clone(), holder));
            }
        }
    }
    for (n, holder) in boxes {
        match holder {
            Holder::Field(i) => {
                match &mut b.records.get_mut(&n).expect("record").content[i] {
                    ContentField::Elem(e) => e.boxed = true,
                    ContentField::Choice(c) => c.boxed = true,
                }
            }
            Holder::Variant(i) => {
                b.choices.get_mut(&n).expect("choice").variants[i].boxed = true
            }
        }
    }
    // Tarjan gives the components in reverse topological order:
    // dependencies first.
    b.order = sccs.into_iter().flatten().collect();
    defaults(b)
}

/// Picks, for each choice, the alternative with the smallest finite
/// default.
///
/// # Arguments
///
/// * `b` - The binding; each choice's `default_variant` is set.
///
/// # Errors
///
/// Fails if a record or choice has no finite instance.
fn defaults(b: &mut Binding) -> Result<(), Error> {
    let mut cost: IndexMap<String, f64> = b
        .records
        .keys()
        .chain(b.choices.keys())
        .map(|n| (n.clone(), f64::INFINITY))
        .collect();
    let var_cost = |cost: &IndexMap<String, f64>, v: &Variant| match &v.ty {
        TypeRef::Complex(t) => cost[t],
        _ => 1.0,
    };
    let mut changed = true;
    while changed {
        changed = false;
        for (name, r) in &b.records {
            // One, plus the minimum number of each required complex
            // element or choice times its current cost.
            let mut c = 1.0;
            for f in &r.content {
                let (_, min, _) = f.occurs();
                if min == 0 {
                    continue;
                }
                let t = match f {
                    ContentField::Elem(e) => match e.ty.complex() {
                        Some(t) => t,
                        None => continue,
                    },
                    ContentField::Choice(ch) => &ch.choice,
                };
                c += min as f64 * cost[t];
            }
            if c < cost[name] {
                cost[name] = c;
                changed = true;
            }
        }
        for (name, ch) in &b.choices {
            let c = ch
                .variants
                .iter()
                .map(|v| var_cost(&cost, v))
                .fold(f64::INFINITY, f64::min);
            if c < cost[name] {
                cost[name] = c;
                changed = true;
            }
        }
    }
    for ch in b.choices.values_mut() {
        let costs: Vec<f64> =
            ch.variants.iter().map(|v| var_cost(&cost, v)).collect();
        let least = costs.iter().copied().fold(f64::INFINITY, f64::min);
        ch.default_variant =
            costs.iter().position(|c| *c == least).unwrap_or(0);
    }
    let bad: Vec<&String> = cost
        .iter()
        .filter(|(_, c)| c.is_infinite())
        .map(|(n, _)| n)
        .collect();
    if !bad.is_empty() {
        return Err(Error::Binding(format!(
            "types without a finite instance: {}",
            crate::py::list(&bad)
        )));
    }
    Ok(())
}

/// Builds the binding for a schema: a record for every complex type, its
/// choices, and the analysis of boxing, order and defaults.
///
/// # Arguments
///
/// * `schema` - The parsed schema.
///
/// # Returns
///
/// The binding.
///
/// # Errors
///
/// Fails if the schema's content models can't be bound, or a type has no
/// finite instance.
pub fn build(schema: Schema) -> Result<Binding, Error> {
    let mut builder = Builder {
        schema: &schema,
        choices: IndexMap::new(),
        names: schema
            .complex
            .keys()
            .chain(schema.enums.keys())
            .chain(schema.simple.keys())
            .cloned()
            .collect(),
    };
    let mut records = IndexMap::new();
    for ct in builder.schema.complex.values() {
        records.insert(ct.name.clone(), builder.record(ct)?);
    }
    let choices = builder.choices;
    let mut b = Binding {
        schema,
        records,
        choices,
        order: Vec::new(),
    };
    analyze(&mut b)?;
    Ok(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_splits_words_and_acronyms() {
        assert_eq!(snake("SpaceSystemType"), "space_system_type");
        assert_eq!(snake("CRCType"), "crc_type");
        assert_eq!(snake("xml_base"), "xml_base");
        assert_eq!(snake("a-b.c"), "a_b_c");
        assert_eq!(snake("bit8Order"), "bit8_order");
    }

    #[test]
    fn pascal_ident_keeps_values_recognisable() {
        assert_eq!(
            pascal_ident("mostSignificantByteFirst"),
            "MostSignificantByteFirst"
        );
        assert_eq!(pascal_ident("1,0"), "V1_0");
        assert_eq!(pascal_ident("a b"), "AB");
        assert_eq!(pascal_ident("--"), "Empty");
    }

    #[test]
    fn mul_handles_unbounded() {
        assert_eq!(mul(2, 3), 6);
        assert_eq!(mul(UNBOUNDED, 2), UNBOUNDED);
        assert_eq!(mul(0, UNBOUNDED), 0);
    }
}

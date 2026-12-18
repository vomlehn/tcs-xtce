//! Moving a document from one XTCE version to another.
//!
//! A conversion goes one version at a time -- 1.1 to 1.2, 1.2 to 1.3, or
//! back -- and each step is three things done to a copy of the document:
//!
//! 1. its namespace, and the schema location if it gives one, become the
//!    other version's;
//! 2. the rules of that step are applied: the elements and attributes the
//!    other version renamed, moved or rewrote are changed to its form, by
//!    the rules below, each written from what the two schemas say;
//! 3. the result is checked against the other version's schema.  On the way
//!    down, an element or attribute the older version has no place for is
//!    taken out, and that is reported as a loss.  Anything else still wrong
//!    stops the conversion and is reported as a refusal, saying why.
//!
//! Some things cannot be converted without knowing more than the document
//! says: the sizes of an array's dimensions, which 1.1 does not hold, or a
//! default 1.3 requires and 1.2 has no place for.  Each such thing is a
//! [`Need`], with a key; the conversion is tried again with an answer for
//! each key, and goes through only when every need is met.
//!
//! The document's comments, layout and attribute order are kept: the
//! conversion changes the tree the editor holds, not a reading of it into
//! other structures, so a comment stays beside what it was written beside.
//! A comment inside an element that is taken out goes with it.

use std::collections::{BTreeMap, BTreeSet};

use crate::content::Automaton;
use crate::schema::Version;
use crate::schema::{Schema, TypeRef};
use crate::tree::{Attr, Document, Element, Id, Node};
use crate::validate::{check, Problem, Report, Severity, XSI};

/// What one conversion did, or would need to do.
#[derive(Debug, Clone, Default)]
pub struct Outcome {
    /// The converted document, if the conversion went through.
    pub doc: Option<Document>,
    /// What was changed, other than the namespace.
    pub changed: Vec<String>,
    /// What the target version cannot say and was taken out.
    pub lost: Vec<String>,
    /// What must be answered before the conversion can go through.
    pub needs: Vec<Need>,
    /// Why the conversion cannot go through at all.
    pub refused: Vec<String>,
    /// The element each refusal in `refused` is about, by its id, which
    /// is the id it had in the document converted from; `None` where a
    /// refusal is about no one element.
    pub refused_at: Vec<Option<Id>>,
}

impl Outcome {
    /// Whether the conversion went through.
    ///
    /// # Returns
    ///
    /// True if there is a converted document.
    pub fn done(&self) -> bool {
        self.doc.is_some()
    }
}

/// A value a conversion needs from the person converting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    /// What names this need in the answers: the element's place and what
    /// is wanted, so that the same question asked again has the same key.
    pub key: String,
    /// The question, saying what the value is for and what form it takes.
    pub question: String,
    /// A value that would do, if one can be suggested.
    pub suggestion: Option<String>,
}

/// The answers given to a conversion's needs, by key.  An answer whose
/// key is `resolve-open:<tag>` chooses the reading of an open point, as
/// tcs-xtce's `--resolve-open <tag>:<reading>` does.
pub type Answers = BTreeMap<String, String>;

/// What the caller of a conversion says about an open point: a place
/// where the version converted from is undefined, incomplete, ambiguous
/// or contradictory, so that converting it needs a reading the
/// conversion must not choose by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading<'a> {
    /// Convert it by this reading, one of the point's resolutions.
    Chosen(&'a str),
    /// Refuse the conversion where the readings differ, naming the point
    /// and the readings that would allow it.
    Refuse,
    /// Ask: report a need whose answer is the reading.
    Ask,
}

/// Gives the reading of each open point a conversion meets.  tcs-xtce
/// gives its `--resolve-open` settings; the editor gives the answers the
/// person has given, and asks for the rest.
pub trait Readings: Send + Sync {
    /// Gives what to do about an open point.
    ///
    /// # Arguments
    ///
    /// * `tag` - The point's tag, one of tcs-xtce's `--resolve-open`
    ///           issues.
    ///
    /// # Returns
    ///
    /// The reading, or whether to refuse or ask.
    fn reading(&self, tag: &str) -> Reading<'_>;
}

/// The key of the answer that chooses an open point's reading.
///
/// # Arguments
///
/// * `tag` - The point's tag.
///
/// # Returns
///
/// The key, `resolve-open:<tag>`.
pub fn reading_key(tag: &str) -> String {
    format!("resolve-open:{tag}")
}

impl Readings for Answers {
    /// Gives the answer for the point, refusing where it is `reject` and
    /// asking where there is none.
    fn reading(&self, tag: &str) -> Reading<'_> {
        match self.get(&reading_key(tag)).map(String::as_str) {
            Some("reject") => Reading::Refuse,
            Some(r) => Reading::Chosen(r),
            None => Reading::Ask,
        }
    }
}

impl Readings for tcsxtce_parse::resolve::Resolutions {
    /// Gives the point's resolution, refusing under `reject`.
    fn reading(&self, tag: &str) -> Reading<'_> {
        match self.get(tag) {
            "reject" => Reading::Refuse,
            r => Reading::Chosen(r),
        }
    }
}

/// Converts a document to another version.
///
/// # Arguments
///
/// * `doc`     - The document, which is not changed.
/// * `target`  - The version to convert it to.
/// * `answers` - Answers to needs a previous try reported.
///
/// # Returns
///
/// What the conversion did.  It has a document only if it went through:
/// nothing refused and every need answered.  The losses are what the
/// person must agree to before the result replaces the document.
pub fn convert(doc: &Document, target: Version, answers: &Answers) -> Outcome {
    convert_with(doc, target, answers, answers)
}

/// Converts a document to another version, as [`convert`] does, taking
/// the reading of each open point it meets from `readings`.
///
/// # Arguments
///
/// * `doc`      - The document, which is not changed.
/// * `target`   - The version to convert it to.
/// * `answers`  - Answers to needs a previous try reported.
/// * `readings` - The reading of each open point.
///
/// # Returns
///
/// What the conversion did, as [`convert`] says.
pub fn convert_with(
    doc: &Document,
    target: Version,
    answers: &Answers,
    readings: &dyn Readings,
) -> Outcome {
    let mut out = Outcome::default();
    let from = match Version::of_document(doc) {
        Ok(v) => v,
        Err(e) => {
            out.refused.push(e);
            out.refused_at.push(None);
            return out;
        }
    };
    let before = check(doc);
    if before.has_errors() {
        out.refused.push(format!(
            "the document is not valid XTCE {from}, so what its parts mean \
             cannot be known for certain; correct its {} problem(s) first",
            before
                .problems
                .iter()
                .filter(|p| p.severity == Severity::Error)
                .count()
        ));
        out.refused_at.push(None);
        return out;
    }
    if from == target {
        out.doc = Some(doc.clone());
        return out;
    }
    let mut at = from;
    let mut cur = doc.clone();
    while at != target {
        let next = if target > at { up(at) } else { down(at) };
        let mut step = Step {
            doc: &mut cur,
            answers,
            readings,
            out: &mut out,
            from: at,
            to: next,
        };
        step.run();
        if !out.refused.is_empty() || !out.needs.is_empty() {
            return out;
        }
        at = next;
    }
    out.doc = Some(cur);
    out
}

/// The version after one.
///
/// # Arguments
///
/// * `v` - The version, which is not the newest.
///
/// # Returns
///
/// The next version up.
fn up(v: Version) -> Version {
    match v {
        Version::V1_1 => Version::V1_2,
        _ => Version::V1_3,
    }
}

/// The version before one.
///
/// # Arguments
///
/// * `v` - The version, which is not the oldest.
///
/// # Returns
///
/// The next version down.
fn down(v: Version) -> Version {
    match v {
        Version::V1_3 => Version::V1_2,
        _ => Version::V1_1,
    }
}

/// One step of a conversion, from one version to the next.
struct Step<'a> {
    /// The document, changed in place.
    doc: &'a mut Document,
    /// The answers to needs.
    answers: &'a Answers,
    /// The reading of each open point.
    readings: &'a dyn Readings,
    /// What the conversion has done so far.
    out: &'a mut Outcome,
    /// The version the document is in.
    from: Version,
    /// The version it is being converted to.
    to: Version,
}

/// Where an element is, for messages and for the keys of needs: the names
/// of it and its ancestors, each with its `name` attribute if it has one.
///
/// # Arguments
///
/// * `path` - The ancestors' places and the element's, outermost first.
///
/// # Returns
///
/// The place, as `SpaceSystem[S]/TelemetryMetaData/...`.
fn place(path: &[String]) -> String {
    path.join("/")
}

/// One element's part of a place.
///
/// # Arguments
///
/// * `e` - The element.
///
/// # Returns
///
/// Its name without prefix, and its `name` attribute in brackets if it has
/// one.
fn label(e: &Element) -> String {
    match e.get("name") {
        Some(n) => format!("{}[{n}]", e.local()),
        None => e.local().to_string(),
    }
}

/// Visits every element below one, parents before children.
///
/// # Arguments
///
/// * `e`    - The element whose descendants are visited; it is visited
///            too.
/// * `path` - The places of its ancestors, which the visit extends.
/// * `f`    - Called with each element and the places of it and its
///            ancestors.
fn visit(
    e: &mut Element,
    path: &mut Vec<String>,
    f: &mut dyn FnMut(&mut Element, &[String]),
) {
    path.push(label(e));
    f(e, path);
    for c in &mut e.children {
        if let Node::Element(k) = c {
            visit(k, path, f);
        }
    }
    path.pop();
}

/// The root element, to change.
///
/// # Arguments
///
/// * `doc` - The document.
///
/// # Returns
///
/// Its root element.
fn root_mut(doc: &mut Document) -> &mut Element {
    doc.top
        .iter_mut()
        .find_map(|n| match n {
            Node::Element(e) => Some(e),
            _ => None,
        })
        .expect("a document always has a root element")
}

/// Whether the places of an element and its ancestors end with names.
///
/// # Arguments
///
/// * `path`  - The places, outermost first.
/// * `names` - The names the last places must have, outermost first.
///
/// # Returns
///
/// True if they do.
fn ends_with(path: &[String], names: &[&str]) -> bool {
    if path.len() < names.len() {
        return false;
    }
    path[path.len() - names.len()..]
        .iter()
        .zip(names)
        .all(|(p, n)| p.split('[').next() == Some(n))
}

/// Renames an element, keeping its prefix.
///
/// # Arguments
///
/// * `e`   - The element.
/// * `new` - Its new name, without prefix.
fn rename(e: &mut Element, new: &str) {
    e.name = match e.prefix() {
        Some(p) => format!("{p}:{new}"),
        None => new.to_string(),
    };
}

/// Renames an attribute in place, keeping how it is written.
///
/// # Arguments
///
/// * `e`   - The element.
/// * `old` - The attribute's name.
/// * `new` - Its new name.
///
/// # Returns
///
/// True if the element had the attribute.
fn rename_attr(e: &mut Element, old: &str, new: &str) -> bool {
    match e.attrs.iter_mut().find(|a| a.name == old) {
        Some(a) => {
            a.name = new.to_string();
            true
        }
        None => false,
    }
}

/// Sets an attribute's value, keeping how it is written if it is there and
/// adding it after the others if not.
///
/// # Arguments
///
/// * `e`     - The element.
/// * `name`  - The attribute.
/// * `value` - Its value.
fn put_attr(e: &mut Element, name: &str, value: &str) {
    match e.attrs.iter_mut().find(|a| a.name == name) {
        Some(a) => *a = a.with_value(value),
        None => e.attrs.push(Attr::new(name, value)),
    }
}

/// Takes an attribute out.
///
/// # Arguments
///
/// * `e`    - The element.
/// * `name` - The attribute.
///
/// # Returns
///
/// Its value, if it was there.
fn take_attr(e: &mut Element, name: &str) -> Option<String> {
    let i = e.attrs.iter().position(|a| a.name == name)?;
    Some(e.attrs.remove(i).value())
}

/// A new element in the same namespace as another, written with the same
/// prefix.
///
/// # Arguments
///
/// * `like` - The element whose prefix it takes.
/// * `name` - Its name, without prefix.
/// * `id`   - Its id.
///
/// # Returns
///
/// The element, empty.
fn sibling(like: &Element, name: &str, id: Id) -> Element {
    let full = match like.prefix() {
        Some(p) => format!("{p}:{name}"),
        None => name.to_string(),
    };
    Element::new(id, &full)
}

/// Puts a node in among an element's children after any whitespace that
/// opens it, laying it out on a line of its own if the children are.
///
/// # Arguments
///
/// * `e`     - The element.
/// * `index` - Where among its child elements: 0 before the first, and
///             their number after the last.
/// * `node`  - What to put in.
fn put_child(e: &mut Element, index: usize, node: Node) {
    let kids: Vec<usize> = e
        .children
        .iter()
        .enumerate()
        .filter(|(_, c)| matches!(c, Node::Element(_)))
        .map(|(i, _)| i)
        .collect();
    let space =
        e.children
            .iter()
            .find(|c| c.is_space())
            .and_then(|c| match c {
                Node::Text(t) => Some(t.clone()),
                _ => None,
            });
    let at = match kids.get(index) {
        Some(&i) => i,
        None => {
            let mut i = e.children.len();
            if i > 0 && e.children[i - 1].is_space() {
                i -= 1;
            }
            i
        }
    };
    e.empty = false;
    match space {
        Some(s) if index < kids.len() => {
            e.children.insert(at, Node::Text(s));
            e.children.insert(at, node);
        }
        Some(s) => {
            e.children.insert(at, node);
            e.children.insert(at, Node::Text(s));
        }
        None => e.children.insert(at, node),
    }
}

/// The index among an element's child elements of the first with a name.
///
/// # Arguments
///
/// * `e`    - The element.
/// * `name` - The child's name, without prefix.
///
/// # Returns
///
/// The index among the child elements, or `None`.
fn child_index(e: &Element, name: &str) -> Option<usize> {
    e.elements().position(|c| c.local() == name)
}

/// The first child element with a name, to change.
///
/// # Arguments
///
/// * `e`    - The element.
/// * `name` - The child's name, without prefix.
///
/// # Returns
///
/// The child, or `None`.
fn child_mut<'a>(e: &'a mut Element, name: &str) -> Option<&'a mut Element> {
    e.children.iter_mut().find_map(|c| match c {
        Node::Element(k) if k.local() == name => Some(k),
        _ => None,
    })
}

/// Takes the child elements with a name out of an element, with the
/// whitespace before each.
///
/// # Arguments
///
/// * `e`    - The element.
/// * `name` - The children's name, without prefix.
///
/// # Returns
///
/// The children taken out.
fn take_children(e: &mut Element, name: &str) -> Vec<Element> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < e.children.len() {
        let hit =
            matches!(&e.children[i], Node::Element(k) if k.local() == name);
        if hit {
            if let Node::Element(k) = e.children.remove(i) {
                out.push(k);
            }
            if i > 0 && e.children[i - 1].is_space() {
                e.children.remove(i - 1);
                i -= 1;
            }
        } else {
            i += 1;
        }
    }
    if e.children.iter().all(Node::is_space) {
        e.children.clear();
        e.empty = true;
    }
    out
}

/// The attributes of an element that XTCE 1.1 types as
/// FixedIntegerValueType, which may be written in hexadecimal, octal or
/// binary there and only in decimal in 1.2.
///
/// # Arguments
///
/// * `e`    - The element.
/// * `path` - The places of it and its ancestors, outermost first.
///
/// # Returns
///
/// The names of those attributes; none for an element that has none.
fn fixed_integer_attributes(
    e: &Element,
    path: &[String],
) -> &'static [&'static str] {
    // The nearest ancestor that is a type, skipping ValidRangeSet.
    let integer_type = |p: &String| {
        p.starts_with("IntegerParameterType")
            || p.starts_with("IntegerArgumentType")
    };
    match e.local() {
        "IntegerParameterType" | "IntegerArgumentType" => &["initialValue"],
        "SizeRangeInCharacters" => &["minInclusive", "maxInclusive"],
        "ValidRange" => {
            let above = path[..path.len().saturating_sub(1)]
                .iter()
                .rev()
                .find(|p| !p.starts_with("ValidRangeSet"));
            if above.is_some_and(integer_type) {
                &["minInclusive", "maxInclusive"]
            } else {
                &[]
            }
        }
        _ => &[],
    }
}

/// Writes a whole number given in 1.1's hexadecimal, octal or binary forms
/// in decimal, as 1.2 requires.
///
/// # Arguments
///
/// * `v` - The number as written.
///
/// # Returns
///
/// The number in decimal, or `None` if it is not in one of those forms or
/// does not fit in 64 signed bits.
fn to_decimal(v: &str) -> Option<String> {
    let t = v.trim();
    let (digits, radix) = match t.get(..2) {
        Some("0x" | "0X") => (&t[2..], 16),
        Some("0o" | "0O") => (&t[2..], 8),
        Some("0b" | "0B") => (&t[2..], 2),
        _ => return None,
    };
    let n = i128::from_str_radix(digits, radix).ok()?;
    if n > i64::MAX as i128 {
        return None;
    }
    Some(n.to_string())
}

impl Step<'_> {
    /// Records a change.
    ///
    /// # Arguments
    ///
    /// * `what` - What was changed, and where.
    fn changed(&mut self, what: String) {
        self.out
            .changed
            .push(format!("{}->{}: {what}", self.from, self.to));
    }

    /// Records a loss.
    ///
    /// # Arguments
    ///
    /// * `what` - What was taken out, and where.
    fn lost(&mut self, what: String) {
        self.out
            .lost
            .push(format!("{}->{}: {what}", self.from, self.to));
    }

    /// Records a refusal.
    ///
    /// # Arguments
    ///
    /// * `why` - Why the conversion cannot go through, and what to change.
    fn refuse(&mut self, why: String) {
        self.refuse_at(why, None);
    }

    /// Records a refusal about one element.
    ///
    /// # Arguments
    ///
    /// * `why` - Why the conversion cannot go through, and what to change.
    /// * `id`  - The element it is about, or `None`.
    fn refuse_at(&mut self, why: String, id: Option<Id>) {
        self.out
            .refused
            .push(format!("{}->{}: {why}", self.from, self.to));
        self.out.refused_at.push(id);
    }

    /// The answer to a need, or records the need if it has none.
    ///
    /// # Arguments
    ///
    /// * `key`        - What names the need.
    /// * `question`   - What is wanted and in what form.
    /// * `suggestion` - A value that would do, if there is one.
    ///
    /// # Returns
    ///
    /// The answer, or `None` if there is none yet.
    fn need(
        &mut self,
        key: String,
        question: String,
        suggestion: Option<String>,
    ) -> Option<String> {
        if let Some(a) = self.answers.get(&key) {
            return Some(a.clone());
        }
        self.out.needs.push(Need {
            key,
            question,
            suggestion,
        });
        None
    }

    /// Runs the step.
    fn run(&mut self) {
        self.namespace();
        match (self.from, self.to) {
            (Version::V1_1, Version::V1_2) => self.up_11_12(),
            (Version::V1_2, Version::V1_1) => self.down_12_11(),
            (Version::V1_2, Version::V1_3) => self.up_12_13(),
            (Version::V1_3, Version::V1_2) => self.down_13_12(),
            _ => unreachable!("a step is between neighbouring versions"),
        }
        if self.out.refused.is_empty() && self.out.needs.is_empty() {
            self.settle();
        }
    }

    /// Moves every namespace declaration and schema location from the
    /// version the document is in to the one it is going to.
    fn namespace(&mut self) {
        let old_ns = self.from.namespace();
        let new_ns = self.to.namespace();
        let old_url = self.from.schema_url();
        let new_url = self.to.schema_url();
        let mut f = |e: &mut Element, _: &[String]| {
            for a in &mut e.attrs {
                let v = a.value();
                if (a.name == "xmlns" || a.name.starts_with("xmlns:"))
                    && v == old_ns
                {
                    *a = a.with_value(new_ns);
                } else if a.name.ends_with(":schemaLocation")
                    && v.contains(old_ns)
                {
                    // Each pair is a namespace and where its schema is; the
                    // XTCE pair is moved to the new version's, whatever
                    // location it gave.
                    let mut words: Vec<String> =
                        v.split_whitespace().map(str::to_string).collect();
                    for i in (0..words.len()).step_by(2) {
                        if words[i] == old_ns {
                            words[i] = new_ns.to_string();
                            if let Some(loc) = words.get_mut(i + 1) {
                                if loc.ends_with(".xsd") {
                                    *loc = if loc == old_url {
                                        new_url.to_string()
                                    } else {
                                        loc.clone()
                                    };
                                }
                            }
                        }
                    }
                    *a = a.with_value(&words.join(" "));
                }
            }
        };
        visit(root_mut(self.doc), &mut Vec::new(), &mut f);
        let _ = XSI;
    }

    /// Checks the step's result against the target's schema, taking out
    /// on the way down what the older version has no place for, until it is
    /// valid or something is left that cannot be taken out.
    fn settle(&mut self) {
        let downward = self.to < self.from;
        // Each round changes one thing, so a document has at most as many
        // rounds as it has elements and attributes; the bound is a guard
        // against a rule that undoes another.
        for _ in 0..100_000 {
            let report = check(self.doc);
            let errors: Vec<Problem> = report
                .problems
                .iter()
                .filter(|p| p.severity == Severity::Error)
                .cloned()
                .collect();
            if errors.is_empty() {
                return;
            }
            // Supplying what the older version requires comes first: an
            // element is out of place when a required sibling before it
            // is missing, and must not be taken for one with no place.
            if downward
                && (self.complete(&report, &errors)
                    || self.drop_unplaced(&errors)
                    || self.drop_incomplete(&report, &errors))
            {
                continue;
            }
            if !downward && self.drop_empty(&report, &errors) {
                continue;
            }
            for p in errors {
                let path = path_of(self.doc, p.id).unwrap_or_default();
                self.refuse_at(
                    format!("{path}: {} in XTCE {}", p.message, self.to),
                    Some(p.id),
                );
            }
            return;
        }
        self.refuse(
            "the conversion does not settle; this is a mistake in \
                     the editor, so please report it with the document"
                .to_string(),
        );
    }

    /// Takes out one attribute or element the target version has no place
    /// for, recording it as lost.
    ///
    /// # Arguments
    ///
    /// * `errors` - The problems the target's schema finds.
    ///
    /// # Returns
    ///
    /// True if something was taken out.
    fn drop_unplaced(&mut self, errors: &[Problem]) -> bool {
        // Every one found in a round is taken out at once: they are
        // independent, being each the first misplaced child of its
        // parent or an attribute, and one inside another that went first
        // is simply no longer there.
        let mut took = false;
        for p in errors {
            let unplaced = p.message.contains(" may not be here")
                || p.message.contains("has no attribute");
            if !unplaced {
                continue;
            }
            let Some(path) = path_of(self.doc, p.id) else {
                continue;
            };
            if let Some(attr) = &p.attr {
                let e = self.doc.element_mut(p.id).expect("found above");
                let Some(v) = take_attr(e, attr) else {
                    continue;
                };
                self.lost(format!("{path}: @{attr}=\"{v}\""));
            } else {
                self.take_out(p.id);
                self.lost(format!("{path}, and all it held"));
            }
            took = true;
        }
        took
    }

    /// Takes out one element left incomplete, where its parent does not
    /// need it, recording it as lost.  An element the older version
    /// requires more of than the newer, such as an ErrorDetectCorrect whose
    /// only check was new, is the case this is for.
    ///
    /// # Arguments
    ///
    /// * `report` - What checking the document found.
    /// * `errors` - The problems the target's schema finds.
    ///
    /// # Returns
    ///
    /// True if something was taken out.
    fn drop_incomplete(&mut self, report: &Report, errors: &[Problem]) -> bool {
        for p in errors {
            if !p.message.contains("is not complete") {
                continue;
            }
            let Some((parent, _)) = self.doc.parent_of(p.id) else {
                continue;
            };
            let Some(names) = self.doc.element(parent).map(|e| {
                e.elements()
                    .filter(|c| c.id != p.id)
                    .map(|c| c.local().to_string())
                    .collect::<Vec<_>>()
            }) else {
                continue;
            };
            let Some(a) = self.automaton_of(report, parent) else {
                continue;
            };
            let schema = self.to.schema();
            let end =
                a.run(schema, &a.initial(), names.iter().map(String::as_str));
            if !a.accepts(&end) {
                continue;
            }
            let path = path_of(self.doc, p.id).unwrap_or_default();
            self.take_out(p.id);
            self.lost(format!(
                "{path}, which XTCE {} cannot complete",
                self.to
            ));
            return true;
        }
        false
    }

    /// Takes out one element left incomplete by the newer version that
    /// holds nothing at all, where its parent does not need it: an empty
    /// InputSet, which 1.2 allows and 1.3 does not, says no more than none.
    ///
    /// # Arguments
    ///
    /// * `report` - What checking the document found.
    /// * `errors` - The problems the target's schema finds.
    ///
    /// # Returns
    ///
    /// True if something was taken out.
    fn drop_empty(&mut self, report: &Report, errors: &[Problem]) -> bool {
        for p in errors {
            if !p.message.contains("is not complete") {
                continue;
            }
            let empty = self.doc.element(p.id).is_some_and(|e| {
                e.attrs
                    .iter()
                    .all(|a| crate::validate::is_namespace_attr(&a.name))
                    && e.children.iter().all(Node::is_space)
            });
            if !empty {
                continue;
            }
            let Some((parent, _)) = self.doc.parent_of(p.id) else {
                continue;
            };
            let Some(a) = self.automaton_of(report, parent) else {
                continue;
            };
            let names: Vec<String> = self
                .doc
                .element(parent)
                .map(|e| {
                    e.elements()
                        .filter(|c| c.id != p.id)
                        .map(|c| c.local().to_string())
                        .collect()
                })
                .unwrap_or_default();
            let schema = self.to.schema();
            let end =
                a.run(schema, &a.initial(), names.iter().map(String::as_str));
            if !a.accepts(&end) {
                continue;
            }
            let path = path_of(self.doc, p.id).unwrap_or_default();
            self.take_out(p.id);
            self.changed(format!(
                "{path} taken out: it was empty, which XTCE {} does not allow",
                self.to
            ));
            return true;
        }
        false
    }

    /// Takes an element out of its parent, with the whitespace before it.
    ///
    /// # Arguments
    ///
    /// * `id` - The element.
    fn take_out(&mut self, id: Id) {
        if let Some((parent, i)) = self.doc.parent_of(id) {
            let kids = self.doc.children_mut(parent).expect("found above");
            kids.remove(i);
            if i > 0 && kids[i - 1].is_space() {
                kids.remove(i - 1);
            }
        }
    }

    /// The automaton of an element's content in the target version.
    ///
    /// # Arguments
    ///
    /// * `report` - What checking the document found.
    /// * `id`     - The element.
    ///
    /// # Returns
    ///
    /// The automaton, or `None` if the element matched no declaration or
    /// has simple content.
    fn automaton_of(
        &self,
        report: &Report,
        id: Id,
    ) -> Option<&'static Automaton> {
        let schema = self.to.schema();
        let &decl = report.decls.get(&id)?;
        match schema.elements[decl].ty {
            TypeRef::Complex(ci) if schema.complex[ci].text.is_none() => {
                Some(schema.automaton(ci))
            }
            _ => None,
        }
    }

    /// Gives an element a child the older version requires and it lacks,
    /// where the child may be empty -- 1.1's UnitSet, which 1.2 made
    /// optional, is the case this is for -- at the place that most helps
    /// the element's children become a list the version allows.
    ///
    /// # Arguments
    ///
    /// * `report` - What checking the document found.
    /// * `errors` - The problems the target's schema finds.
    ///
    /// # Returns
    ///
    /// True if a child was put in.
    fn complete(&mut self, report: &Report, errors: &[Problem]) -> bool {
        let schema = self.to.schema();
        let mut parents: Vec<Id> = Vec::new();
        for p in errors {
            let id = if p.message.contains("is not complete") {
                Some(p.id)
            } else if p.attr.is_none() && p.message.contains(" may not be here")
            {
                self.doc.parent_of(p.id).map(|(q, _)| q)
            } else {
                None
            };
            if let Some(id) = id {
                if !parents.contains(&id) {
                    parents.push(id);
                }
            }
        }
        for parent in parents {
            let Some(a) = self.automaton_of(report, parent) else {
                continue;
            };
            let Some(e) = self.doc.element(parent) else {
                continue;
            };
            let names: Vec<String> =
                e.elements().map(|c| c.local().to_string()).collect();
            let was = progress(schema, a, &names);
            for at in 0..=names.len() {
                let before = a.run(
                    schema,
                    &a.initial(),
                    names[..at].iter().map(String::as_str),
                );
                for d in a.next_decls(&before) {
                    if !empty_will_do(schema, d) {
                        continue;
                    }
                    let name = schema.elements[d].name.clone();
                    let mut tried = names.clone();
                    tried.insert(at, name.clone());
                    if progress(schema, a, &tried) <= was {
                        continue;
                    }
                    let path = path_of(self.doc, parent).unwrap_or_default();
                    let id = self.doc.next_id();
                    let e = self.doc.element_mut(parent).expect("found above");
                    let child = sibling(e, &name, id);
                    put_child(e, at, Node::Element(child));
                    self.changed(format!(
                        "{path}: an empty {name}, which XTCE {} requires",
                        self.to
                    ));
                    return true;
                }
            }
        }
        false
    }
}

/// How far a list of children gets towards being one a type allows: how
/// many of them are read before one is not allowed, and then how few more
/// would complete them.  More of the first, then fewer of the second, is
/// further.
///
/// # Arguments
///
/// * `schema` - The schema.
/// * `a`      - The type's automaton.
/// * `names`  - The children's names.
///
/// # Returns
///
/// A measure that is greater the further the children get.
fn progress(schema: &Schema, a: &Automaton, names: &[String]) -> (usize, i64) {
    let mut at = a.initial();
    for (i, n) in names.iter().enumerate() {
        let next = a.step(schema, &at, n).0;
        if next.is_empty() {
            return (i, i64::MIN);
        }
        at = next;
    }
    let need = a.shortest(&at).map_or(i64::MAX, |v| v.len() as i64);
    (names.len(), -need)
}

/// Whether an element of a declaration may be empty: no required
/// attributes, no required children and no text it must have.
///
/// # Arguments
///
/// * `schema` - The schema.
/// * `d`      - The declaration, by its index.
///
/// # Returns
///
/// True if `<Name/>` is a valid element of it.
fn empty_will_do(schema: &crate::schema::Schema, d: usize) -> bool {
    match schema.elements[d].ty {
        crate::schema::TypeRef::Complex(ci) => {
            let ct = &schema.complex[ci];
            if ct.is_abstract || ct.attrs.iter().any(|a| a.required) {
                return false;
            }
            if let Some(t) = ct.text {
                return schema.check_value(t, "").is_ok();
            }
            let a = schema.automaton(ci);
            a.accepts(&a.initial())
        }
        crate::schema::TypeRef::Simple(t) => schema.check_value(t, "").is_ok(),
    }
}

/// The place of an element, as [`place`] writes it.
///
/// # Arguments
///
/// * `doc` - The document.
/// * `id`  - The element.
///
/// # Returns
///
/// The place, or `None` if the element is not in the document.
fn path_of(doc: &Document, id: Id) -> Option<String> {
    let names: Vec<String> = doc
        .ancestry(id)
        .iter()
        .filter_map(|a| doc.element(*a).map(label))
        .collect();
    if names.is_empty() {
        None
    } else {
        Some(place(&names))
    }
}

/// A rename of an element where its place ends with given names.  Both
/// sides are written out in full, the names above the element as each
/// version spells them, since a rename above it is part of its place.
struct Renamed {
    /// The names its place ends with in the older version, its own last.
    older: &'static [&'static str],
    /// The same in the newer version.
    newer: &'static [&'static str],
}

/// The elements 1.2 renamed from 1.1.
const RENAMED_11_12: &[Renamed] = &[
    Renamed {
        older: &["Message", "ContainRef"],
        newer: &["Message", "ContainerRef"],
    },
    Renamed {
        older: &["InputSet", "ParameterInstanceRef"],
        newer: &["InputSet", "InputParameterInstanceRef"],
    },
    Renamed {
        older: &["BinaryParameterType", "ContextAlarmList"],
        newer: &["BinaryParameterType", "BinaryContextAlarmList"],
    },
    Renamed {
        older: &["MetaCommandStep", "ArgumentList"],
        newer: &["MetaCommandStep", "ArgumentAssigmentList"],
    },
    Renamed {
        older: &["MetaCommandStep", "ArgumentList", "Argument"],
        newer: &[
            "MetaCommandStep",
            "ArgumentAssigmentList",
            "ArgumentAssignment",
        ],
    },
];

/// The elements 1.3 renamed from 1.2.
const RENAMED_12_13: &[Renamed] = &[
    Renamed {
        older: &["ArgumentTypeSet", "RelativeTimeAgumentType"],
        newer: &["ArgumentTypeSet", "RelativeTimeArgumentType"],
    },
    Renamed {
        older: &["BinaryParameterType", "BinaryContextAlarmList"],
        newer: &["BinaryParameterType", "ContextAlarmList"],
    },
    Renamed {
        older: &["MetaCommandStep", "ArgumentAssigmentList"],
        newer: &["MetaCommandStep", "ArgumentAssignmentList"],
    },
];

/// Applies renames in one direction.
///
/// # Arguments
///
/// * `doc`    - The document.
/// * `table`  - The renames.
/// * `upward` - True to go from the older names to the newer.
///
/// # Returns
///
/// What was renamed, for the record.
fn apply_renames(
    doc: &mut Document,
    table: &[Renamed],
    upward: bool,
) -> Vec<String> {
    let mut done = Vec::new();
    // Parents are visited before children, and an element's place is taken
    // before it is renamed, so every place below is in the names the
    // document had before the step: the side the renames go from.
    let mut f = |e: &mut Element, path: &[String]| {
        for r in table {
            let (from, to) = if upward {
                (r.older, r.newer)
            } else {
                (r.newer, r.older)
            };
            if ends_with(path, from) {
                let new = to[to.len() - 1];
                done.push(format!("{} -> {new}", place(path)));
                rename(e, new);
                break;
            }
        }
    };
    visit(root_mut(doc), &mut Vec::new(), &mut f);
    done
}

impl Step<'_> {
    /// Applies a rename table, recording what it renamed.
    ///
    /// # Arguments
    ///
    /// * `table`  - The renames.
    /// * `upward` - True to go from the older names to the newer.
    fn renames(&mut self, table: &[Renamed], upward: bool) {
        for d in apply_renames(self.doc, table, upward) {
            self.changed(d);
        }
    }

    /// Collects what a closure finds while visiting every element, so that
    /// the step's records can be written after the visit.
    ///
    /// # Arguments
    ///
    /// * `f` - Called with each element and its place; returns the
    ///         records it makes.
    ///
    /// # Returns
    ///
    /// The records, in document order.
    fn each(
        &mut self,
        mut f: impl FnMut(&mut Element, &[String], &mut Vec<Record>),
    ) -> Vec<Record> {
        let mut out = Vec::new();
        let mut g = |e: &mut Element, p: &[String]| f(e, p, &mut out);
        visit(root_mut(self.doc), &mut Vec::new(), &mut g);
        out
    }

    /// Writes records into the step's outcome.
    ///
    /// # Arguments
    ///
    /// * `records` - The records.
    fn record(&mut self, records: Vec<Record>) {
        for r in records {
            match r {
                Record::Changed(s) => self.changed(s),
                Record::Lost(s) => self.lost(s),
                Record::Refused(id, s) => self.refuse_at(s, Some(id)),
                Record::Need(key, q, s) => {
                    self.need(key, q, s);
                }
            }
        }
    }
}

/// What a rule may consult: the answers to needs and the readings of
/// open points.
#[derive(Clone, Copy)]
struct Ctx<'a> {
    /// The answers to the conversion's needs.
    answers: &'a Answers,
    /// The reading of each open point.
    readings: &'a dyn Readings,
}

impl Ctx<'_> {
    /// Gives the reading of an open point met at a place, or records why
    /// there is none: a refusal naming the point and the readings that
    /// allow it, or a need whose answer is the reading.
    ///
    /// # Arguments
    ///
    /// * `tag`  - The point's tag, one of tcs-xtce's `--resolve-open`
    ///            issues.
    /// * `id`   - The element it is met at.
    /// * `here` - Where it is met.
    /// * `what` - The construct, and why the readings differ on it.
    /// * `out`  - What the rules find, added to.
    ///
    /// # Returns
    ///
    /// The reading, or `None` if there is none.
    fn point(
        &self,
        tag: &str,
        id: Id,
        here: &str,
        what: &str,
        out: &mut Vec<Record>,
    ) -> Option<String> {
        match self.readings.reading(tag) {
            Reading::Chosen(r) => Some(r.to_string()),
            Reading::Refuse => {
                out.push(Record::Refused(
                    id,
                    tcsxtce_parse::resolve::rejection(tag, here, what),
                ));
                None
            }
            Reading::Ask => {
                let others: Vec<&str> = tcsxtce_parse::resolve::ISSUES
                    .iter()
                    .find(|i| i.tag == tag)
                    .map(|i| i.resolutions.to_vec())
                    .unwrap_or_default();
                // A point whose only resolution is reject has nothing to
                // choose, so asking would only offer the refusal.
                if others.iter().all(|r| *r == "reject") {
                    out.push(Record::Refused(
                        id,
                        tcsxtce_parse::resolve::rejection(tag, here, what),
                    ));
                    return None;
                }
                out.push(Record::Need(
                    reading_key(tag),
                    format!(
                        "{here}: {what}.  Choose the reading of {tag}, one \
                         of {}; reject refuses the conversion.",
                        others.join(", ")
                    ),
                    None,
                ));
                None
            }
        }
    }
}

impl Ctx<'_> {
    /// Refuses a construct met at a place where an open point has no
    /// reading: whatever the point's resolution, the refusal names the
    /// point and says tcs-xtce has no reading of it, offering none.
    ///
    /// # Arguments
    ///
    /// * `tag`  - The point's tag, one of tcs-xtce's `--resolve-open`
    ///            issues, whose only resolution is `reject`.
    /// * `id`   - The element it is met at.
    /// * `here` - Where it is met.
    /// * `what` - The construct, and why no reading is reasonable.
    /// * `out`  - What the rules find, added to.
    fn refuse_only(
        &self,
        tag: &str,
        id: Id,
        here: &str,
        what: &str,
        out: &mut Vec<Record>,
    ) {
        out.push(Record::Refused(
            id,
            tcsxtce_parse::resolve::rejection_only(tag, here, what),
        ));
    }
}

/// Something a rule found, kept until it can be written into the outcome.
enum Record {
    /// A change, and where.
    Changed(String),
    /// A loss, and where.
    Lost(String),
    /// A refusal about the element the rule was applied to, and why.
    Refused(Id, String),
    /// A need: its key, its question and a suggested answer.
    Need(String, String, Option<String>),
}

/// Fills in attributes 1.3 requires that 1.2 had optional, or rewrites
/// what 1.3 spells otherwise.  Each closure below is one rule of the
/// 1.2 to 1.3 step, named in its comment as the research named it.
impl Step<'_> {
    /// XTCE 1.2 to 1.3.
    fn up_12_13(&mut self) {
        self.renames(RENAMED_12_13, true);
        let cx = Ctx {
            answers: self.answers,
            readings: self.readings,
        };
        let compound = compound_argument_types(self.doc);
        let records = self
            .each(|e, path, out| rules_up_12_13(e, path, &cx, &compound, out));
        self.renumber_new();
        self.record(records);
    }

    /// XTCE 1.3 to 1.2.
    fn down_13_12(&mut self) {
        self.renames(RENAMED_12_13, false);
        let cx = Ctx {
            answers: self.answers,
            readings: self.readings,
        };
        let records =
            self.each(|e, path, out| rules_down_13_12(e, path, &cx, out));
        self.record(records);
    }

    /// XTCE 1.1 to 1.2.
    fn up_11_12(&mut self) {
        let cx = Ctx {
            answers: self.answers,
            readings: self.readings,
        };
        // The argument lists of block steps change their attributes'
        // names as well as their own.
        let records = self.each(|e, path, out| {
            if e.local() == "Argument"
                && ends_with(
                    path,
                    &["MetaCommandStep", "ArgumentList", "Argument"],
                )
            {
                rename_attr(e, "name", "argumentName");
                rename_attr(e, "value", "argumentValue");
                let _ = out;
            }
        });
        self.record(records);
        self.renames(RENAMED_11_12, true);
        let records =
            self.each(|e, path, out| rules_up_11_12(e, path, &cx, out));
        self.renumber_new();
        self.record(records);
    }

    /// XTCE 1.2 to 1.1.
    fn down_12_11(&mut self) {
        let cx = Ctx {
            answers: self.answers,
            readings: self.readings,
        };
        self.renames(RENAMED_11_12, false);
        let records =
            self.each(|e, path, out| rules_down_12_11(e, path, &cx, out));
        self.renumber_new();
        self.record(records);
    }

    /// Gives every element the rules made a real id, since they were made
    /// with id 0 while the document was borrowed.
    fn renumber_new(&mut self) {
        let mut next = self.doc.last_id;
        let mut f = |e: &mut Element, _: &[String]| {
            if e.id == 0 {
                next += 1;
                e.id = next;
            }
        };
        visit(root_mut(self.doc), &mut Vec::new(), &mut f);
        self.doc.last_id = next;
    }
}

/// Puts a 1.1 ByteOrderList first in an encoding.
///
/// # Arguments
///
/// * `e`     - The encoding.
/// * `order` - Each byte's significance, in the order they are sent.
fn put_byte_list(e: &mut Element, order: &[String]) {
    let mut list = sibling(e, "ByteOrderList", 0);
    for s in order {
        let mut b = sibling(e, "Byte", 0);
        put_attr(&mut b, "byteSignificance", s);
        list.empty = false;
        list.children.push(Node::Element(b));
    }
    put_child(e, 0, Node::Element(list));
}

/// Takes out the whitespace among an element's children that only laid
/// them out, so that it can be laid out again where it is put.
///
/// # Arguments
///
/// * `e` - The element.
fn strip_space(e: &mut Element) {
    if !e.has_text() {
        e.children.retain(|c| !c.is_space());
    }
}

/// The seconds in a Julian year, exactly 365.25 days.
const JULIAN_YEAR: u32 = 31_557_600;

/// Multiplies a number written in XML Schema's form for a double by a
/// whole number exactly, in decimal, so that no rounding is added.
///
/// # Arguments
///
/// * `v`  - The number as written: a sign, digits with an optional
///          decimal point and an optional exponent; or INF, -INF or NaN.
/// * `by` - The whole number to multiply it by, more than 0.
///
/// # Returns
///
/// The product in decimal, an infinity or NaN as written, or `None` if
/// `v` isn't a number in that form or its exponent is out of range.
fn times(v: &str, by: u32) -> Option<String> {
    let t = v.trim();
    if matches!(t, "INF" | "+INF" | "-INF" | "NaN") {
        return Some(t.to_string());
    }
    let (sign, t) = match t.as_bytes().first() {
        Some(b'-') => ("-", &t[1..]),
        Some(b'+') => ("", &t[1..]),
        _ => ("", t),
    };
    let (mantissa, exp) = match t.find(['e', 'E']) {
        Some(i) => (&t[..i], t[i + 1..].parse::<i32>().ok()?),
        None => (t, 0),
    };
    let (whole, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if (whole.is_empty() && frac.is_empty()) || !digits(whole) || !digits(frac)
    {
        return None;
    }
    // The product's digits, least significant first; the value is they
    // times ten to the power of `point`.
    let mut out: Vec<u8> = Vec::new();
    let mut carry = 0u64;
    for b in whole.bytes().chain(frac.bytes()).rev() {
        let x = u64::from(b - b'0') * u64::from(by) + carry;
        out.push((x % 10) as u8);
        carry = x / 10;
    }
    while carry > 0 {
        out.push((carry % 10) as u8);
        carry /= 10;
    }
    let mut point = exp.checked_sub(i32::try_from(frac.len()).ok()?)?;
    while point < 0 && out.first() == Some(&0) {
        out.remove(0);
        point += 1;
    }
    while out.len() > 1 && out.last() == Some(&0) {
        out.pop();
    }
    if out == [0] {
        return Some("0".to_string());
    }
    let text: String = out.iter().rev().map(|d| char::from(b'0' + d)).collect();
    // Written plainly where that is short, and with an exponent where it
    // would be mostly zeros.
    let n = i32::try_from(text.len()).ok()?;
    Some(if (0..=20).contains(&point) {
        format!("{sign}{text}{}", "0".repeat(point as usize))
    } else if point < 0 && -point < n {
        let (i, f) = text.split_at((n + point) as usize);
        format!("{sign}{i}.{f}")
    } else if point < 0 && -point - n <= 20 {
        format!("{sign}0.{}{text}", "0".repeat((-point - n) as usize))
    } else {
        format!("{sign}{text}E{point}")
    })
}

/// The names of a document's array and aggregate argument types.
///
/// # Arguments
///
/// * `doc` - The document.
///
/// # Returns
///
/// The names, without their SpaceSystems' paths.
fn compound_argument_types(doc: &mut Document) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut f = |e: &mut Element, _: &[String]| {
        if matches!(e.local(), "ArrayArgumentType" | "AggregateArgumentType") {
            names.extend(e.get("name"));
        }
    };
    visit(root_mut(doc), &mut Vec::new(), &mut f);
    names
}

/// The attributes of an alarm that say when it is raised or cleared,
/// which a ContextAlarm given its type's DefaultAlarm's conditions takes
/// with them.
const ALARM_ATTRS: [&str; 3] =
    ["defaultAlarmLevel", "minConformance", "minViolations"];

/// Whether an alarm, a DefaultAlarm or a ContextAlarm, defines any alarm
/// condition: any content but its ContextMatch and its ancillary data,
/// or a default level other than normal.
///
/// # Arguments
///
/// * `e` - The alarm.
///
/// # Returns
///
/// True if it defines one.
fn defines_alarm(e: &Element) -> bool {
    e.elements()
        .any(|c| !matches!(c.local(), "ContextMatch" | "AncillaryDataSet"))
        || e.get("defaultAlarmLevel")
            .is_some_and(|l| l.trim() != "normal")
}

/// A copy of an element and everything in it, each element of it given
/// id 0, for the step to number as new.
///
/// # Arguments
///
/// * `e` - The element.
///
/// # Returns
///
/// The copy.
fn fresh_copy(e: &Element) -> Element {
    let mut c = e.clone();
    let mut f = |k: &mut Element, _: &[String]| k.id = 0;
    visit(&mut c, &mut Vec::new(), &mut f);
    c
}

/// Gives a ContextAlarm that defines no alarm its type's DefaultAlarm's
/// conditions, in place of any it had, so that it gives what the
/// DefaultAlarm gives and later contexts are not consulted.
///
/// # Arguments
///
/// * `ca`      - The ContextAlarm.
/// * `default` - The type's DefaultAlarm.
fn give_default_alarm(ca: &mut Element, default: &Element) {
    for a in ALARM_ATTRS {
        take_attr(ca, a);
        if let Some(v) = default.get(a) {
            put_attr(ca, a, &v);
        }
    }
    // The DefaultAlarm's content comes in the order a ContextAlarm has
    // it, before the ContextMatch, which ends a ContextAlarm in 1.2.
    let mut at = child_index(ca, "ContextMatch").unwrap_or(0);
    for c in default.elements() {
        if c.local() != "AncillaryDataSet" {
            put_child(ca, at, Node::Element(fresh_copy(c)));
            at += 1;
        }
    }
}

/// The rules of the step from XTCE 1.2 to 1.3, applied to one element.
///
/// # Arguments
///
/// * `e`        - The element.
/// * `path`     - The places of it and its ancestors, outermost first.
/// * `cx`       - The answers to needs and the readings of open points.
/// * `compound` - The names of the document's array and aggregate
///                argument types.
/// * `out`      - What the rules find, added to.
fn rules_up_12_13(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    compound: &BTreeSet<String>,
    out: &mut Vec<Record>,
) {
    let here = place(path);
    // 12-timeassoc-unit: the units are spelt as TimeUnitsType's, and a
    // Julian year, exactly 365.25 days, becomes seconds, as 1.3's years
    // have no stated length.
    if e.local() == "TimeAssociation" {
        if let Some(u) = e.get("unit") {
            let new = match u.as_str() {
                "si_nanosecond" => Some("nanoseconds"),
                "si_microsecond" => Some("microseconds"),
                "si_millsecond" => Some("milliseconds"),
                "si_second" | "julianYear" => Some("seconds"),
                "minute" => Some("minutes"),
                "day" => Some("days"),
                _ => None,
            };
            match new {
                Some(n) => {
                    put_attr(e, "unit", n);
                    out.push(Record::Changed(format!(
                        "{here}: unit {u} -> {n}"
                    )));
                }
                None => out.push(Record::Refused(
                    e.id,
                    format!(
                        "{here}: the unit {u} has no XTCE 1.3 \
                     equivalent; give the offset in another unit \
                     first"
                    ),
                )),
            }
            let offset = e.get("offset");
            if let (true, Some(o)) = (u == "julianYear", offset) {
                match times(&o, JULIAN_YEAR) {
                    Some(t) => {
                        put_attr(e, "offset", &t);
                        out.push(Record::Changed(format!(
                            "{here}: offset {o} Julian years -> {t} \
                             seconds"
                        )));
                    }
                    None => out.push(Record::Refused(
                        e.id,
                        format!(
                            "{here}: the offset {o:?} isn't a number this \
                             conversion can multiply by the {JULIAN_YEAR} \
                             seconds of a Julian year; write it in \
                             decimal digits"
                        ),
                    )),
                }
            }
        }
    }
    // 12-timeunits-picoseconds: 1.2's TimeUnitsType spells picoseconds
    // with a capital S, in a time encoding's units and in a
    // ChangePerSecondAlarmRanges's timeUnits.
    for (el, a) in [
        ("Encoding", "units"),
        ("ChangePerSecondAlarmRanges", "timeUnits"),
    ] {
        if e.local() == el && e.get(a).as_deref() == Some("picoSeconds") {
            put_attr(e, a, "picoseconds");
            out.push(Record::Changed(format!(
                "{here}: @{a} picoSeconds -> picoseconds"
            )));
        }
    }
    // 12-fixedinteger-decimal: 1.2 lets a whole number of
    // FixedIntegerValueType be written with a 0x, 0o or 0b prefix, and
    // 1.3 says such numbers are base 10 (contradictory 46), so they are
    // written in decimal.
    for (el, a) in [
        ("IntegerArgumentType", "initialValue"),
        ("SequenceContainer", "idlePattern"),
    ] {
        if e.local() != el {
            continue;
        }
        if let Some(v) = e.get(a) {
            if let Some(d) = to_decimal(&v) {
                put_attr(e, a, &d);
                out.push(Record::Changed(format!("{here}: @{a} {v} -> {d}")));
            }
        }
    }
    // 12-container-binaryencoding: a container's BinaryEncoding
    // has no bit or byte order in 1.3.  1.2's ContainerType, which
    // holds it, is the base of a SequenceContainer and of both kinds
    // of CommandContainer: a MetaCommand's and a CommandContainerSet's.
    if e.local() == "BinaryEncoding"
        && path.len() >= 2
        && (ends_with(&path[..path.len() - 1], &["SequenceContainer"])
            || ends_with(&path[..path.len() - 1], &["CommandContainer"]))
    {
        for (a, default) in [
            ("bitOrder", "mostSignificantBitFirst"),
            ("byteOrder", "mostSignificantByteFirst"),
        ] {
            // Another order changes the values decoded, so it is refused,
            // by tcs-xtcee convert as well, never reported lost.
            if let Some(v) = take_attr(e, a) {
                if v.trim() != default {
                    out.push(Record::Refused(
                        e.id,
                        format!(
                            "{here}: @{a}=\"{v}\": tcs-xtce can't yet read \
                             a container's own bit or byte order \
                             (contradictory 2), and XTCE 1.3 has no place \
                             for one; give the order in the encodings of \
                             the container's entries instead"
                        ),
                    ));
                }
            }
        }
    }
    // 12-derivation-mathop: a Derivation is no longer a calibrator.
    if e.local() == "Derivation" {
        for a in ["name", "shortDescription"] {
            if let Some(v) = take_attr(e, a) {
                out.push(Record::Lost(format!("{here}: @{a}=\"{v}\"")));
            }
        }
        if !take_children(e, "AncillaryDataSet").is_empty() {
            out.push(Record::Lost(format!("{here}: AncillaryDataSet")));
        }
    }
    // FrameStreamType/ServiceRef: no text in 1.3 (v12-service-ref).  An
    // empty text, or one naming the attribute's service, says nothing
    // more; one naming another leaves open which service is meant.
    if e.local() == "ServiceRef" && e.has_text() {
        let t = e.text();
        let attr = e.get("serviceRef").unwrap_or_default();
        let differs = !t.trim().is_empty() && t.trim() != attr.trim();
        let what = format!(
            "the ServiceRef's text names the service {:?} and its \
             serviceRef attribute names {attr:?}, and XTCE 1.2 doesn't \
             say which is meant",
            t.trim()
        );
        if !differs
            || cx
                .point("v12-service-ref", e.id, &here, &what, out)
                .is_some()
        {
            e.children.clear();
            e.empty = true;
            if differs {
                out.push(Record::Lost(format!(
                    "{here}: its text {t:?}, by \
                     v12-service-ref:attribute-wins"
                )));
            }
        }
    }
    // v12-linear-slope: 1.2 gives an absent slope no default, and 1.3
    // reads one as 1.
    if e.local() == "LinearAdjustment" && e.get("slope").is_none() {
        let what = "it has no slope, to which XTCE 1.2 gives no default";
        if cx
            .point("v12-linear-slope", e.id, &here, what, out)
            .is_some()
        {
            put_attr(e, "slope", "1");
            out.push(Record::Changed(format!(
                "{here}: slope 1, by v12-linear-slope:slope-1"
            )));
        }
    }
    // v12-lookup-default: 1.3 requires a defaultValue, the value when no
    // lookup matches, and 1.2 doesn't say what happens then.  The reading
    // that fails the decoding or encoding then can't be written in 1.3,
    // so it isn't available yet.  An answer the editor was given is the
    // document's own value, not a reading.
    if e.local() == "DiscreteLookupList" && e.get("defaultValue").is_none() {
        let key = format!("{here}@defaultValue");
        match (
            cx.answers.get(&key),
            cx.readings.reading("v12-lookup-default"),
        ) {
            (Some(v), _) => {
                put_attr(e, "defaultValue", v);
                out.push(Record::Changed(format!(
                    "{here}: defaultValue {v}, as given"
                )));
            }
            (None, Reading::Ask) => out.push(Record::Need(
                key,
                format!(
                    "{here}: XTCE 1.3 needs a defaultValue, the \
                     value used when no lookup matches; 1.2 did not \
                     say what happens then.  Give a whole number."
                ),
                None,
            )),
            (None, _) => {
                cx.point(
                    "v12-lookup-default",
                    e.id,
                    &here,
                    "the DiscreteLookupList has no defaultValue, and XTCE \
                     1.2 doesn't say what happens when no lookup matches; \
                     the reading that fails the decoding or encoding then \
                     isn't available yet, as XTCE 1.3 can't say it",
                    out,
                );
            }
        }
    }
    // CRC/@width: required in 1.3, and 1.2 gives no rule for an absent
    // one (v12-crc-width).  An answer the editor was given for it is the
    // document's own value, not a reading.
    if e.local() == "CRC" && e.get("width").is_none() {
        let key = format!("{here}@width");
        let what = "the CRC has no width, which XTCE 1.3 requires and \
                    XTCE 1.2 gives no rule for";
        if let Some(w) = cx.answers.get(&key) {
            put_attr(e, "width", w);
            out.push(Record::Changed(format!("{here}: width {w}, as given")));
        } else if cx.point("v12-crc-width", e.id, &here, what, out).is_some() {
            // hexBinary holds whole bytes, two digits each, so a valid
            // polynomial has an even number of digits.
            let digits = e
                .elements()
                .find(|c| c.local() == "Polynomial")
                .map(|p| p.text().trim().len())
                .unwrap_or(0);
            let w = (digits.div_ceil(2) * 8).to_string();
            put_attr(e, "width", &w);
            out.push(Record::Changed(format!(
                "{here}: width {w}, 8 bits for each byte of the \
                 polynomial, by v12-crc-width:from-polynomial"
            )));
        }
    }
    // v12-crc-offset: 1.3 reads an absent bitsFromReference as 0, and
    // 1.2 gives it no default.
    if e.local() == "CRC" && e.get("bitsFromReference").is_none() {
        let what = "the CRC has no bitsFromReference, to which XTCE 1.2 \
                    gives no default, so where it starts isn't stated";
        if cx.point("v12-crc-offset", e.id, &here, what, out).is_some() {
            put_attr(e, "bitsFromReference", "0");
            out.push(Record::Changed(format!(
                "{here}: bitsFromReference 0, by v12-crc-offset:zero-offset"
            )));
        }
    }
    // v12-constant-name: 1.2 lets an algorithm's Constant leave out
    // the name the algorithm sees it by, which 1.3 requires, and never
    // says how an unnamed one reaches the algorithm.
    if e.local() == "Constant" && e.get("constantName").is_none() {
        cx.refuse_only(
            "v12-constant-name",
            e.id,
            &here,
            "the algorithm's Constant has no constantName, the name the \
             algorithm sees its value by, and XTCE 1.2 doesn't say how a \
             constant without one reaches the algorithm; give it a \
             constantName",
            out,
        );
    }
    // minConformance reads as 1 in 1.3 where 1.2 read it as
    // minViolations.
    if e.get("minViolations").is_some_and(|v| v.trim() != "1")
        && e.get("minConformance").is_none()
    {
        let v = e.get("minViolations").unwrap_or_default();
        put_attr(e, "minConformance", &v);
        out.push(Record::Changed(format!(
            "{here}: minConformance {v}, as 1.2 read it"
        )));
    }
    // 12-variable-string: 1.3 needs exactly one of LeadingSize and
    // TerminationChar.  With both, 1.2 says the terminator has no
    // function, so it goes; with neither, 1.2 doesn't say whether the
    // string ends at a 00 terminator or fills its size
    // (v12-variable-string).
    if e.local() == "Variable" {
        let has_lead = child_index(e, "LeadingSize").is_some();
        let has_term = child_index(e, "TerminationChar").is_some();
        if has_lead && has_term {
            take_children(e, "TerminationChar");
            out.push(Record::Changed(format!(
                "{here}: TerminationChar taken out, which 1.2 says \
                 has no meaning beside a LeadingSize"
            )));
        } else if !has_lead && !has_term {
            let what = "the variable-size string has neither a \
                        LeadingSize nor a TerminationChar, and XTCE 1.2 \
                        doesn't say whether it ends at a 00 terminator or \
                        fills its size";
            if cx
                .point("v12-variable-string", e.id, &here, what, out)
                .is_some()
            {
                let mut t = sibling(e, "TerminationChar", 0);
                t.empty = false;
                t.children.push(Node::Text("00".to_string()));
                let n = e.elements().count();
                put_child(e, n, Node::Element(t));
                out.push(Record::Changed(format!(
                    "{here}: TerminationChar 00, by \
                     v12-variable-string:terminator-00"
                )));
            }
        }
    }
    // v12-argument-initial-value: 1.2 lists the forms of an argument's
    // initialValue for scalar types alone; 1.3 adds JSON for arrays and
    // aggregates.
    if e.local() == "Argument" && e.get("initialValue").is_some() {
        let t = e.get("argumentTypeRef").unwrap_or_default();
        let name = t.rsplit('/').next().unwrap_or_default();
        if compound.contains(name) {
            let what = format!(
                "the argument has an initialValue and its type, {t:?}, \
                 is or may be an array or aggregate type (one of that \
                 name is), and XTCE 1.2 lists no form for such a value"
            );
            cx.point("v12-argument-initial-value", e.id, &here, &what, out);
        }
    }
    // empty-context-alarm: 1.3 says a matching ContextAlarm that
    // defines no alarm means no alarm; 1.2 says nothing of one, and may
    // mean the DefaultAlarm.  Where the type has no DefaultAlarm that
    // defines one, the two agree.
    let default = e
        .elements()
        .find(|c| c.local() == "DefaultAlarm")
        .filter(|d| defines_alarm(d))
        .cloned();
    if let (Some(default), Some(list)) =
        (default, child_mut(e, "ContextAlarmList"))
    {
        for c in &mut list.children {
            let Node::Element(ca) = c else { continue };
            if ca.local() != "ContextAlarm" || defines_alarm(ca) {
                continue;
            }
            let at = format!("{here}/ContextAlarmList/{}", label(ca));
            let what = "the ContextAlarm defines no alarm, and XTCE 1.2 \
                        doesn't say whether, when its context matches, \
                        that means no alarm or the DefaultAlarm's";
            let r = cx.point("empty-context-alarm", ca.id, &at, what, out);
            if r.as_deref() == Some("default-alarm") {
                give_default_alarm(ca, &default);
                out.push(Record::Changed(format!(
                    "{at}: given the DefaultAlarm's conditions, by \
                     empty-context-alarm:default-alarm"
                )));
            }
        }
    }
    // v12-argument-path: 1.2 lets an argument reference be a path, and
    // arguments are no SpaceSystem's members, so it never says what one
    // names; 1.3 allows the argument's name alone.
    let argref = match e.local() {
        "ArgumentAssignment" => Some("argumentName"),
        "ArgumentRefEntry" | "ArrayArgumentRefEntry" => Some("argumentRef"),
        _ => None,
    };
    if let Some(a) = argref {
        if let Some(n) = e.get(a).filter(|n| n.contains('/')) {
            cx.refuse_only(
                "v12-argument-path",
                e.id,
                &here,
                &format!(
                    "the argument reference {a}={n:?} is a path, and \
                     XTCE 1.2 never says what a path to an argument \
                     names, as arguments aren't a SpaceSystem's members; \
                     name the argument alone"
                ),
                out,
            );
        }
    }
}

/// The rules of the step from XTCE 1.3 to 1.2, applied to one element.
///
/// # Arguments
///
/// * `e`       - The element.
/// * `path`    - The places of it and its ancestors, outermost first.
/// * `cx`      - The answers to needs and the readings of open points.
/// * `out`     - What the rules find, added to.
fn rules_down_13_12(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    out: &mut Vec<Record>,
) {
    let here = place(path);
    if e.local() == "TimeAssociation" {
        // Hours and picoseconds have no 1.2 unit, but minutes and
        // nanoseconds do, so the offset is given in those instead.
        let scale = match e.get("unit").as_deref() {
            Some("hours") => Some(("minutes", 60.0)),
            Some("picoseconds") => Some(("nanoseconds", 0.001)),
            _ => None,
        };
        if let Some((unit, by)) = scale {
            let old = e.get("unit").unwrap_or_default();
            if let Some(off) = e.get("offset") {
                match off.trim().parse::<f64>() {
                    Ok(v) => put_attr(e, "offset", &(v * by).to_string()),
                    Err(_) => out.push(Record::Refused(
                        e.id,
                        format!("{here}: the offset {off} is not a number"),
                    )),
                }
            }
            put_attr(e, "unit", unit);
            out.push(Record::Changed(format!(
                "{here}: the offset given in {unit} rather than {old}"
            )));
        }
        if let Some(u) = e.get("unit") {
            let old = match u.as_str() {
                "nanoseconds" => Some("si_nanosecond"),
                "microseconds" => Some("si_microsecond"),
                "milliseconds" => Some("si_millsecond"),
                "seconds" => Some("si_second"),
                "minutes" => Some("minute"),
                "days" => Some("day"),
                _ => None,
            };
            match old {
                Some(o) => {
                    put_attr(e, "unit", o);
                    out.push(Record::Changed(format!(
                        "{here}: unit {u} -> {o}"
                    )));
                }
                None => out.push(Record::Refused(
                    e.id,
                    format!(
                        "{here}: the unit {u} has no XTCE 1.2 \
                     equivalent; give the offset in another unit \
                     first"
                    ),
                )),
            }
        }
    }
    if e.local() == "Encoding"
        && e.get("units").as_deref() == Some("picoseconds")
    {
        put_attr(e, "units", "picoSeconds");
        out.push(Record::Changed(format!(
            "{here}: picoseconds -> picoSeconds"
        )));
    }
    // A Derivation's type, MathOperationType, is abstract in the
    // 1.2 schema, so no 1.2 document can hold one.
    if e.local() == "Derivation"
        && ends_with(path, &["ParameterToSet", "Derivation"])
    {
        out.push(Record::Refused(
            e.id,
            format!(
                "{here}: XTCE 1.2's schema makes a Derivation's type \
             abstract, so no 1.2 document can have one; take it out \
             first"
            ),
        ));
    }
    // FrameStreamType/ServiceRef holds the service's name as its
    // text in 1.2 as well as in serviceRef.
    if e.local() == "ServiceRef" && !e.has_text() {
        if let Some(r) = e.get("serviceRef") {
            e.children = vec![Node::Text(crate::tree::escape(&r, '\0'))];
            e.empty = false;
        }
    }
    // A command container's BinaryEncoding needs a SizeInBits in
    // 1.2, which 1.3 lets it leave out.
    if e.local() == "BinaryEncoding"
        && path.len() >= 2
        && ends_with(&path[..path.len() - 1], &["CommandContainer"])
        && child_index(e, "SizeInBits").is_none()
    {
        let key = format!("{here}/SizeInBits");
        match cx.answers.get(&key) {
            Some(v) => {
                let mut size = sibling(e, "SizeInBits", 0);
                let mut fv = sibling(e, "FixedValue", 0);
                fv.empty = false;
                fv.children.push(Node::Text(v.trim().to_string()));
                size.empty = false;
                size.children.push(Node::Element(fv));
                put_child(e, 0, Node::Element(size));
            }
            None => out.push(Record::Need(
                key,
                format!(
                    "{here}: XTCE 1.2 needs the encoding's size in \
                     bits, which this document leaves out.  Give a \
                     whole number of bits."
                ),
                None,
            )),
        }
    }
    // Parity's bitsFromReference was required in 1.2.
    if e.local() == "Parity" && e.get("bitsFromReference").is_none() {
        put_attr(e, "bitsFromReference", "0");
    }
    // LinearAdjustment's slope had no default in 1.2.
    if e.local() == "LinearAdjustment" && e.get("slope").is_none() {
        put_attr(e, "slope", "1");
        out.push(Record::Changed(format!(
            "{here}: slope 1, the 1.3 default, written out"
        )));
    }
    if e.local() == "DiscreteLookupList" {
        if let Some(v) = take_attr(e, "defaultValue") {
            out.push(Record::Lost(format!("{here}: @defaultValue=\"{v}\"")));
        }
    }
    if e.local() == "ArgumentAssignment" || e.local() == "ParameterRefEntry" {
        for a in ["argumentName", "parameterRef"] {
            if let Some(v) = e.get(a) {
                let parts = v.split('/').next_back().unwrap_or("");
                if parts.contains('[') || parts.contains('.') {
                    out.push(Record::Refused(
                        e.id,
                        format!(
                            "{here}: the reference {v} names a member or \
                         an array element, which XTCE 1.2 cannot"
                        ),
                    ));
                }
            }
        }
    }
    if e.local() == "Variable"
        && child_index(e, "DynamicValue").is_none()
        && child_index(e, "DiscreteLookupList").is_none()
    {
        out.push(Record::Refused(
            e.id,
            format!(
                "{here}: XTCE 1.2 needs a DynamicValue or \
             DiscreteLookupList in a variable string; add one first"
            ),
        ));
    }
    // systemType and assetType are new; unknown is no loss.
    if e.local() == "SpaceSystem" {
        if let Some(v) = take_attr(e, "systemType") {
            if v != "unknown" {
                out.push(Record::Lost(format!("{here}: @systemType=\"{v}\"")));
            }
        }
    }
}

/// The rules of the step from XTCE 1.1 to 1.2, applied to one element.
///
/// # Arguments
///
/// * `e`       - The element.
/// * `path`    - The places of it and its ancestors, outermost first.
/// * `cx`      - The answers to needs and the readings of open points.
/// * `out`     - What the rules find, added to.
fn rules_up_11_12(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    out: &mut Vec<Record>,
) {
    let here = place(path);
    if e.local() == "EnumerationAlarm"
        && rename_attr(e, "enumerationValue", "enumerationLabel")
    {
        out.push(Record::Changed(format!(
            "{here}: enumerationValue -> enumerationLabel"
        )));
    }
    if e.local() == "ArrayArgumentRefEntry"
        && rename_attr(e, "parameterRef", "argumentRef")
    {
        out.push(Record::Changed(format!(
            "{here}: parameterRef -> argumentRef"
        )));
    }
    // 11-integer encodings' spelling.
    if let Some(enc) = e.get("encoding") {
        let new = match enc.as_str() {
            "twosCompliment" => Some("twosComplement"),
            "onesCompliment" => Some("onesComplement"),
            _ => None,
        };
        if let Some(n) = new {
            put_attr(e, "encoding", n);
            out.push(Record::Changed(format!("{here}: {enc} -> {n}")));
        }
    }
    // 11-fixedinteger-lexical: only attributes 1.1 types as
    // FixedIntegerValueType; strings and the like keep what they hold.
    for &a in fixed_integer_attributes(e, path) {
        if let Some(v) = e.get(a) {
            if let Some(d) = to_decimal(&v) {
                put_attr(e, a, &d);
                out.push(Record::Changed(format!("{here}: @{a} {v} -> {d}")));
            }
        }
    }
    if e.local() == "FixedValue" {
        let t = e.text();
        if let Some(d) = to_decimal(&t) {
            let comments: Vec<Node> = e
                .children
                .iter()
                .filter(|c| matches!(c, Node::Comment(_)))
                .cloned()
                .collect();
            e.children = vec![Node::Text(d.clone())];
            e.children.extend(comments);
            out.push(Record::Changed(format!("{here}: {} -> {d}", t.trim())));
        }
    }
    // ThisParameterOperand: any content in 1.1, empty in 1.2.
    if e.local() == "ThisParameterOperand" && !e.children.is_empty() {
        let held = e.text();
        e.children.clear();
        e.empty = true;
        if !held.trim().is_empty() || e.elements().next().is_some() {
            out.push(Record::Lost(format!(
                "{here}: what it held, {:?}, which 1.2 requires to \
                 be empty",
                held.trim()
            )));
        }
    }
    // 11-polynomial-exponent.
    if e.local() == "Term" {
        if let Some(x) = e.get("exponent") {
            match x.trim().parse::<f64>() {
                Ok(f) if f >= 0.0 && f.fract() == 0.0 => {
                    let w = (f as u64).to_string();
                    if w != x.trim() {
                        put_attr(e, "exponent", &w);
                    }
                }
                _ => out.push(Record::Refused(
                    e.id,
                    format!(
                        "{here}: the exponent {x} is not a whole number \
                     0 or more, which 1.2 requires"
                    ),
                )),
            }
        }
    }
    // NumberFormat's thousands grouping: 1.1 defaulted it on.
    if e.local() == "NumberFormat" && e.get("showThousandsGrouping").is_none() {
        put_attr(e, "showThousandsGrouping", "true");
        out.push(Record::Changed(format!(
            "{here}: showThousandsGrouping true, 1.1's default, \
             written out"
        )));
    }
    // 11-linear-slope: an absent 1.1 slope is 0.
    if e.local() == "LinearAdjustment" && e.get("slope").is_none() {
        put_attr(e, "slope", "0");
        out.push(Record::Changed(format!(
            "{here}: slope 0, 1.1's default, written out; check \
             that it is what was meant"
        )));
    }
    // FixedValueEntry's sizeInBits became required.
    if e.local() == "FixedValueEntry" && e.get("sizeInBits").is_none() {
        let n = e.get("binaryValue").map_or(0, |b| b.trim().len()) * 4;
        if n == 0 {
            out.push(Record::Refused(
                e.id,
                format!(
                    "{here}: has neither sizeInBits nor a binaryValue \
                 to take it from"
                ),
            ));
        } else {
            put_attr(e, "sizeInBits", &n.to_string());
            out.push(Record::Changed(format!(
                "{here}: sizeInBits {n}, from binaryValue's digits"
            )));
        }
    }
    // lastEntryForThisArrayInstance has no 1.2 form.
    if let Some(v) = take_attr(e, "lastEntryForThisArrayInstance") {
        if v.trim() == "true" || v.trim() == "1" {
            out.push(Record::Lost(format!(
                "{here}: @lastEntryForThisArrayInstance=\"{v}\""
            )));
        }
    }
    // A calibrator's LongDescription and AliasSet.
    if matches!(e.local(), "DefaultCalibrator" | "Calibrator") {
        for n in ["LongDescription", "AliasSet"] {
            if !take_children(e, n).is_empty() {
                out.push(Record::Lost(format!("{here}: {n}")));
            }
        }
    }
    // consequenceLevel's values were replaced.
    if let Some(c) = e.get("consequenceLevel") {
        let key = format!("{here}@consequenceLevel");
        let new = match c.as_str() {
            "none" => Some("normal".to_string()),
            "critical" => Some("critical".to_string()),
            _ => cx.answers.get(&key).cloned(),
        };
        match new {
            Some(n) => {
                if n != c {
                    put_attr(e, "consequenceLevel", &n);
                    out.push(Record::Changed(format!(
                        "{here}: consequenceLevel {c} -> {n}"
                    )));
                }
            }
            None => out.push(Record::Need(
                key,
                format!(
                    "{here}: consequenceLevel {c} has no XTCE 1.2 \
                     equivalent.  Give one of normal, vital, \
                     critical, forbidden, user1, user2."
                ),
                Some("normal".to_string()),
            )),
        }
    }
    // 11-timeassoc-offset: a date, which cannot be a number of
    // seconds.
    if e.local() == "TimeAssociation" && e.get("offset").is_some() {
        out.push(Record::Refused(
            e.id,
            format!(
                "{here}: its offset is a date in XTCE 1.1 and a number \
             of seconds in 1.2; take it out, then give it again \
             after converting"
            ),
        ));
    }
    // 11-validrange-applies: onto the ValidRange.
    if matches!(e.local(), "FloatParameterType" | "IntegerParameterType") {
        if let Some(v) = take_attr(e, "validRangeAppliesToCalibrated") {
            if let Some(r) = child_mut(e, "ValidRange") {
                put_attr(r, "validRangeAppliesToCalibrated", &v);
            }
        }
    }
    // 11-argtype-validrange: into a ValidRangeSet, the one the type
    // has or a new one, first.
    if matches!(e.local(), "FloatArgumentType" | "IntegerArgumentType") {
        let applies = take_attr(e, "validRangeAppliesToCalibrated");
        let ranges = take_children(e, "ValidRange");
        let id = e.id;
        if !ranges.is_empty() {
            if child_index(e, "ValidRangeSet").is_none() {
                let set = sibling(e, "ValidRangeSet", 0);
                // It is the last child 1.2 allows an argument type.
                let at = e.elements().count();
                put_child(e, at, Node::Element(set));
            }
            let set = child_mut(e, "ValidRangeSet").expect("put in above");
            let had = set.get("validRangeAppliesToCalibrated");
            match (&applies, &had) {
                (Some(a), Some(h)) if a.trim() != h.trim() => {
                    out.push(Record::Refused(
                        id,
                        format!(
                            "{here}: its ValidRange and its ValidRangeSet \
                         say differently whether they apply to the \
                         calibrated value, which 1.2 cannot; make \
                         them agree first"
                        ),
                    ));
                }
                (Some(a), None) => {
                    put_attr(set, "validRangeAppliesToCalibrated", a)
                }
                _ => {}
            }
            for (i, r) in ranges.into_iter().enumerate() {
                put_child(set, i, Node::Element(r));
            }
            out.push(Record::Changed(format!(
                "{here}: ValidRange put in its ValidRangeSet"
            )));
        }
    }
    // 11-byteorder: the list becomes one attribute.
    if let Some(i) = child_index(e, "ByteOrderList") {
        let list = take_children(e, "ByteOrderList");
        let _ = i;
        let order: Vec<String> = list
            .first()
            .map(|l| {
                l.elements()
                    .filter_map(|b| b.get("byteSignificance"))
                    .map(|s| s.trim().to_string())
                    .collect()
            })
            .unwrap_or_default();
        let n = order.len();
        let msb: Vec<String> = (0..n).rev().map(|i| i.to_string()).collect();
        let lsb: Vec<String> = (0..n).map(|i| i.to_string()).collect();
        let value = if order == msb {
            None
        } else if order == lsb {
            Some("leastSignificantByteFirst".to_string())
        } else if order
            .iter()
            .all(|s| s.parse::<u32>().is_ok_and(|v| v <= 15))
        {
            Some(order.join(","))
        } else {
            out.push(Record::Refused(
                e.id,
                format!(
                    "{here}: the byte order {} names a byte above 15, \
                 which XTCE 1.2 cannot",
                    order.join(",")
                ),
            ));
            None
        };
        if let Some(v) = value {
            put_attr(e, "byteOrder", &v);
        }
        out.push(Record::Changed(format!(
            "{here}: ByteOrderList -> byteOrder"
        )));
    }
    // 11-crc-polynomial: Terms become hex and a width.
    if e.local() == "CRC" {
        if let Some(p) = child_mut(e, "Polynomial") {
            let terms: Vec<(String, String)> = p
                .elements()
                .map(|t| {
                    (
                        t.get("coefficient").unwrap_or_default(),
                        t.get("exponent").unwrap_or_default(),
                    )
                })
                .collect();
            if !terms.is_empty() {
                let mut width = 0u32;
                let mut bits = 0u128;
                let mut ok = true;
                for (c, x) in &terms {
                    let x: u32 = match x.trim().parse::<f64>() {
                        Ok(f) if f >= 0.0 && f.fract() == 0.0 && f < 128.0 => {
                            f as u32
                        }
                        _ => {
                            ok = false;
                            0
                        }
                    };
                    match c.trim() {
                        "1" => {
                            width = width.max(x);
                            bits |= 1u128 << x;
                        }
                        "0" => {}
                        _ => ok = false,
                    }
                }
                if ok && width > 0 {
                    bits &= !(1u128 << width);
                    let digits = width.div_ceil(8) as usize * 2;
                    let hex = format!("{bits:0digits$X}");
                    p.children = vec![Node::Text(hex.clone())];
                    p.empty = false;
                    put_attr(e, "width", &width.to_string());
                    out.push(Record::Changed(format!(
                        "{here}: polynomial terms -> {hex}, width {width}"
                    )));
                } else {
                    out.push(Record::Refused(
                        e.id,
                        format!(
                            "{here}: the polynomial's terms are not each \
                         a coefficient 0 or 1 and a whole exponent"
                        ),
                    ));
                }
            }
        }
    }
    // 11-customalarm-wrap.
    if e.local() == "CustomAlarm" && child_index(e, "InputAlgorithm").is_none()
    {
        let mut inner = sibling(e, "InputAlgorithm", 0);
        inner.attrs = std::mem::take(&mut e.attrs);
        if let Some(a) = inner.attrs.first_mut() {
            a.lead = " ".to_string();
        }
        inner.children = std::mem::take(&mut e.children);
        inner.empty = inner.children.is_empty();
        strip_space(&mut inner);
        e.children.clear();
        put_child(e, 0, Node::Element(inner));
        out.push(Record::Changed(format!(
            "{here}: wrapped in an InputAlgorithm"
        )));
    }
    // 11-array-dimensions.
    if matches!(e.local(), "ArrayParameterType" | "ArrayArgumentType")
        && child_index(e, "DimensionList").is_none()
    {
        if let Some(n) = take_attr(e, "numberOfDimensions") {
            let dims: usize = n.trim().parse().unwrap_or(0);
            let mut list = sibling(e, "DimensionList", 0);
            for d in 0..dims {
                let key = format!("{here}/Dimension[{d}]@size");
                let Some(size) = cx.answers.get(&key) else {
                    out.push(Record::Need(
                        key,
                        format!(
                            "{here}: XTCE 1.2 needs the size of \
                             dimension {d}, which 1.1 does not \
                             hold.  Give the number of elements."
                        ),
                        None,
                    ));
                    continue;
                };
                let last = size.trim().parse::<i64>().unwrap_or(1) - 1;
                let mut dim = sibling(e, "Dimension", 0);
                let mut start = sibling(e, "StartingIndex", 0);
                let mut fv = sibling(e, "FixedValue", 0);
                fv.empty = false;
                fv.children.push(Node::Text("0".to_string()));
                start.empty = false;
                start.children.push(Node::Element(fv));
                let mut end = sibling(e, "EndingIndex", 0);
                let mut fv = sibling(e, "FixedValue", 0);
                fv.empty = false;
                fv.children.push(Node::Text(last.to_string()));
                end.empty = false;
                end.children.push(Node::Element(fv));
                dim.empty = false;
                dim.children.push(Node::Element(start));
                dim.children.push(Node::Element(end));
                list.empty = false;
                list.children.push(Node::Element(dim));
            }
            let n = e.elements().count();
            put_child(e, n, Node::Element(list));
        }
    }
}

/// The rules of the step from XTCE 1.2 to 1.1, applied to one element.
///
/// # Arguments
///
/// * `e`       - The element.
/// * `path`    - The places of it and its ancestors, outermost first.
/// * `cx`      - The answers to needs and the readings of open points.
/// * `out`     - What the rules find, added to.
fn rules_down_12_11(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    out: &mut Vec<Record>,
) {
    // No rule of this step asks anything, so there is nothing to answer.
    let _ = cx;
    let here = place(path);
    if e.local() == "ArgumentAssignment"
        || (e.local() == "Argument"
            && ends_with(
                path,
                &["MetaCommandStep", "ArgumentList", "Argument"],
            ))
    {
        rename_attr(e, "argumentName", "name");
        rename_attr(e, "argumentValue", "value");
    }
    if e.local() == "EnumerationAlarm"
        && rename_attr(e, "enumerationLabel", "enumerationValue")
    {
        out.push(Record::Changed(format!(
            "{here}: enumerationLabel -> enumerationValue"
        )));
    }
    if e.local() == "ArrayArgumentRefEntry"
        && rename_attr(e, "argumentRef", "parameterRef")
    {
        out.push(Record::Changed(format!(
            "{here}: argumentRef -> parameterRef"
        )));
    }
    if let Some(enc) = e.get("encoding") {
        let old = match enc.as_str() {
            "twosComplement" => Some("twosCompliment"),
            "onesComplement" => Some("onesCompliment"),
            _ => None,
        };
        if let Some(o) = old {
            put_attr(e, "encoding", o);
        }
    }
    if e.local() == "NumberFormat" && e.get("showThousandsGrouping").is_none() {
        put_attr(e, "showThousandsGrouping", "false");
    }
    if e.local() == "LinearAdjustment" && e.get("slope").is_none() {
        put_attr(e, "slope", "1");
    }
    if let Some(c) = e.get("consequenceLevel") {
        match c.as_str() {
            "normal" => put_attr(e, "consequenceLevel", "none"),
            "critical" => {}
            other => out.push(Record::Refused(
                e.id,
                format!(
                    "{here}: consequenceLevel {other} has no XTCE 1.1 \
                 equivalent; make it normal or critical first"
                ),
            )),
        }
    }
    if e.local() == "CustomAlarm" {
        if let Some(inner) = take_children(e, "InputAlgorithm").pop() {
            for a in ["name", "shortDescription"] {
                if let Some(v) = take_attr(e, a) {
                    out.push(Record::Lost(format!("{here}: @{a}=\"{v}\"")));
                }
            }
            if !take_children(e, "AncillaryDataSet").is_empty() {
                out.push(Record::Lost(format!("{here}: AncillaryDataSet")));
            }
            e.attrs = inner.attrs;
            e.children = inner.children;
            e.empty = e.children.is_empty();
        }
    }
    if let Some(order) = take_attr(e, "byteOrder") {
        match order.as_str() {
            "mostSignificantByteFirst" => {}
            "leastSignificantByteFirst" => {
                let size = e
                    .get("sizeInBits")
                    .and_then(|s| s.trim().parse::<usize>().ok());
                match size {
                    Some(bits) if bits % 8 == 0 && bits >= 16 => {
                        let list: Vec<String> =
                            (0..bits / 8).map(|i| i.to_string()).collect();
                        put_byte_list(e, &list);
                    }
                    _ => out.push(Record::Refused(
                        e.id,
                        format!(
                            "{here}: least significant byte first needs \
                         the size in bytes, which this encoding \
                         does not give"
                        ),
                    )),
                }
            }
            list => {
                let items: Vec<String> =
                    list.split(',').map(|s| s.trim().to_string()).collect();
                put_byte_list(e, &items);
            }
        }
    }
    if e.local() == "CRC" {
        for n in ["InitRemainder", "FinalXOR"] {
            if child_index(e, n).is_some() {
                out.push(Record::Refused(
                    e.id,
                    format!("{here}: XTCE 1.1 cannot give a CRC's {n}"),
                ));
            }
        }
        let width = take_attr(e, "width");
        if let Some(p) = child_mut(e, "Polynomial") {
            let hex = p.text().trim().to_string();
            let width: u32 = width
                .and_then(|w| w.trim().parse().ok())
                .unwrap_or(hex.len() as u32 * 4);
            match u128::from_str_radix(&hex, 16) {
                Ok(bits) => {
                    p.children.clear();
                    let mut terms = Vec::new();
                    for x in (0..width).rev() {
                        if x < 128 && bits & (1u128 << x) != 0 {
                            terms.push(x);
                        }
                    }
                    let mut t = sibling(p, "Term", 0);
                    put_attr(&mut t, "coefficient", "1");
                    put_attr(&mut t, "exponent", &width.to_string());
                    p.children.push(Node::Element(t));
                    for x in terms {
                        let mut t = sibling(p, "Term", 0);
                        put_attr(&mut t, "coefficient", "1");
                        put_attr(&mut t, "exponent", &x.to_string());
                        p.children.push(Node::Element(t));
                    }
                    p.empty = false;
                }
                Err(_) => out.push(Record::Refused(
                    e.id,
                    format!("{here}: the polynomial {hex} is not hexadecimal"),
                )),
            }
        }
    }
    if matches!(e.local(), "ArrayParameterType" | "ArrayArgumentType") {
        if let Some(list) = take_children(e, "DimensionList").pop() {
            let n = list.elements().count();
            put_attr(e, "numberOfDimensions", &n.to_string());
            out.push(Record::Lost(format!(
                "{here}: the sizes of its {n} dimension(s), which \
                 XTCE 1.1 cannot give"
            )));
        }
    }
    if matches!(e.local(), "FloatParameterType" | "IntegerParameterType") {
        if let Some(v) = child_mut(e, "ValidRange")
            .and_then(|r| take_attr(r, "validRangeAppliesToCalibrated"))
        {
            put_attr(e, "validRangeAppliesToCalibrated", &v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A document of a version holding some XML.
    ///
    /// # Arguments
    ///
    /// * `v`      - The version.
    /// * `inside` - What the SpaceSystem holds.
    ///
    /// # Returns
    ///
    /// The document.
    fn doc(v: Version, inside: &str) -> Document {
        Document::parse(&format!(
            "<?xml version=\"1.0\"?>\n<!-- top -->\n\
             <SpaceSystem xmlns=\"{}\" name=\"S\">{inside}</SpaceSystem>\n",
            v.namespace()
        ))
        .unwrap()
    }

    #[test]
    fn moves_the_namespace_and_keeps_comments() {
        let d = doc(
            Version::V1_2,
            "<!-- here --><TelemetryMetaData><!-- in --></TelemetryMetaData>",
        );
        let o = convert(&d, Version::V1_3, &Answers::new());
        assert!(o.refused.is_empty(), "{:?}", o.refused);
        let text = o.doc.unwrap().write();
        assert!(text.contains(Version::V1_3.namespace()));
        assert!(text.contains("<!-- top -->"));
        assert!(text.contains("<!-- here --><TelemetryMetaData><!-- in -->"));
    }

    #[test]
    fn renames_on_the_way_up_and_back() {
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
            <BinaryParameterType name=\"b\"><UnitSet/>\
            <BinaryDataEncoding><SizeInBits><FixedValue>8</FixedValue>\
            </SizeInBits></BinaryDataEncoding>\
            <BinaryContextAlarmList><ContextAlarm><ContextMatch>\
            <Comparison parameterRef=\"p\" value=\"1\"/></ContextMatch>\
            </ContextAlarm></BinaryContextAlarmList>\
            </BinaryParameterType></ParameterTypeSet></TelemetryMetaData>";
        let d = doc(Version::V1_2, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let o = convert(&d, Version::V1_3, &Answers::new());
        assert!(o.refused.is_empty(), "{:?}", o.refused);
        let up = o.doc.unwrap();
        assert!(up.write().contains("<ContextAlarmList>"));
        let back = convert(&up, Version::V1_2, &Answers::new());
        assert!(back.refused.is_empty(), "{:?}", back.refused);
        assert_eq!(back.doc.unwrap().write(), d.write());
    }

    #[test]
    fn asks_for_what_the_document_does_not_say() {
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
            <StringParameterType name=\"s\"><StringDataEncoding>\
            <Variable maxSizeInBits=\"64\"><DiscreteLookupList>\
            <DiscreteLookup value=\"8\"><Comparison parameterRef=\"p\" \
            value=\"1\"/></DiscreteLookup></DiscreteLookupList>\
            <TerminationChar>00</TerminationChar></Variable>\
            </StringDataEncoding></StringParameterType>\
            </ParameterTypeSet></TelemetryMetaData>";
        let d = doc(Version::V1_2, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let o = convert(&d, Version::V1_3, &Answers::new());
        assert!(!o.done());
        assert_eq!(o.needs.len(), 1, "{:?}", o.needs);
        let mut a = Answers::new();
        a.insert(o.needs[0].key.clone(), "0".to_string());
        let o = convert(&d, Version::V1_3, &a);
        assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
        assert!(o.doc.unwrap().write().contains("defaultValue=\"0\""));
    }

    #[test]
    fn reports_what_a_downgrade_loses() {
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
            <IntegerParameterType name=\"i\"><IntegerDataEncoding/>\
            <DefaultAlarm disabled=\"true\"/>\
            </IntegerParameterType></ParameterTypeSet></TelemetryMetaData>";
        let d = doc(Version::V1_3, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let o = convert(&d, Version::V1_2, &Answers::new());
        assert!(o.done(), "{:?}", o.refused);
        assert!(
            o.lost.iter().any(|l| l.contains("@disabled")),
            "{:?}",
            o.lost
        );
    }

    /// Converts a 1.2 document to 1.3, answering any question with a
    /// size of 8 bits, and checks that the result is valid 1.3.
    ///
    /// # Arguments
    ///
    /// * `inside` - What the 1.2 SpaceSystem holds.
    ///
    /// # Returns
    ///
    /// The conversion's outcome, its document checked.
    fn up_from_12(inside: &str) -> Outcome {
        let d = doc(Version::V1_2, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let mut answers = Answers::new();
        let mut o = convert(&d, Version::V1_3, &answers);
        for n in &o.needs {
            answers.insert(n.key.clone(), "8".to_string());
        }
        if !o.needs.is_empty() {
            o = convert(&d, Version::V1_3, &answers);
        }
        let out = o.doc.as_ref().expect("converted");
        let r = check(out);
        assert!(!r.has_errors(), "{:?}", r.problems);
        o
    }

    #[test]
    fn refuses_a_command_containers_own_bit_order() {
        // Both kinds of CommandContainer: a MetaCommand's, whose
        // BinaryEncoding needs a SizeInBits in 1.2, and a
        // CommandContainerSet's.  The default order is only dropped;
        // another changes the values decoded, so it is refused.
        let enc = |bit: &str| {
            format!(
                "<BinaryEncoding bitOrder=\"{bit}\" \
                 byteOrder=\"mostSignificantByteFirst\">\
                 <SizeInBits><FixedValue>8</FixedValue></SizeInBits>\
                 </BinaryEncoding>"
            )
        };
        for bit in ["mostSignificantBitFirst", "leastSignificantBitFirst"] {
            let inside = format!(
                "<CommandMetaData><MetaCommandSet>\
                 <MetaCommand name=\"m\"><CommandContainer name=\"c\">\
                 {}<EntryList/></CommandContainer></MetaCommand>\
                 </MetaCommandSet><CommandContainerSet>\
                 <CommandContainer name=\"s\">{}<EntryList/>\
                 </CommandContainer></CommandContainerSet>\
                 </CommandMetaData>",
                enc(bit),
                enc(bit)
            );
            if bit == "mostSignificantBitFirst" {
                let o = up_from_12(&inside);
                let text = o.doc.as_ref().unwrap().write();
                assert!(!text.contains("bitOrder"), "{text}");
                assert!(!text.contains("byteOrder"), "{text}");
                assert!(o.lost.is_empty(), "{:?}", o.lost);
            } else {
                let d = doc(Version::V1_2, &inside);
                let o = convert(&d, Version::V1_3, &Answers::new());
                assert!(!o.done());
                assert!(o.lost.is_empty(), "{:?}", o.lost);
                let refused = o
                    .refused
                    .iter()
                    .filter(|r| r.contains("contradictory 2"))
                    .count();
                assert_eq!(refused, 2, "{:?}", o.refused);
            }
        }
    }

    #[test]
    fn gives_a_12_crc_no_direction() {
        // XTCE 1.3's direction is new, and its default is what 1.2 meant
        // (1213-024), so the conversion writes none.
        let inside = "<TelemetryMetaData><ContainerSet>\
             <SequenceContainer name=\"p\"><BinaryEncoding>\
             <ErrorDetectCorrect><CRC width=\"16\" \
             bitsFromReference=\"0\"><Polynomial>1021</Polynomial>\
             </CRC></ErrorDetectCorrect>\
             <SizeInBits><FixedValue>16</FixedValue></SizeInBits>\
             </BinaryEncoding><EntryList/></SequenceContainer>\
             </ContainerSet></TelemetryMetaData>";
        let o = up_from_12(inside);
        let text = o.doc.as_ref().unwrap().write();
        assert!(text.contains("<CRC"), "{text}");
        assert!(!text.contains("direction"), "{text}");
    }

    /// Applies the 1.2 to 1.3 rules to a ServiceRef alone.
    ///
    /// # Arguments
    ///
    /// * `text`    - Its text.
    /// * `reading` - The reading of v12-service-ref, if one is given.
    ///
    /// # Returns
    ///
    /// The ServiceRef as converted, and what the rules found.
    fn service_ref(
        text: &str,
        reading: Option<&str>,
    ) -> (Element, Vec<Record>) {
        let d = Document::parse(&format!(
            "<ServiceRef serviceRef=\"a\">{text}</ServiceRef>"
        ))
        .unwrap();
        let mut e = match &d.top[0] {
            Node::Element(e) => e.clone(),
            _ => unreachable!("the document is one element"),
        };
        let mut answers = Answers::new();
        if let Some(r) = reading {
            answers.insert(reading_key("v12-service-ref"), r.to_string());
        }
        let cx = Ctx {
            answers: &answers,
            readings: &answers,
        };
        let mut out = Vec::new();
        let path = ["ServiceRef".to_string()];
        rules_up_12_13(&mut e, &path, &cx, &BTreeSet::new(), &mut out);
        (e, out)
    }

    #[test]
    fn reads_a_12_service_ref_whose_text_agrees() {
        for text in ["", " a "] {
            let (e, out) = service_ref(text, Some("reject"));
            assert!(e.text().is_empty());
            assert!(out.is_empty(), "{text:?}");
        }
    }

    #[test]
    fn refuses_a_12_service_ref_whose_text_differs() {
        let (e, out) = service_ref("b", Some("reject"));
        assert_eq!(e.text(), "b");
        assert!(matches!(&out[..], [Record::Refused(_, m)]
                if m.contains("v12-service-ref:reject")
                    && m.contains("attribute-wins")),);
        let (e, out) = service_ref("b", Some("attribute-wins"));
        assert!(e.text().is_empty());
        assert!(matches!(&out[..], [Record::Lost(m)] if m.contains("\"b\"")));
    }

    #[test]
    fn multiplies_decimal_text_exactly() {
        let j = JULIAN_YEAR;
        assert_eq!(times("1", j).as_deref(), Some("31557600"));
        assert_eq!(times("0.1", j).as_deref(), Some("3155760"));
        assert_eq!(times("-1.5", j).as_deref(), Some("-47336400"));
        assert_eq!(times("1e-9", j).as_deref(), Some("0.0315576"));
        assert_eq!(times("2E3", j).as_deref(), Some("63115200000"));
        assert_eq!(times("0.0", j).as_deref(), Some("0"));
        assert_eq!(times("1e-40", j).as_deref(), Some("315576E-38"));
        assert_eq!(times("-INF", j).as_deref(), Some("-INF"));
        assert_eq!(times("1x", j), None);
    }

    #[test]
    fn writes_11_numbers_in_decimal() {
        assert_eq!(to_decimal("0x1F").as_deref(), Some("31"));
        assert_eq!(to_decimal("0b101").as_deref(), Some("5"));
        assert_eq!(to_decimal("12"), None);
    }

    #[test]
    fn writes_only_11_integer_attributes_in_decimal() {
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
            <StringParameterType name=\"s\" initialValue=\"0x41\">\
            <UnitSet/><StringDataEncoding><SizeInBits><Fixed><FixedValue>8\
            </FixedValue></Fixed></SizeInBits></StringDataEncoding>\
            <SizeRangeInCharacters minInclusive=\"0x1\" \
            maxInclusive=\"0x2\"/></StringParameterType>\
            <IntegerParameterType name=\"i\" initialValue=\"0x41\">\
            <UnitSet/><IntegerDataEncoding/><ValidRange minInclusive=\"0x10\" \
            maxInclusive=\"0x20\"/></IntegerParameterType>\
            </ParameterTypeSet></TelemetryMetaData>";
        let d = doc(Version::V1_1, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let o = convert(&d, Version::V1_2, &Answers::new());
        assert!(o.refused.is_empty(), "{:?}", o.refused);
        let text = o.doc.unwrap().write();
        assert!(text.contains("name=\"s\" initialValue=\"0x41\""), "{text}");
        assert!(
            text.contains("minInclusive=\"1\" maxInclusive=\"2\""),
            "{text}"
        );
        assert!(text.contains("name=\"i\" initialValue=\"65\""), "{text}");
        assert!(
            text.contains("minInclusive=\"16\" maxInclusive=\"32\""),
            "{text}"
        );
    }
}

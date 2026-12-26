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

/// A number as written in 1.1, in decimal if it was written with a 0x,
/// 0o or 0b prefix, for comparing or reading it.
///
/// # Arguments
///
/// * `v` - The number as written.
///
/// # Returns
///
/// The number in decimal, or the text without surrounding space if it
/// has no such prefix.
fn decimal_text(v: &str) -> String {
    to_decimal(v).unwrap_or_else(|| v.trim().to_string())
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
        let resolutions = tcsxtce_parse::resolve::ISSUES
            .iter()
            .find(|i| i.tag == tag)
            .map(|i| i.resolutions)
            .unwrap_or_default();
        match self.readings.reading(tag) {
            Reading::Chosen(r) if resolutions.contains(&r) => {
                Some(r.to_string())
            }
            // An answer the editor was given that is none of the
            // point's readings.
            Reading::Chosen(r) => {
                out.push(Record::Refused(
                    id,
                    format!(
                        "{here}: {r:?} isn't a reading of {tag}; give one \
                         of {}",
                        resolutions.join(", ")
                    ),
                ));
                None
            }
            Reading::Refuse => {
                out.push(Record::Refused(
                    id,
                    tcsxtce_parse::resolve::rejection(tag, here, what),
                ));
                None
            }
            Reading::Ask => {
                let others = resolutions;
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
    /// The readings of `name-scope`, `path-scope` and `absolute-path`, by
    /// which a reference is looked up as the reader looks it up; `reject`,
    /// the most restrictive, where one isn't given.
    ///
    /// # Returns
    ///
    /// The three readings.
    fn scopes(&self) -> (&str, &str, &str) {
        let get = |tag: &str| match self.readings.reading(tag) {
            Reading::Chosen(r) => r,
            Reading::Refuse | Reading::Ask => "reject",
        };
        (get("name-scope"), get("path-scope"), get("absolute-path"))
    }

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
        let facts = facts_11(self.doc, cx.scopes());
        let records =
            self.each(|e, path, out| rules_up_11_12(e, path, &cx, &facts, out));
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

/// A document's argument types, each by key with whether it is an array
/// or aggregate type.
///
/// # Arguments
///
/// * `doc` - The document.
///
/// # Returns
///
/// The types.
fn compound_argument_types(doc: &mut Document) -> BTreeMap<Key, bool> {
    let mut types = BTreeMap::new();
    let mut f = |e: &mut Element, path: &[String]| {
        let parent = path.len().checked_sub(2).map(|i| path[i].as_str());
        if parent == Some("ArgumentTypeSet") {
            let compound = matches!(
                e.local(),
                "ArrayArgumentType" | "AggregateArgumentType"
            );
            types.insert(key_of(e, path), compound);
        }
    };
    visit(root_mut(doc), &mut Vec::new(), &mut f);
    types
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
/// * `compound` - The document's argument types, by key, each with
///                whether it is an array or aggregate type.
/// * `out`      - What the rules find, added to.
fn rules_up_12_13(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    compound: &BTreeMap<Key, bool>,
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
            // Another order would change the values decoded if it
            // applied, which XTCE's documents disagree on (contradictory
            // 2): refused, or, under container-order:ignore, of no effect
            // and so dropped as descriptive, as the Green Book has it.
            if let Some(v) = take_attr(e, a) {
                if v.trim() != default {
                    let what = format!(
                        "its {a} is {v}, and XTCE 1.1 and 1.2 give a \
                         container's BinaryEncoding an order that the \
                         Green Book says has no effect, each entry using \
                         its own, where XTCE 1.3 has no place for one \
                         (contradictory 2)"
                    );
                    if cx
                        .point("container-order", e.id, &here, &what, out)
                        .is_some()
                    {
                        out.push(Record::Lost(format!(
                            "{here}: @{a}=\"{v}\", of no effect under \
                             container-order:ignore"
                        )));
                    }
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
    // empty text, which only 1.1 allows, or one naming the attribute's
    // service, says nothing more; one naming another leaves open which
    // service is meant.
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
        let has = |k: &Key| compound.contains_key(k);
        let space = space_of(path);
        match find_key(&t, &space, cx.scopes(), &has, "argument type") {
            Ok(Some(k)) if compound[&k] => {
                let what = format!(
                    "the argument has an initialValue and its type, {t:?}, \
                     is an array or aggregate type, and XTCE 1.2 lists no \
                     form for such a value"
                );
                cx.point("v12-argument-initial-value", e.id, &here, &what, out);
            }
            Err(why) => {
                out.push(Record::Refused(e.id, format!("{here}: {why}")));
            }
            Ok(_) => {}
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

/// The consequence levels XTCE 1.1 and 1.2 share in meaning, each as 1.1
/// names it and then as 1.2 does: the one table both directions map by.
const CONSEQUENCE_LEVELS: [(&str, &str); 2] =
    [("none", "normal"), ("critical", "critical")];

/// The key of a definition: the names of the SpaceSystems it is in,
/// outermost first, then its own name, as the reader keys it.
type Key = Vec<String>;

/// What the rules of the step from XTCE 1.1 to 1.2 need to know of the
/// whole document, found before they are applied, as the rule applied to
/// one element sees only it and what it holds.  Definitions are keyed by
/// their SpaceSystems' paths, and references are looked up as the reader
/// looks them up.
#[derive(Debug, Default)]
struct Facts11 {
    /// For each parameter type, by key, its element's name, such as
    /// StringParameterType.
    param_types: BTreeMap<Key, String>,
    /// For each parameter, by key, its type's key: `None` where its
    /// reference names nothing (which the reader refuses), and an error
    /// where the readings of name-scope or path-scope refuse it.
    param_type_of: BTreeMap<Key, Result<Option<Key>, String>>,
    /// For each argument type, by key, its element's name.
    arg_types: BTreeMap<Key, String>,
    /// For each string parameter or argument type, by key, the encoding
    /// its StringDataEncoding gives, or `None` where it has none.
    string_charsets: BTreeMap<Key, Option<String>>,
    /// For each ArrayParameterType, by key, the sizes of its dimensions
    /// that the entries of its parameters agree on, or why there are none.
    array_sizes: BTreeMap<Key, Result<Vec<i64>, String>>,
    /// Whether the document has more than one CustomAlgorithm in an
    /// AlgorithmSet and they don't all give the same priority.
    priorities_differ: bool,
    /// For each MetaCommand, by key, what its verifiers combine with.
    commands: BTreeMap<Key, Verifiers11>,
}

/// What a 1.1 MetaCommand says of its verifiers, for v11-verifier-
/// inheritance.
#[derive(Debug, Clone)]
struct Verifiers11 {
    /// The key of its base MetaCommand: `None` where it has none or its
    /// reference names nothing (which the reader refuses), and an error
    /// where the readings of name-scope or path-scope refuse it.
    base: Result<Option<Key>, String>,
    /// Whether it gives an ExecutionVerifier.
    execution: bool,
    /// Whether it gives a CompleteVerifier.
    complete: bool,
}

/// The key of the SpaceSystem an element is in.
///
/// # Arguments
///
/// * `path` - The places of the element and its ancestors, outermost
///            first, the element's last.
///
/// # Returns
///
/// The names of the SpaceSystems above the element, outermost first.
fn space_of(path: &[String]) -> Key {
    path[..path.len().saturating_sub(1)]
        .iter()
        .filter_map(|p| p.strip_prefix("SpaceSystem[")?.strip_suffix(']'))
        .map(str::to_string)
        .collect()
}

/// The key of a definition.
///
/// # Arguments
///
/// * `e`    - The definition's element.
/// * `path` - The places of it and its ancestors, outermost first.
///
/// # Returns
///
/// The key: its SpaceSystem's, then its name.
fn key_of(e: &Element, path: &[String]) -> Key {
    let mut k = space_of(path);
    k.push(e.get("name").unwrap_or_default());
    k
}

/// Looks a reference up as the reader looks it up, under the readings of
/// name-scope and path-scope (contradictory 29, undefined 91), so that a
/// name defined in several SpaceSystems is never taken for the wrong one.
///
/// # Arguments
///
/// * `r`      - The reference.
/// * `space`  - The key of the SpaceSystem it is written in.
/// * `scopes` - The readings of name-scope, path-scope and absolute-path.
/// * `has`    - Says whether a key names a definition of the kind it
///              names.
/// * `what`   - What it names, such as `parameter`, for the message.
///
/// # Returns
///
/// The key of what it names, or `None` if it names nothing.
///
/// # Errors
///
/// The refusal, naming the flag that relaxes it, where what it names is
/// found only in a way the readings refuse.
fn find_key(
    r: &str,
    space: &[String],
    scopes: (&str, &str, &str),
    has: &dyn Fn(&Key) -> bool,
    what: &str,
) -> Result<Option<Key>, String> {
    use tcsxtce_parse::compile::{scope_refusal, scoped, Scoped};
    let r = r.trim();
    let found = |k: &Key| has(k).then(|| k.clone());
    match scoped(r, space, scopes.0, scopes.1, scopes.2, found) {
        Scoped::Found(k) => Ok(Some(k)),
        Scoped::Refused { tag, tried, value } => {
            Err(scope_refusal(tag, what, r, space, &tried, &value))
        }
        Scoped::Missing(_) => Ok(None),
    }
}

/// The text of the FixedValue an IntegerValueType holds, as a number.
///
/// # Arguments
///
/// * `e` - The element of IntegerValueType, such as a StartingIndex.
///
/// # Returns
///
/// The number, or `None` if it holds no FixedValue or one that isn't a
/// whole number in a form 1.1 allows.
fn fixed_value(e: &Element) -> Option<i64> {
    let t = e.elements().find(|c| c.local() == "FixedValue")?.text();
    decimal_text(&t).parse().ok()
}

/// The sizes of the dimensions an XTCE 1.1 ArrayParameterRefEntry gives.
///
/// # Arguments
///
/// * `entry` - The entry.
///
/// # Returns
///
/// The sizes, or `None` unless every dimension starts at a fixed 0 and
/// ends at a fixed index.
fn entry_sizes(entry: &Element) -> Option<Vec<i64>> {
    let list = entry.elements().find(|c| c.local() == "DimensionList")?;
    list.elements()
        .filter(|d| d.local() == "Dimension")
        .map(|d| {
            let start = d.elements().find(|c| c.local() == "StartingIndex")?;
            let end = d.elements().find(|c| c.local() == "EndingIndex")?;
            match (fixed_value(start), fixed_value(end)) {
                (Some(0), Some(n)) if n >= 0 => Some(n + 1),
                _ => None,
            }
        })
        .collect()
}

/// Finds what the 1.1 to 1.2 rules need to know of the whole document.
///
/// # Arguments
///
/// * `doc`    - The document, in XTCE 1.1 but for the step's renames.
/// * `scopes` - The readings of name-scope and path-scope, by which
///              references are looked up.
///
/// # Returns
///
/// What they need.
fn facts_11(doc: &mut Document, scopes: (&str, &str, &str)) -> Facts11 {
    let mut facts = Facts11::default();
    // Each parameter, by key, with its type's reference and the key of
    // the SpaceSystem it is written in.
    let mut params: BTreeMap<Key, (String, Key)> = BTreeMap::new();
    // Each array entry's parameter reference, where it is written, and
    // the sizes it gives.
    let mut entries: Vec<(String, Key, Option<Vec<i64>>)> = Vec::new();
    let mut priorities: Vec<Option<String>> = Vec::new();
    // Each MetaCommand, by key, with its base's reference and where it is.
    let mut bases: BTreeMap<Key, (Option<String>, Key)> = BTreeMap::new();
    let mut f = |e: &mut Element, path: &[String]| {
        let parent = path.len().checked_sub(2).map(|i| path[i].as_str());
        match e.local() {
            t if parent == Some("ParameterTypeSet")
                || parent == Some("ArgumentTypeSet") =>
            {
                let key = key_of(e, path);
                if t.starts_with("String") {
                    // 1.1's encodings are UTF-8, the default, and UTF-16.
                    let charset = e
                        .elements()
                        .find(|c| c.local() == "StringDataEncoding")
                        .map(|c| {
                            c.get("encoding")
                                .unwrap_or_else(|| "UTF-8".to_string())
                        });
                    facts.string_charsets.insert(key.clone(), charset);
                }
                if parent == Some("ParameterTypeSet") {
                    facts.param_types.insert(key, t.to_string());
                } else {
                    facts.arg_types.insert(key, t.to_string());
                }
            }
            "Parameter" if parent == Some("ParameterSet") => {
                let t = e.get("parameterTypeRef").unwrap_or_default();
                params.insert(key_of(e, path), (t, space_of(path)));
            }
            "ArrayParameterRefEntry" => {
                let p = e.get("parameterRef").unwrap_or_default();
                entries.push((p, space_of(path), entry_sizes(e)));
            }
            "CustomAlgorithm" if parent == Some("AlgorithmSet") => {
                priorities
                    .push(e.get("priority").map(|p| p.trim().to_string()));
            }
            "MetaCommand" => {
                let base = e
                    .elements()
                    .find(|c| c.local() == "BaseMetaCommand")
                    .and_then(|b| b.get("metaCommandRef"));
                let set = e.elements().find(|c| c.local() == "VerifierSet");
                let has = |n: &str| {
                    set.is_some_and(|s| s.elements().any(|v| v.local() == n))
                };
                let key = key_of(e, path);
                bases.insert(key.clone(), (base, space_of(path)));
                facts.commands.insert(
                    key,
                    Verifiers11 {
                        base: Ok(None),
                        execution: has("ExecutionVerifier"),
                        complete: has("CompleteVerifier"),
                    },
                );
            }
            _ => {}
        }
    };
    visit(root_mut(doc), &mut Vec::new(), &mut f);
    facts.priorities_differ =
        priorities.len() > 1 && priorities.iter().any(|p| *p != priorities[0]);
    let is_command = |k: &Key| bases.contains_key(k);
    for (key, (base, space)) in &bases {
        let found = base.as_deref().map_or(Ok(None), |b| {
            find_key(b, space, scopes, &is_command, "meta-command")
        });
        if let Some(v) = facts.commands.get_mut(key) {
            v.base = found;
        }
    }
    let is_type = |k: &Key| facts.param_types.contains_key(k);
    let type_of: BTreeMap<Key, Result<Option<Key>, String>> = params
        .iter()
        .map(|(k, (t, at))| {
            (
                k.clone(),
                find_key(t, at, scopes, &is_type, "parameter type"),
            )
        })
        .collect();
    // The type each entry's parameter has, or why it can't be known.
    let is_param = |k: &Key| params.contains_key(k);
    let typed: Vec<Entry11> = entries
        .into_iter()
        .map(|(p, space, sizes)| {
            let t = find_key(&p, &space, scopes, &is_param, "parameter")
                .and_then(|k| match k.and_then(|k| type_of.get(&k)) {
                    Some(t) => t.clone(),
                    None => Ok(None),
                });
            (t, sizes)
        })
        .collect();
    let arrays: Vec<Key> = facts
        .param_types
        .iter()
        .filter(|(_, t)| *t == "ArrayParameterType")
        .map(|(k, _)| k.clone())
        .collect();
    for t in arrays {
        let sizes = array_sizes_of(&t, &typed);
        facts.array_sizes.insert(t, sizes);
    }
    facts.param_type_of = type_of;
    facts
}

/// An array entry, as the 1.1 array sizes are found from: its
/// parameter's type, or why it can't be looked up, and the sizes it
/// gives, if fixed from index 0.
type Entry11 = (Result<Option<Key>, String>, Option<Vec<i64>>);

/// The sizes the container entries of an array type's parameters agree
/// on.
///
/// # Arguments
///
/// * `t`     - The array type's key.
/// * `typed` - Each entry's parameter's type, or why it can't be known,
///             and the sizes the entry gives.
///
/// # Returns
///
/// The sizes.
///
/// # Errors
///
/// Why there are none: no entry gives them, they aren't fixed from 0,
/// entries differ, or an entry's parameter can't be looked up.
fn array_sizes_of(t: &Key, typed: &[Entry11]) -> Result<Vec<i64>, String> {
    // An entry whose parameter can't be looked up might be this type's.
    if let Some((Err(why), _)) = typed.iter().find(|(k, _)| k.is_err()) {
        return Err(format!("an entry's parameter can't be looked up: {why}"));
    }
    let all: Vec<&Option<Vec<i64>>> = typed
        .iter()
        .filter(|(k, _)| matches!(k, Ok(Some(k)) if k == t))
        .map(|(_, s)| s)
        .collect();
    match all.first() {
        None => {
            Err("no container entry of its parameters gives its sizes"
                .to_string())
        }
        Some(_) if all.iter().any(|s| s.is_none()) => {
            Err("an entry of its parameters gives sizes that aren't fixed, \
                 from index 0"
                .to_string())
        }
        Some(first) if all.iter().any(|s| s != first) => {
            Err("the entries of its parameters give different sizes"
                .to_string())
        }
        Some(first) => Ok((*first).clone().unwrap_or_default()),
    }
}

/// Whether a 1.1 MetaCommand's base, or a base of that, gives verifiers.
///
/// # Arguments
///
/// * `facts` - What is known of the document.
/// * `base`  - The base's key.
///
/// # Returns
///
/// Whether some base gives an ExecutionVerifier, and whether one gives a
/// CompleteVerifier.
///
/// # Errors
///
/// Why a base's own base can't be looked up, where the readings of
/// name-scope or path-scope refuse it.
fn base_verifiers(facts: &Facts11, base: &Key) -> Result<(bool, bool), String> {
    let (mut execution, mut complete) = (false, false);
    let mut seen = BTreeSet::new();
    let mut at = Some(base.clone());
    // A loop of bases is refused when the result is read; here it only
    // ends the walk.
    while let Some(key) = at.filter(|k| seen.insert(k.clone())) {
        let Some(v) = facts.commands.get(&key) else {
            break;
        };
        execution |= v.execution;
        complete |= v.complete;
        at = v.base.clone()?;
    }
    Ok((execution, complete))
}

/// Makes an element holding only text, in the same namespace as another.
///
/// # Arguments
///
/// * `like` - The element whose prefix it takes.
/// * `name` - Its name, without prefix.
/// * `text` - What it holds.
///
/// # Returns
///
/// The element, with id 0 for the step to number.
fn leaf(like: &Element, name: &str, text: &str) -> Element {
    let mut l = sibling(like, name, 0);
    l.empty = false;
    l.children.push(Node::Text(text.to_string()));
    l
}

/// Makes a 1.2 DimensionList of dimensions of given sizes, each indexed
/// from 0.
///
/// # Arguments
///
/// * `like`  - The element whose prefix it takes.
/// * `sizes` - The number of elements in each dimension.
///
/// # Returns
///
/// The DimensionList.
fn dimension_list(like: &Element, sizes: &[i64]) -> Element {
    let mut list = sibling(like, "DimensionList", 0);
    for size in sizes {
        let mut dim = sibling(like, "Dimension", 0);
        for (name, at) in [("StartingIndex", 0), ("EndingIndex", size - 1)] {
            let mut index = sibling(like, name, 0);
            index.empty = false;
            let fv = leaf(like, "FixedValue", &at.to_string());
            index.children.push(Node::Element(fv));
            dim.children.push(Node::Element(index));
        }
        dim.empty = false;
        list.empty = false;
        list.children.push(Node::Element(dim));
    }
    list
}

/// One bound of a range, for intersecting 1.1 valid ranges.
#[derive(Debug, Clone)]
struct Bound {
    /// The bound's value, for comparing.
    value: f64,
    /// The bound as written, to write it again.
    text: String,
    /// Whether the bound itself is outside the range.
    exclusive: bool,
}

/// The bounds of a 1.1 ValidRange.
///
/// # Arguments
///
/// * `r` - The ValidRange, of FloatRangeType or IntegerRangeType.
///
/// # Returns
///
/// Its lower and upper bounds, each `None` where it has none, or `None`
/// if a bound isn't a number.
fn bounds(r: &Element) -> Option<(Option<Bound>, Option<Bound>)> {
    let bound = |inc: &str, exc: &str| -> Option<Option<Bound>> {
        let (text, exclusive) = match (r.get(inc), r.get(exc)) {
            (Some(t), _) => (t, false),
            (None, Some(t)) => (t, true),
            (None, None) => return Some(None),
        };
        let plain = decimal_text(&text);
        let value = plain.parse::<f64>().ok()?;
        Some(Some(Bound {
            value,
            text: plain,
            exclusive,
        }))
    };
    Some((
        bound("minInclusive", "minExclusive")?,
        bound("maxInclusive", "maxExclusive")?,
    ))
}

/// The tighter of two bounds on one side of a range.
///
/// # Arguments
///
/// * `a`     - One bound, or `None` for none.
/// * `b`     - The other.
/// * `lower` - Whether they are lower bounds, so that the larger is the
///             tighter; upper bounds otherwise.
///
/// # Returns
///
/// The tighter bound; of two equal ones, an exclusive one.
fn tighter(a: Option<Bound>, b: Option<Bound>, lower: bool) -> Option<Bound> {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(a), Some(b)) => {
            let a_first = if lower {
                a.value > b.value
            } else {
                a.value < b.value
            };
            if a.value == b.value {
                Some(if a.exclusive { a } else { b })
            } else if a_first {
                Some(a)
            } else {
                Some(b)
            }
        }
    }
}

/// Intersects a 1.1 argument type's own ValidRange with one range of its
/// ValidRangeSet, as 1.1 says a value must lie in both.
///
/// # Arguments
///
/// * `own`   - The type's own ValidRange.
/// * `other` - The range of the ValidRangeSet.
///
/// # Returns
///
/// The range of values in both, or `None` if there are none.
///
/// # Errors
///
/// If a bound of either isn't a number.
fn intersect(own: &Element, other: &Element) -> Result<Option<Element>, ()> {
    let (a_lo, a_hi) = bounds(own).ok_or(())?;
    let (b_lo, b_hi) = bounds(other).ok_or(())?;
    let lo = tighter(a_lo, b_lo, true);
    let hi = tighter(a_hi, b_hi, false);
    if let (Some(l), Some(h)) = (&lo, &hi) {
        if l.value > h.value
            || (l.value == h.value && (l.exclusive || h.exclusive))
        {
            return Ok(None);
        }
    }
    let mut r = fresh_copy(other);
    for a in [
        "minInclusive",
        "minExclusive",
        "maxInclusive",
        "maxExclusive",
    ] {
        take_attr(&mut r, a);
    }
    if let Some(l) = lo {
        let a = if l.exclusive {
            "minExclusive"
        } else {
            "minInclusive"
        };
        put_attr(&mut r, a, &l.text);
    }
    if let Some(h) = hi {
        let a = if h.exclusive {
            "maxExclusive"
        } else {
            "maxInclusive"
        };
        put_attr(&mut r, a, &h.text);
    }
    Ok(Some(r))
}

/// The angle operators of a MathOperation that 1.1 gives in degrees and
/// 1.2 in radians: those that take an angle, then those that give one.
const TRIG_IN: [&str; 3] = ["sin", "cos", "tan"];

/// The operators that give an angle, as [`TRIG_IN`] says.
const TRIG_OUT: [&str; 3] = ["asin", "acos", "atan"];

/// Makes a 1.1 MathOperation's trigonometric operators work in degrees in
/// 1.2, which gives them in radians (1112-068): an angle taken is first
/// multiplied by pi/180, and an angle given then by 180/pi.
///
/// # Arguments
///
/// * `e` - The element holding the operation's operands and operators.
///
/// # Returns
///
/// The operators changed, in order.
fn degrees_to_radians(e: &mut Element) -> Vec<String> {
    let ops: Vec<(usize, String)> = e
        .elements()
        .enumerate()
        .filter(|(_, c)| c.local() == "Operator")
        .map(|(i, c)| (i, c.text().trim().to_string()))
        .filter(|(_, t)| {
            TRIG_IN.contains(&t.as_str()) || TRIG_OUT.contains(&t.as_str())
        })
        .collect();
    let to_rad = (std::f64::consts::PI / 180.0).to_string();
    let to_deg = (180.0 / std::f64::consts::PI).to_string();
    // From the last, so that each index still names its operator.
    for (i, op) in ops.iter().rev() {
        let (at, by) = if TRIG_IN.contains(&op.as_str()) {
            (*i, &to_rad)
        } else {
            (i + 1, &to_deg)
        };
        let times = leaf(e, "Operator", "*");
        let value = leaf(e, "ValueOperand", by);
        put_child(e, at, Node::Element(times));
        put_child(e, at, Node::Element(value));
    }
    ops.into_iter().map(|(_, op)| op).collect()
}

/// Finds the first escape in a 1.1 string's initialValue that isn't one
/// of C's, which XTCE 1.1 says its strings use: the simple escapes,
/// octal, hexadecimal, `\u` and `\U`.
///
/// # Arguments
///
/// * `v` - The value as written.
///
/// # Returns
///
/// The escape, if there is one.
fn not_c_escape(v: &str) -> Option<String> {
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            continue;
        }
        match chars.next() {
            Some(
                '\''
                | '"'
                | '?'
                | '\\'
                | 'a'
                | 'b'
                | 'f'
                | 'n'
                | 'r'
                | 't'
                | 'v'
                | 'u'
                | 'U'
                | '0'..='7',
            ) => {}
            // C's hexadecimal escape needs at least one digit.
            Some('x')
                if chars
                    .clone()
                    .next()
                    .is_some_and(|d| d.is_ascii_hexdigit()) => {}
            Some(x) => return Some(format!("\\{x}")),
            None => return Some("\\".to_string()),
        }
    }
    None
}

/// Finds the first octal or hexadecimal escape in a 1.1 string's
/// initialValue whose code unit is above 0x7F, which means nothing
/// without the string's encoding.
///
/// # Arguments
///
/// * `v` - The value as written, its escapes all C's.
///
/// # Returns
///
/// The escape, if there is one.
fn high_unit_escape(v: &str) -> Option<String> {
    let mut it = v.chars().peekable();
    while let Some(c) = it.next() {
        if c != '\\' {
            continue;
        }
        let (radix, most, lead) = match it.peek() {
            Some('x') => {
                it.next();
                (16, usize::MAX, "x")
            }
            Some(d) if d.is_digit(8) => (8, 3, ""),
            _ => {
                it.next();
                continue;
            }
        };
        let mut digits = String::new();
        while digits.len() < most
            && it.peek().is_some_and(|d| d.is_digit(radix))
        {
            digits.push(it.next().expect("a digit"));
        }
        // Too many digits for a u64 is above 0x7F too.
        if u64::from_str_radix(&digits, radix).map_or(true, |u| u > 0x7f) {
            return Some(format!("\\{lead}{digits}"));
        }
    }
    None
}

/// Writes a string for an XTCE 1.3 initialValue, which tcs-xtce reads
/// with C's simple escapes: a backslash and the control characters that
/// have one are escaped, any other control character as a three-digit
/// octal escape, which tcs-xtce reads under `--resolve-open
/// string-escapes:full-escapes`, the same character in every encoding.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The text.
fn escape_13(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\u{7}' => out.push_str("\\a"),
            '\u{8}' => out.push_str("\\b"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{b}' => out.push_str("\\v"),
            '\u{c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            '\0' if !it.peek().is_some_and(char::is_ascii_digit) => {
                out.push_str("\\0");
            }
            c if c.is_control() && (c as u32) < 0x80 => {
                out.push_str(&format!("\\{:03o}", c as u32));
            }
            c => out.push(c),
        }
    }
    out
}

/// Reads C's escapes in a 1.1 string initialValue, as XTCE 1.1 says its
/// strings have them (decision 28, the user, 2026-12-17), and writes the
/// string as XTCE 1.3 reads it.  An octal or hexadecimal escape gives a
/// code unit of the string's encoding, as in C; `\u` and `\U` give
/// characters.
///
/// # Arguments
///
/// * `e`       - The element with the initialValue.
/// * `here`    - Where it is.
/// * `charset` - The string's encoding, or `None` where its type gives
///               none.
/// * `out`     - What the rules find, added to.
fn escapes_11(
    e: &mut Element,
    here: &str,
    charset: Option<&str>,
    out: &mut Vec<Record>,
) {
    let Some(v) = e.get("initialValue").filter(|v| v.contains('\\')) else {
        return;
    };
    if let Some(x) = not_c_escape(&v) {
        out.push(Record::Refused(
            e.id,
            format!(
                "{here}: its initialValue has {x}, which isn't one of C's \
                 escapes, the escapes XTCE 1.1 says a string has; write \
                 the character itself, or one of C's escapes for it"
            ),
        ));
        return;
    }
    if charset.is_none() {
        if let Some(x) = high_unit_escape(&v) {
            out.push(Record::Refused(
                e.id,
                format!(
                    "{here}: its initialValue has {x}, a code unit above \
                     0x7F, which means a character only in an encoding, \
                     and its string type gives none; give the type a \
                     StringDataEncoding, or write the character itself or \
                     as a \\u escape"
                ),
            ));
            return;
        }
    }
    let read = tcsxtce_parse::compile::criteria::c_unescape(
        &v,
        here,
        charset.unwrap_or("US-ASCII"),
        true,
    );
    match read {
        Ok(s) => {
            let text = escape_13(&s);
            if text != v {
                put_attr(e, "initialValue", &text);
                out.push(Record::Changed(format!(
                    "{here}: initialValue {v:?} -> {text:?}, C's escapes \
                     read"
                )));
            }
        }
        Err(why) => out.push(Record::Refused(e.id, why.to_string())),
    }
}

/// The rules of the step from XTCE 1.1 to 1.2, applied to one element.
///
/// # Arguments
///
/// * `e`     - The element.
/// * `path`  - The places of it and its ancestors, outermost first.
/// * `cx`    - The answers to needs and the readings of open points.
/// * `facts` - What is known of the whole document.
/// * `out`   - What the rules find, added to.
fn rules_up_11_12(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    facts: &Facts11,
    out: &mut Vec<Record>,
) {
    let here = place(path);
    // v11-empty-name: 1.1's NameType allows an empty name, which nothing
    // can refer to.
    for a in ["name", "triggerContainer"] {
        if e.get(a).is_some_and(|v| v.is_empty()) {
            cx.refuse_only(
                "v11-empty-name",
                e.id,
                &here,
                &format!(
                    "its {a} is empty, which XTCE 1.1 allows without \
                     saying what it means, and which nothing can refer \
                     to; give it a name"
                ),
                out,
            );
        }
    }
    // v11-enum-alarm: an EnumerationAlarm's enumerationValue, a label
    // or a raw value of the type's EnumerationList, which is consulted
    // here, where the alarms below the type can be seen with it.
    if e.local() == "EnumeratedParameterType" {
        enum_alarms(e, path, cx, out);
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
    // v11-percent-complete: 1.1 puts no range on a fixed percentage.
    if e.local() == "FixedValue"
        && ends_with(path, &["PercentComplete", "FixedValue"])
    {
        let t = e.text();
        if t.trim()
            .parse::<f64>()
            .is_ok_and(|p| !(0.0..=100.0).contains(&p))
        {
            cx.refuse_only(
                "v11-percent-complete",
                e.id,
                &here,
                &format!(
                    "the percent complete {} is outside 0 to 100, which \
                     XTCE 1.1 allows without saying what it means; give \
                     a percentage from 0 to 100",
                    t.trim()
                ),
                out,
            );
        }
    }
    // v11-this-operand: any content in 1.1, empty in 1.2, and 1.1
    // gives content no meaning.  Layout alone says nothing.
    if e.local() == "ThisParameterOperand" && !e.children.is_empty() {
        let held = e.text();
        if !held.trim().is_empty() || e.elements().next().is_some() {
            cx.refuse_only(
                "v11-this-operand",
                e.id,
                &here,
                &format!(
                    "the ThisParameterOperand holds {:?}, which XTCE 1.1 \
                     gives no meaning and XTCE 1.2 requires to be empty; \
                     take it out",
                    held.trim()
                ),
                out,
            );
        } else {
            e.children.clear();
            e.empty = true;
        }
    }
    // v11-math-operator: 1.1 doesn't give the operand order of ^ and
    // y^x, or say what % does.
    if e.local() == "Operator" && matches!(e.text().trim(), "^" | "y^x" | "%") {
        let what = format!(
            "XTCE 1.1 doesn't say {}",
            if e.text().trim() == "%" {
                "whether % is a modulo or a remainder"
            } else {
                "which operand of this operator is the base"
            }
        );
        cx.point("v11-math-operator", e.id, &here, &what, out);
    }
    // 11-trig-degrees (1112-068): 1.1's trigonometric operators work in
    // degrees, 1.2's in radians.
    if e.elements().any(|c| c.local() == "Operator") {
        for op in degrees_to_radians(e) {
            out.push(Record::Changed(format!(
                "{here}: {op} given its angle in degrees, as XTCE 1.1 \
                 does, by a multiplication"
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
    // v11-linear-slope: 1.1 says an absent slope is 0, which makes the
    // value the intercept alone, and likely wasn't meant.
    if e.local() == "LinearAdjustment" && e.get("slope").is_none() {
        let what = "it has no slope, which XTCE 1.1 says is 0, making the \
                    value the intercept alone";
        let slope = match cx.point("v11-linear-slope", e.id, &here, what, out) {
            Some(r) if r == "literal-zero" => Some("0"),
            Some(_) => Some("1"),
            None => None,
        };
        if let Some(s) = slope {
            put_attr(e, "slope", s);
            out.push(Record::Changed(format!(
                "{here}: slope {s}, by v11-linear-slope"
            )));
        }
    }
    // FixedValueEntry's sizeInBits became required (v11-fixed-size),
    // and at least 1 (v11-fixed-size-range).
    if e.local() == "FixedValueEntry" {
        match e.get("sizeInBits") {
            Some(s) => {
                let v = decimal_text(&s);
                if v.parse::<i128>().is_ok_and(|n| n <= 0) {
                    cx.refuse_only(
                        "v11-fixed-size-range",
                        e.id,
                        &here,
                        &format!(
                            "its sizeInBits is {s}, a size XTCE 1.1 gives \
                             no meaning; give a size of 1 or more"
                        ),
                        out,
                    );
                }
            }
            None => {
                let what = "it has no sizeInBits, and XTCE 1.1 gives it no \
                            size";
                let n = e.get("binaryValue").map_or(0, |b| b.trim().len()) * 4;
                if cx.point("v11-fixed-size", e.id, &here, what, out).is_some()
                {
                    if n == 0 {
                        out.push(Record::Refused(
                            e.id,
                            format!(
                                "{here}: v11-fixed-size:hex-digits can't \
                                 size it, as its binaryValue has no \
                                 hexadecimal digits; give its sizeInBits"
                            ),
                        ));
                    } else {
                        put_attr(e, "sizeInBits", &n.to_string());
                        out.push(Record::Changed(format!(
                            "{here}: sizeInBits {n}, from binaryValue's \
                             digits, by v11-fixed-size:hex-digits"
                        )));
                    }
                }
            }
        }
    }
    // last-array-entry (undefined 68): lastEntryForThisArrayInstance,
    // which no XTCE version gives a meaning, on a 1.1 telemetry entry,
    // where 1.2 has no place for it; false, its default, says nothing.
    if let Some(v) = take_attr(e, "lastEntryForThisArrayInstance") {
        if v.trim() == "true" || v.trim() == "1" {
            use tcsxtce_parse::compile::commands::{
                last_entry_why, LAST_ISSUE,
            };
            let why = last_entry_why("the entry");
            cx.point(LAST_ISSUE, e.id, &here, &why, out);
        }
    }
    // v11-offset-size: a RepeatEntry Offset's offsetSizeInBits, which
    // 1.1 never explains; 1, its default, is 1.2's bits.
    if e.local() == "Offset" {
        if let Some(v) = take_attr(e, "offsetSizeInBits") {
            if v.trim().parse::<u64>() != Ok(1) {
                cx.refuse_only(
                    "v11-offset-size",
                    e.id,
                    &here,
                    &format!(
                        "its offsetSizeInBits is {v}, which XTCE 1.1 never \
                         explains and XTCE 1.2 has no place for; give the \
                         offset in bits and take offsetSizeInBits out"
                    ),
                    out,
                );
            }
        }
    }
    // A calibrator's LongDescription and AliasSet, purely descriptive.
    if matches!(e.local(), "DefaultCalibrator" | "Calibrator") {
        for n in ["LongDescription", "AliasSet"] {
            if !take_children(e, n).is_empty() {
                out.push(Record::Lost(format!("{here}: {n}")));
            }
        }
    }
    // v11-consequence-level: the levels were replaced.  An answer the
    // editor was given is the document's own value, not a reading.
    if let Some(c) = e.get("consequenceLevel") {
        let key = format!("{here}@consequenceLevel");
        let mapped = CONSEQUENCE_LEVELS
            .iter()
            .find(|(old, _)| *old == c.trim())
            .map(|(_, new)| *new);
        let reading = cx.readings.reading("v11-consequence-level");
        let new = if let Some(a) = cx.answers.get(&key) {
            Some(a.clone())
        } else if let (Reading::Ask, None) = (reading, mapped) {
            out.push(Record::Need(
                key,
                format!(
                    "{here}: consequenceLevel {c} has no XTCE 1.2 \
                     equivalent.  Give one of normal, vital, critical, \
                     forbidden, user1, user2."
                ),
                Some("normal".to_string()),
            ));
            None
        } else {
            let what = format!(
                "its consequenceLevel is {c}, and XTCE 1.2 replaced XTCE \
                 1.1's levels, which 1.1 gives no meaning; keeping 1.1's \
                 levels isn't available yet"
            );
            match cx.point("v11-consequence-level", e.id, &here, &what, out) {
                Some(_) if mapped.is_none() => {
                    out.push(Record::Refused(
                        e.id,
                        format!(
                            "{here}: v11-consequence-level:map-names reads \
                             only none and critical, and this \
                             consequenceLevel is {c}; give one of XTCE \
                             1.2's levels with tcs-xtcee convert"
                        ),
                    ));
                    None
                }
                Some(_) => mapped.map(str::to_string),
                None => None,
            }
        };
        if let Some(n) = new {
            if n != c {
                put_attr(e, "consequenceLevel", &n);
                out.push(Record::Changed(format!(
                    "{here}: consequenceLevel {c} -> {n}"
                )));
            }
        }
    }
    // v11-time-offset: a date, which cannot be a number of seconds.
    if e.local() == "TimeAssociation" && e.get("offset").is_some() {
        cx.refuse_only(
            "v11-time-offset",
            e.id,
            &here,
            "its offset is a date in XTCE 1.1 and a number of seconds in \
             XTCE 1.2, and a date can't be a relative offset; take it out, \
             then give it again after converting",
            out,
        );
    }
    // 11-validrange-applies: onto the ValidRange.
    if matches!(e.local(), "FloatParameterType" | "IntegerParameterType") {
        if let Some(v) = take_attr(e, "validRangeAppliesToCalibrated") {
            if let Some(r) = child_mut(e, "ValidRange") {
                put_attr(r, "validRangeAppliesToCalibrated", &v);
            }
        }
    }
    // 11-argtype-validrange: into a ValidRangeSet, the one the type has
    // or a new one.  A value must lie in both the type's ValidRange and
    // a range of its ValidRangeSet, as 1.1 says (decision 25), so with
    // both each range of the set is narrowed to the ValidRange.
    if matches!(e.local(), "FloatArgumentType" | "IntegerArgumentType") {
        argument_valid_range(e, &here, out);
    }
    // 11-byteorder: the list becomes one attribute.
    if child_index(e, "ByteOrderList").is_some() {
        let list = take_children(e, "ByteOrderList");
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
    // v11-float-size: a MILSTD_1750A float of 64 or 128 bits has no
    // layout.
    if e.local() == "FloatDataEncoding"
        && e.get("encoding")
            .is_some_and(|v| v.trim() == "MILSTD_1750A")
    {
        if let Some(s) = e
            .get("sizeInBits")
            .filter(|s| matches!(s.trim(), "64" | "128"))
        {
            cx.refuse_only(
                "v11-float-size",
                e.id,
                &here,
                &format!(
                    "a MILSTD_1750A float of {s} bits has no layout, which \
                     XTCE 1.1 allows and XTCE 1.2 doesn't; give 32 or 48 \
                     bits"
                ),
                out,
            );
        }
    }
    // v11-utf16: 1.1 doesn't say whether UTF-16 data starts with a byte
    // order mark.
    if e.local() == "StringDataEncoding"
        && e.get("encoding").is_some_and(|v| v.trim() == "UTF-16")
    {
        cx.point(
            "v11-utf16",
            e.id,
            &here,
            "it is UTF-16, and XTCE 1.1 doesn't say whether the data \
             starts with a byte order mark; reading a mark if there is \
             one, and big endian if not, isn't available yet",
            out,
        );
    }
    // v11-crc: 1.1 gives a CRC only its polynomial.
    let mut crc_ok = true;
    if e.local() == "CRC" {
        let what = "XTCE 1.1 gives a CRC only its polynomial, not its \
                    initial remainder, final XOR or reflections";
        crc_ok = cx.point("v11-crc", e.id, &here, what, out).is_some();
        if crc_ok {
            out.push(Record::Changed(format!(
                "{here}: initial remainder 0, no final XOR and no \
                 reflection, by v11-crc:plain-crc"
            )));
        }
    }
    // 11-crc-polynomial: Terms become hex and a width.
    if e.local() == "CRC" && crc_ok {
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
    // v11-array-sizes: 1.1 array types give only their number of
    // dimensions, each entry its sizes.  ArrayArgumentType (1112-239)
    // has no reading yet, so the editor's answers alone size it.
    if matches!(e.local(), "ArrayParameterType" | "ArrayArgumentType")
        && child_index(e, "DimensionList").is_none()
    {
        array_dimensions(e, path, cx, facts, out);
    }
    // v11-algorithm-priority: 1.2 holds a priority in 32 signed bits.
    if let Some(p) = e.get("priority") {
        if p.trim().parse::<i32>().is_err() {
            cx.refuse_only(
                "v11-algorithm-priority",
                e.id,
                &here,
                &format!(
                    "its priority {p} doesn't fit in 32 signed bits, which \
                     XTCE 1.1 allows and XTCE 1.2 can't hold; give a \
                     priority from -2147483648 to 2147483647"
                ),
                out,
            );
        } else if facts.priorities_differ {
            // v11-algorithm-order: which runs first.
            cx.point(
                "v11-algorithm-order",
                e.id,
                &here,
                "the document's algorithms give different priorities, \
                 and XTCE 1.1 doesn't say whether a smaller or a larger \
                 number runs first",
                out,
            );
        }
    }
    // v11-trigger-rate: "a 1/rate basis", a rate or a period, which
    // agree for 1, the default.
    if e.local() == "TriggerSet" {
        if let Some(r) = e.get("triggerRate") {
            if r.trim().parse::<u64>() != Ok(1) {
                let what = format!(
                    "its triggerRate is {r}, and XTCE 1.1's \"a 1/rate \
                     basis\" may be a rate or a period"
                );
                cx.point("v11-trigger-rate", e.id, &here, &what, out);
            }
        }
    }
    // v11-update-trigger: 1.1 fires it when the parameter changes.
    if e.local() == "OnParameterUpdateTrigger" {
        cx.point(
            "v11-update-trigger",
            e.id,
            &here,
            "XTCE 1.1 fires it when its parameter changes, which may mean \
             only when the value differs from the last",
            out,
        );
    }
    // v11-persistence: 1.2 adds persistence, true by default, of which
    // 1.1 says nothing.
    if e.local() == "Parameter"
        && ends_with(path, &["ParameterSet", "Parameter"])
    {
        let what = "XTCE 1.1 doesn't say whether a parameter keeps its \
                    value across a reset, and XTCE 1.2 says it does";
        let r = cx.point("v11-persistence", e.id, &here, what, out);
        if r.as_deref() == Some("not-persist") {
            if child_index(e, "ParameterProperties").is_none() {
                let at = e.elements().count();
                let pp = sibling(e, "ParameterProperties", 0);
                put_child(e, at, Node::Element(pp));
            }
            let pp = child_mut(e, "ParameterProperties").expect("put in");
            put_attr(pp, "persistence", "false");
            out.push(Record::Changed(format!(
                "{here}: persistence false, by v11-persistence:not-persist"
            )));
        }
        // C's escapes, in a string parameter's initialValue.
        match facts.param_type_of.get(&key_of(e, path)) {
            Some(Ok(Some(t))) => {
                if let Some(c) = facts.string_charsets.get(t) {
                    escapes_11(e, &here, c.as_deref(), out);
                }
            }
            Some(Err(why)) if e.get("initialValue").is_some() => {
                out.push(Record::Refused(e.id, format!("{here}: {why}")));
            }
            _ => {}
        }
    }
    // C's escapes, in a string type's initialValue.
    if path.len() >= 2
        && matches!(
            path[path.len() - 2].as_str(),
            "ParameterTypeSet" | "ArgumentTypeSet"
        )
    {
        if let Some(c) = facts.string_charsets.get(&key_of(e, path)) {
            let c = c.clone();
            escapes_11(e, &here, c.as_deref(), out);
        }
    }
    // C's escapes, in a string argument's initialValue.
    if e.local() == "Argument"
        && ends_with(path, &["ArgumentList", "Argument"])
        && e.get("initialValue").is_some()
    {
        let t = e.get("argumentTypeRef").unwrap_or_default();
        let has = |k: &Key| facts.arg_types.contains_key(k);
        match find_key(&t, &space_of(path), cx.scopes(), &has, "argument type")
        {
            Ok(Some(k)) => {
                if let Some(c) = facts.string_charsets.get(&k) {
                    escapes_11(e, &here, c.as_deref(), out);
                }
            }
            Err(why) => {
                out.push(Record::Refused(e.id, format!("{here}: {why}")));
            }
            Ok(None) => {}
        }
    }
    // v11-read-only: 1.1 calls a read-only parameter constant.
    if e.local() == "ParameterProperties"
        && e.get("readOnly")
            .is_some_and(|v| matches!(v.trim(), "true" | "1"))
    {
        cx.point(
            "v11-read-only",
            e.id,
            &here,
            "it is read-only, which XTCE 1.1 calls constant and XTCE 1.2 \
             lets its data source change",
            out,
        );
    }
    // v11-base-location: from where a derived container's containerStart
    // counts.
    if child_index(e, "BaseContainer").is_some() {
        let list = e.elements().find(|c| c.local() == "EntryList");
        for entry in list.into_iter().flat_map(|l| l.elements()) {
            let start = entry
                .elements()
                .filter(|c| c.local() == "LocationInContainerInBits")
                .any(|l| {
                    l.get("referenceLocation").as_deref()
                        == Some("containerStart")
                });
            if start {
                let at = format!("{here}/EntryList/{}", label(entry));
                cx.point(
                    "v11-base-location",
                    entry.id,
                    &at,
                    "it is placed from containerStart in a derived \
                     container, and XTCE 1.1 doesn't say whether that \
                     counts from the start of the base's entries or of the \
                     container's own",
                    out,
                );
            }
        }
    }
    // v11-string-alarm-order: which of several matching alarms applies.
    if e.local() == "StringAlarmList"
        && e.elements().filter(|c| c.local() == "StringAlarm").count() > 1
    {
        cx.point(
            "v11-string-alarm-order",
            e.id,
            &here,
            "it has more than one StringAlarm, and XTCE 1.1 doesn't say \
             which applies when several match",
            out,
        );
    }
    // v11-enum-duplicate: one value given twice.
    if e.local() == "EnumerationList" {
        let mut seen = BTreeSet::new();
        let twice = e
            .elements()
            .filter_map(|c| c.get("value"))
            .map(|v| decimal_text(&v))
            .find(|v| !seen.insert(v.clone()));
        if let Some(v) = twice {
            cx.refuse_only(
                "v11-enum-duplicate",
                e.id,
                &here,
                &format!(
                    "it gives the value {v} more than once, and XTCE 1.1 \
                     doesn't say which label that value decodes to; \
                     decoding to the first label isn't available yet"
                ),
                out,
            );
        }
    }
    if e.local() == "MetaCommand" {
        // v11-context-significance: which of several applies.
        let default = child_index(e, "DefaultSignificance").is_some();
        if let Some(list) = e
            .elements()
            .find(|c| c.local() == "ContextSignificanceList")
        {
            let n = list
                .elements()
                .filter(|c| c.local() == "ContextSignificance")
                .count();
            if n > 1 || (n == 1 && default) {
                let at = format!("{here}/{}", label(list));
                cx.point(
                    "v11-context-significance",
                    list.id,
                    &at,
                    "XTCE 1.1 doesn't say which of several significances \
                     whose contexts hold applies, or how they combine with \
                     the DefaultSignificance",
                    out,
                );
            }
        }
        // v11-verifier-inheritance: 1.1 has a derived command's
        // ExecutionVerifier replace its base's.
        let found = facts.commands.get(&key_of(e, path)).map(|v| {
            let base = v.base.clone()?;
            let (exec, complete) =
                base.map_or(Ok((false, false)), |b| base_verifiers(facts, &b))?;
            Ok::<bool, String>(
                (v.execution && exec) || (v.complete && complete),
            )
        });
        if let Some(Err(why)) = &found {
            out.push(Record::Refused(e.id, format!("{here}: {why}")));
        }
        if let Some(Ok(true)) = found {
            let what = "it gives ExecutionVerifiers or CompleteVerifiers, \
                        as its base meta-command does too, and XTCE 1.1 \
                        has a derived command's ExecutionVerifier replace \
                        its base's where XTCE 1.2 adds it";
            let chosen =
                cx.point("v11-verifier-inheritance", e.id, &here, what, out);
            // XTCE 1.2 and 1.3 can't write 1.1's reading, so the document
            // keeps its verifiers, and the reader reads them so under
            // verifier-inheritance:base-first-complete, the same reading.
            let same = matches!(
                cx.readings.reading("verifier-inheritance"),
                Reading::Chosen("base-first-complete")
            );
            if chosen.is_some() && !same {
                out.push(Record::Refused(
                    e.id,
                    format!(
                        "{here}: v11-verifier-inheritance:\
                         base-first-complete reads its verifiers as XTCE \
                         1.1 does only with --resolve-open \
                         verifier-inheritance:base-first-complete as \
                         well, which reads every meta-command's verifiers \
                         so; give both, or neither"
                    ),
                ));
            } else if chosen.is_some() {
                out.push(Record::Changed(format!(
                    "{here}: verifiers kept as written, for \
                     verifier-inheritance:base-first-complete to read"
                )));
            }
        }
    }
    // v11-argument-value: a MetaCommand's ArgumentAssignment, raw or
    // calibrated.
    if e.local() == "ArgumentAssignment"
        && ends_with(path, &["ArgumentAssignmentList", "ArgumentAssignment"])
    {
        cx.point(
            "v11-argument-value",
            e.id,
            &here,
            "XTCE 1.1 doesn't say whether an argument's value is raw or \
             calibrated; reading it as raw isn't available yet",
            out,
        );
    }
}

/// Converts the EnumerationAlarms below a 1.1 EnumeratedParameterType,
/// whose enumerationValue may be a label or a raw value (v11-enum-alarm).
///
/// # Arguments
///
/// * `e`    - The EnumeratedParameterType.
/// * `path` - The places of it and its ancestors, outermost first.
/// * `cx`   - The answers to needs and the readings of open points.
/// * `out`  - What the rules find, added to.
fn enum_alarms(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    out: &mut Vec<Record>,
) {
    let labels: Vec<(String, String)> = e
        .elements()
        .filter(|c| c.local() == "EnumerationList")
        .flat_map(|l| l.elements())
        .filter_map(|n| Some((n.get("value")?, n.get("label")?)))
        .map(|(v, l)| (decimal_text(&v), l))
        .collect();
    let above = &path[..path.len() - 1];
    let mut f = |a: &mut Element, sub: &[String]| {
        if a.local() != "EnumerationAlarm" {
            return;
        }
        let Some(v) = a.get("enumerationValue") else {
            return;
        };
        let here = place(&[above, sub].concat());
        let what = format!(
            "its enumerationValue is {v:?}, and XTCE 1.1 doesn't say \
             whether that is a label or a raw value"
        );
        let label = match cx.point("v11-enum-alarm", a.id, &here, &what, out) {
            Some(r) if r == "label" => Some(v.clone()),
            Some(_) => {
                let raw = decimal_text(&v);
                let found: Vec<&String> = labels
                    .iter()
                    .filter(|(n, _)| *n == raw)
                    .map(|(_, l)| l)
                    .collect();
                if found.len() == 1 {
                    Some(found[0].clone())
                } else {
                    out.push(Record::Refused(
                        a.id,
                        format!(
                            "{here}: v11-enum-alarm:raw-value reads \
                             {v:?} as a raw value, and the type's \
                             EnumerationList doesn't give one label for \
                             it; give the label instead"
                        ),
                    ));
                    None
                }
            }
            None => None,
        };
        if let Some(l) = label {
            take_attr(a, "enumerationValue");
            put_attr(a, "enumerationLabel", &l);
            out.push(Record::Changed(format!(
                "{here}: enumerationValue {v} -> enumerationLabel {l}, by \
                 v11-enum-alarm"
            )));
        }
    };
    visit(e, &mut Vec::new(), &mut f);
}

/// Moves a 1.1 numeric argument type's own ValidRange into its
/// ValidRangeSet, which 1.2 alone has: as the set's one range if the
/// type has no set, or narrowing each range of the set to it, as 1.1
/// says a value must lie in both (decision 25).
///
/// # Arguments
///
/// * `e`    - The FloatArgumentType or IntegerArgumentType.
/// * `here` - Where it is.
/// * `out`  - What the rules find, added to.
fn argument_valid_range(e: &mut Element, here: &str, out: &mut Vec<Record>) {
    let applies = take_attr(e, "validRangeAppliesToCalibrated");
    let ranges = take_children(e, "ValidRange");
    let id = e.id;
    let Some(own) = ranges.into_iter().next() else {
        return;
    };
    let had_set = child_index(e, "ValidRangeSet").is_some();
    if !had_set {
        let set = sibling(e, "ValidRangeSet", 0);
        // It is the last child 1.2 allows an argument type.
        let at = e.elements().count();
        put_child(e, at, Node::Element(set));
    }
    let set = child_mut(e, "ValidRangeSet").expect("put in above");
    match (&applies, set.get("validRangeAppliesToCalibrated")) {
        (Some(a), Some(h)) if a.trim() != h.trim() => {
            out.push(Record::Refused(
                id,
                format!(
                    "{here}: its ValidRange and its ValidRangeSet say \
                     differently whether they apply to the calibrated \
                     value, which 1.2 cannot; make them agree first"
                ),
            ));
            return;
        }
        (Some(a), None) => put_attr(set, "validRangeAppliesToCalibrated", a),
        _ => {}
    }
    if !had_set {
        put_child(set, 0, Node::Element(own));
        out.push(Record::Changed(format!(
            "{here}: ValidRange put in a ValidRangeSet"
        )));
        return;
    }
    let others = take_children(set, "ValidRange");
    let mut kept = Vec::new();
    for r in &others {
        match intersect(&own, r) {
            Ok(Some(k)) => kept.push(k),
            Ok(None) => {}
            Err(()) => {
                out.push(Record::Refused(
                    id,
                    format!(
                        "{here}: a bound of its ValidRange or its \
                         ValidRangeSet isn't a number, so the values in \
                         both can't be found"
                    ),
                ));
                return;
            }
        }
    }
    if kept.is_empty() {
        out.push(Record::Refused(
            id,
            format!(
                "{here}: no value lies in both its ValidRange and a range \
                 of its ValidRangeSet, as XTCE 1.1 requires a valid value \
                 to, so it has no valid value; correct the ranges"
            ),
        ));
        return;
    }
    for (i, r) in kept.into_iter().enumerate() {
        put_child(set, i, Node::Element(r));
    }
    out.push(Record::Changed(format!(
        "{here}: each range of its ValidRangeSet narrowed to its \
         ValidRange, as XTCE 1.1 has a value lie in both"
    )));
}

/// Gives a 1.1 array type the DimensionList 1.2 requires, from the
/// editor's answers, or from its entries under v11-array-sizes.
///
/// # Arguments
///
/// * `e`     - The ArrayParameterType or ArrayArgumentType.
/// * `path`  - The places of it and its ancestors, outermost first.
/// * `cx`    - The answers to needs and the readings of open points.
/// * `facts` - What is known of the whole document.
/// * `out`   - What the rules find, added to.
fn array_dimensions(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    facts: &Facts11,
    out: &mut Vec<Record>,
) {
    let Some(n) = take_attr(e, "numberOfDimensions") else {
        return;
    };
    let here = &place(path);
    let dims: usize = n.trim().parse().unwrap_or(0);
    let keys: Vec<String> = (0..dims)
        .map(|d| format!("{here}/Dimension[{d}]@size"))
        .collect();
    let answered: Option<Vec<i64>> = keys
        .iter()
        .map(|k| cx.answers.get(k).and_then(|a| a.trim().parse().ok()))
        .collect();
    let parameter = e.local() == "ArrayParameterType";
    let reading = cx.readings.reading("v11-array-sizes");
    let sizes = if let Some(s) = answered {
        Some(s)
    } else if !parameter || reading == Reading::Ask {
        for (d, key) in keys.into_iter().enumerate() {
            if !cx.answers.contains_key(&key) {
                out.push(Record::Need(
                    key,
                    format!(
                        "{here}: XTCE 1.2 needs the size of dimension {d}, \
                         which 1.1 does not hold.  Give the number of \
                         elements."
                    ),
                    None,
                ));
            }
        }
        None
    } else {
        let what = "XTCE 1.1 gives an array type only its number of \
                    dimensions, the sizes being at each container entry, \
                    and one type sized differently in different \
                    containers has no XTCE 1.3 form";
        let chosen = cx.point("v11-array-sizes", e.id, here, what, out);
        match chosen.and(facts.array_sizes.get(&key_of(e, path))) {
            Some(Ok(s)) if s.len() == dims => Some(s.clone()),
            Some(Ok(_)) => {
                out.push(Record::Refused(
                    e.id,
                    format!(
                        "{here}: v11-array-sizes:sizes-from-entries can't \
                         size it, as its entries give another number of \
                         dimensions than its numberOfDimensions, {dims}"
                    ),
                ));
                None
            }
            Some(Err(why)) => {
                out.push(Record::Refused(
                    e.id,
                    format!(
                        "{here}: v11-array-sizes:sizes-from-entries can't \
                         size it, as {why}; give its sizes with tcs-xtcee \
                         convert"
                    ),
                ));
                None
            }
            None => None,
        }
    };
    if let Some(s) = sizes {
        let list = dimension_list(e, &s);
        let at = e.elements().count();
        put_child(e, at, Node::Element(list));
        out.push(Record::Changed(format!(
            "{here}: DimensionList of sizes {s:?}"
        )));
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
        match CONSEQUENCE_LEVELS.iter().find(|(_, new)| *new == c.trim()) {
            Some((old, _)) => put_attr(e, "consequenceLevel", old),
            None => out.push(Record::Refused(
                e.id,
                format!(
                    "{here}: consequenceLevel {c} has no XTCE 1.1 \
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
    fn asks_how_to_read_a_command_containers_own_bit_order() {
        // Both kinds of CommandContainer: a MetaCommand's, whose
        // BinaryEncoding needs a SizeInBits in 1.2, and a
        // CommandContainerSet's.  The default order is only dropped;
        // another is the open point container-order (contradictory 2),
        // asked, refused under reject, and dropped under ignore.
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
                continue;
            }
            let d = doc(Version::V1_2, &inside);
            let key = reading_key("container-order");
            let o = convert(&d, Version::V1_3, &Answers::new());
            assert!(!o.done());
            assert!(o.needs.iter().all(|n| n.key == key), "{:?}", o.needs);
            let mut a = Answers::new();
            a.insert(key.clone(), "reject".to_string());
            let o = convert(&d, Version::V1_3, &a);
            assert!(o.lost.is_empty(), "{:?}", o.lost);
            let refused = o
                .refused
                .iter()
                .filter(|r| r.contains("container-order"))
                .count();
            assert_eq!(refused, 2, "{:?}", o.refused);
            a.insert(key, "ignore".to_string());
            let o = convert(&d, Version::V1_3, &a);
            assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
            assert_eq!(o.lost.len(), 2, "{:?}", o.lost);
            let text = o.doc.unwrap().write();
            assert!(!text.contains("bitOrder"), "{text}");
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
        rules_up_12_13(&mut e, &path, &cx, &BTreeMap::new(), &mut out);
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

    /// A 1.1 telemetry definition of one parameter of an 8-bit type.
    const ONE_PARAMETER_11: &str = "<TelemetryMetaData><ParameterTypeSet>\
        <IntegerParameterType name=\"i\"><UnitSet/><IntegerDataEncoding/>\
        </IntegerParameterType></ParameterTypeSet><ParameterSet>\
        <Parameter name=\"p\" parameterTypeRef=\"i\"/></ParameterSet>\
        </TelemetryMetaData>";

    #[test]
    fn writes_11_persistence_false_under_not_persist() {
        let d = doc(Version::V1_1, ONE_PARAMETER_11);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let mut a = Answers::new();
        a.insert(reading_key("v11-persistence"), "not-persist".to_string());
        let o = convert(&d, Version::V1_2, &a);
        assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
        let text = o.doc.unwrap().write();
        assert!(
            text.contains("<ParameterProperties persistence=\"false\"/>"),
            "{text}"
        );
    }

    #[test]
    fn asks_an_11_points_reading_and_refuses_another_answer() {
        let d = doc(Version::V1_1, ONE_PARAMETER_11);
        let o = convert(&d, Version::V1_2, &Answers::new());
        assert_eq!(o.needs.len(), 1, "{:?}", o.needs);
        assert_eq!(o.needs[0].key, reading_key("v11-persistence"));
        let mut a = Answers::new();
        a.insert(reading_key("v11-persistence"), "8".to_string());
        let o = convert(&d, Version::V1_2, &a);
        assert!(!o.done());
        assert!(
            o.refused[0].contains("\"8\" isn't a reading of v11-persistence"),
            "{:?}",
            o.refused
        );
    }
}

//! Moving a document from one XTCE version to another.
//!
//! A conversion goes between XTCE 1.2 and 1.3, the versions tcs-xtce
//! reads, either way, and each step is three things done to a copy of the
//! document:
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
//! says, such as a default 1.3 requires and 1.2 has no place for.  Each
//! such thing is a [`Need`], with a key; the conversion is tried again
//! with an answer for each key, and goes through only when every need is
//! met.
//!
//! The document's comments, layout and attribute order are kept: the
//! conversion changes the tree the editor holds, not a reading of it into
//! other structures, so a comment stays beside what it was written beside.
//! A comment inside an element that is taken out goes with it.

use std::collections::BTreeMap;

use crate::content::Automaton;
use crate::schema::Version;
use crate::schema::{Schema, TypeRef};
use crate::tree::{local_name, Attr, Document, Element, Id, Node};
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
    convert_checked(doc, target, answers, readings)
}

/// Converts a document that its caller has checked against its
/// version's schema, as [`convert_with`] does after checking it with
/// this crate's own check.  tcs-xtce checks a document with libxml2
/// instead, which reads `xsi:type` where this crate's check doesn't, so
/// that an XTCE 1.2 ParameterToSet's Derivation, which 1.2 can give only
/// as a TriggeredMathOperationType through `xsi:type`, reaches the rule
/// that reads it.  The result is still checked against the target's
/// schema with this crate's check.
///
/// # Arguments
///
/// * `doc`      - The document, which is not changed, and which the
///                caller has found valid against its version's schema.
/// * `target`   - The version to convert it to.
/// * `answers`  - Answers to needs a previous try reported.
/// * `readings` - The reading of each open point.
///
/// # Returns
///
/// What the conversion did, as [`convert`] says.
pub fn convert_checked(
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
        Version::V1_2 => Version::V1_3,
        Version::V1_3 => unreachable!("1.3 is the newest version"),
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
        Version::V1_2 => unreachable!("1.2 is the oldest version"),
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

/// Writes a whole number given in hexadecimal, octal or binary, with a
/// 0x, 0o or 0b prefix, in decimal, as 1.3 requires.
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
    /// where the child may be empty, at the place that most helps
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
        let types = Types::of(self.doc);
        let records =
            self.each(|e, path, out| rules_up_12_13(e, path, &cx, &types, out));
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

/// The attributes of TimeUnitsType, each with the element that has it,
/// whose picoseconds 1.2 spells picoSeconds: a time encoding's units, and
/// the timeUnits of a time type's alarm ranges, static or of a change per
/// second, both of TimeAlarmRangesType (1.2 schema, lines 3788 and 5869).
/// A numeric type's StaticAlarmRanges has no timeUnits.
const TIME_UNITS: [(&str, &str); 3] = [
    ("ChangePerSecondAlarmRanges", "timeUnits"),
    ("Encoding", "units"),
    ("StaticAlarmRanges", "timeUnits"),
];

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

/// A document's data types, each by key with the name of the element
/// that defines it, such as `IntegerArgumentType`: what a rule needs to
/// know of a type a reference names.
#[derive(Default)]
struct Types {
    /// The argument types, those of every ArgumentTypeSet.
    arguments: BTreeMap<Key, String>,
    /// The parameter types, those of every ParameterTypeSet.
    parameters: BTreeMap<Key, String>,
    /// The name of the element that encodes each parameter type of
    /// [`Types::parameters`] that has one as a child, such as
    /// `IntegerDataEncoding`: what its raw value is.
    encodings: BTreeMap<Key, String>,
    /// The parameters, those of every ParameterSet, each with its
    /// `parameterTypeRef` as written and the key of the SpaceSystem it is
    /// in, which the reference is looked up from.
    params: BTreeMap<Key, (String, Key)>,
}

impl Types {
    /// Finds a document's data types.
    ///
    /// # Arguments
    ///
    /// * `doc` - The document.
    ///
    /// # Returns
    ///
    /// The types.
    fn of(doc: &mut Document) -> Types {
        let mut types = Types::default();
        let mut f = |e: &mut Element, path: &[String]| {
            let parent = path.len().checked_sub(2).map(|i| path[i].as_str());
            let set = match parent {
                Some("ArgumentTypeSet") => &mut types.arguments,
                Some("ParameterTypeSet") => {
                    let enc = e.children.iter().find_map(|c| match c {
                        Node::Element(c) if c.local().ends_with("Encoding") => {
                            Some(c.local().to_string())
                        }
                        _ => None,
                    });
                    if let Some(enc) = enc {
                        types.encodings.insert(key_of(e, path), enc);
                    }
                    &mut types.parameters
                }
                Some("ParameterSet") if e.local() == "Parameter" => {
                    let t = e.get("parameterTypeRef").unwrap_or_default();
                    types.params.insert(key_of(e, path), (t, space_of(path)));
                    return;
                }
                _ => return,
            };
            set.insert(key_of(e, path), e.local().to_string());
        };
        visit(root_mut(doc), &mut Vec::new(), &mut f);
        types
    }
}

/// The rules of the step from XTCE 1.2 to 1.3, applied to one element.
///
/// # Arguments
///
/// * `e`        - The element.
/// * `path`     - The places of it and its ancestors, outermost first.
/// * `cx`       - The answers to needs and the readings of open points.
/// * `types`    - The document's data types.
/// * `out`      - What the rules find, added to.
fn rules_up_12_13(
    e: &mut Element,
    path: &[String],
    cx: &Ctx<'_>,
    types: &Types,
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
    // with a capital S.
    for (el, a) in TIME_UNITS {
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
    // 12-member-initial-decimal: 1.2's MemberType lets the initialValue
    // of a member of an integer type be written with a 0x, 0o or 0b
    // prefix too, and 1.3 says it is base 10, so it is written in
    // decimal.  A member of a parameter's aggregate type names a
    // parameter type, and one of an argument's, an argument type.
    if e.local() == "Member" && path.len() >= 3 {
        let value = e.get("initialValue");
        if let Some((v, d)) = value.and_then(|v| to_decimal(&v).map(|d| (v, d)))
        {
            let aggregate = &path[path.len() - 3];
            let (set, what) = if aggregate.starts_with("AggregateArgumentType")
            {
                (&types.arguments, "argument type")
            } else {
                (&types.parameters, "parameter type")
            };
            let t = e.get("typeRef").unwrap_or_default();
            let has = |k: &Key| set.contains_key(k);
            let space = space_of(path);
            match find_key(&t, &space, cx.scopes(), &has, what) {
                Ok(Some(k)) if set[&k].starts_with("Integer") => {
                    put_attr(e, "initialValue", &d);
                    out.push(Record::Changed(format!(
                        "{here}: @initialValue {v} -> {d}"
                    )));
                }
                Err(why) => {
                    out.push(Record::Refused(e.id, format!("{here}: {why}")));
                }
                Ok(_) => {}
            }
        }
    }
    // integer-prefix-12: 1.2's ComparisonType lets a number in its value
    // be written with a 0x, 0o or 0b prefix (1.2 schema, line 4412),
    // while the value is an xs:integer (line 4423), which takes none
    // (contradictory 46); 1.3 says base 10 only (line 4686).  Under
    // prefixed the number is written in base 10.  Only a value compared
    // with a number is one: a string's, an enumeration's label and the
    // rest are taken as written.
    if e.local() == "Comparison" && e.get("parameterRef").is_some() {
        integer_prefix_12(e, &here, path, cx, types, out);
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
            // applied, and nothing says how it would combine with each
            // entry's own (contradictory 2): refused, the one reading.
            if let Some(v) = take_attr(e, a) {
                if v.trim() != default {
                    let what = format!(
                        "its {a} is {v}: XTCE 1.2 says a container's \
                         BinaryEncoding may change the byte order, but \
                         not how that combines with each entry's own \
                         order, and XTCE 1.3 has no place for one \
                         (contradictory 2)"
                    );
                    // A point whose one reading is reject always refuses.
                    let _ =
                        cx.point("container-order", e.id, &here, &what, out);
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
    // FrameStreamType/ServiceRef: no text in 1.3 (v12-service-ref).  One
    // naming the attribute's service says nothing more; one naming another
    // leaves open which service is meant.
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
    // (v12-variable-string).  fills-size, the Green Book's reading, can't
    // be written in 1.3, so it isn't built yet and is never chosen here.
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
                .is_some_and(|r| r == "terminator-00")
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
        // string-sizes: a 1.2 Variable string's DynamicValue or
        // DiscreteLookupList, which 1.2 requires, with a LeadingSize or a
        // TerminationChar, which the Element Description calls an error
        // (contradictory 7). XTCE 1.3's schema makes the value the
        // string's allocation and the tag or terminator the end of its
        // characters within it, which settles the point for 1.3; 1.2's
        // schema doesn't, so such a string is refused here under
        // string-sizes:reject. A terminator v12-variable-string:
        // terminator-00 put there is asked about as a written one is: the
        // string then has a size and a terminator as well, and how the
        // two combine is this point's question, not that one's.
        let sized = child_index(e, "DynamicValue").is_some()
            || child_index(e, "DiscreteLookupList").is_some();
        let other = if has_lead {
            Some("LeadingSize")
        } else if has_term {
            Some("TerminationChar")
        } else {
            child_index(e, "TerminationChar").is_some().then_some(
                "TerminationChar (the 00 that \
                 v12-variable-string:terminator-00 supplies)",
            )
        };
        if let (true, Some(other)) = (sized, other) {
            let name = other.split(' ').next().unwrap_or(other);
            let what = format!(
                "an XTCE 1.2 Variable string has both a size from a \
                 DynamicValue or DiscreteLookupList and a {other}, which the \
                 XTCE Element Description (4.3.2.2.5.5.7) calls an error, and \
                 XTCE 1.2's schema doesn't say that the {name} ends the \
                 string within the size the value gives, as XTCE 1.3's does \
                 (contradictory 7)"
            );
            cx.point("string-sizes", e.id, &here, &what, out);
        }
    }
    // v12-argument-initial-value: 1.2 lists the forms of an argument's
    // initialValue for scalar types alone; 1.3 adds JSON for arrays and
    // aggregates.
    if e.local() == "Argument" && e.get("initialValue").is_some() {
        let t = e.get("argumentTypeRef").unwrap_or_default();
        let has = |k: &Key| types.arguments.contains_key(k);
        let space = space_of(path);
        match find_key(&t, &space, cx.scopes(), &has, "argument type") {
            Ok(Some(k))
                if matches!(
                    types.arguments[&k].as_str(),
                    "ArrayArgumentType" | "AggregateArgumentType"
                ) =>
            {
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
    // A ContextAlarm that defines no alarm means no alarm where its
    // context matches, in 1.2 as in 1.3, as a matching context takes
    // precedence over the DefaultAlarm (contradictory 82): it is kept as
    // it is.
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
    // repeat-offset-12: 1.2 gives a RepeatEntry's Offset no default, and
    // 1.3 reads an absent one as 0, contiguous.  Both of 1.2's
    // RepeatEntry types, a telemetry entry's RepeatType and a command
    // entry's ArgumentRepeatType, have it optional.
    if e.local() == "RepeatEntry" && child_index(e, "Offset").is_none() {
        let what = "the RepeatEntry has no Offset, to which XTCE 1.2 gives \
                    no default, so the distance between its copies isn't \
                    stated";
        cx.point("repeat-offset-12", e.id, &here, what, out);
    }
    // repeat-count-12: 1.2's RepeatEntry Count fits both the number of
    // entries and the number of repeats after the first, which the
    // Element Description says, while 1.3 says it is the number of
    // entries (contradictory 15).
    if e.local() == "RepeatEntry" {
        repeat_count_12(e, &here, cx, out);
    }
    // member-initial-argument-12: 1.2's MemberType says a member's
    // initialValue gives parameters' initial values, though an
    // argument's aggregate type has members of the same type; 1.3 says
    // it gives arguments' too.
    if e.local() == "Member"
        && e.get("initialValue").is_some()
        && path.len() >= 3
        && path[path.len() - 3].starts_with("AggregateArgumentType")
    {
        let what = "the member of an argument's aggregate type has an \
                    initialValue, which XTCE 1.2 says gives the initial \
                    values of parameters, not saying what it does for an \
                    argument";
        cx.point("member-initial-argument-12", e.id, &here, what, out);
    }
    // 1.2 types a ParameterToSet's Derivation as the abstract
    // MathOperationType, so a document gives it as the one type derived
    // from that, TriggeredMathOperationType, with a TriggerSet and an
    // outputParameterRef, which a ParameterToSet has no use for
    // (undefined 183).
    if e.local() == "ParameterToSet" {
        set_derivation_12(e, &here, out);
    }
    // character-width-12: 1.2 doesn't say whether a string type's
    // characterWidth limits the characters a value holds, as the Green
    // Book has it, or is a hint, as 1.3 says.  Where the type's encoding
    // codes no character wider than the width, the two agree.
    if matches!(e.local(), "StringParameterType" | "StringArgumentType") {
        if let Some(w) = e.get("characterWidth") {
            character_width_12(e, &w, &here, cx, out);
        }
    }
}

/// Applies repeat-count-12 to an XTCE 1.2 RepeatEntry: under
/// `count-all` its Count is kept, the number of entries, as XTCE 1.3
/// reads it; under `count-extra`, the number of repeats after the first,
/// as the Element Description reads it, one is added to it, so that XTCE
/// 1.3 reads the same number of entries: to a FixedValue, to each value
/// of a DiscreteLookupList, and to the intercept of a DynamicValue's
/// LinearAdjustment, which is added with a slope of 1 where there is
/// none (contradictory 15).
///
/// # Arguments
///
/// * `e`    - The RepeatEntry.
/// * `here` - Where it is.
/// * `cx`   - The answers to needs and the readings of open points.
/// * `out`  - What the rules find, added to.
fn repeat_count_12(
    e: &mut Element,
    here: &str,
    cx: &Ctx<'_>,
    out: &mut Vec<Record>,
) {
    let Some(count) = child_mut(e, "Count") else {
        return;
    };
    let at = format!("{here}/Count");
    let what = "the RepeatEntry's Count is the number of entries by XTCE \
                1.3 and the number of repeats after the first by the \
                Element Description, and XTCE 1.2's text fits both";
    if cx
        .point("repeat-count-12", count.id, &at, what, out)
        .as_deref()
        != Some("count-extra")
    {
        return;
    }
    let id = count.id;
    let refuse = |out: &mut Vec<Record>, v: &str, of: &str| {
        out.push(Record::Refused(
            id,
            format!(
                "{at}: the {of} {v:?} isn't a number this conversion can \
                 add 1 to, as repeat-count-12:count-extra asks; write it in \
                 decimal digits"
            ),
        ));
    };
    if let Some(fv) = child_mut(count, "FixedValue") {
        let v = fv.text();
        match v.trim().parse::<i64>().ok().and_then(|n| n.checked_add(1)) {
            Some(n) => {
                fv.children = vec![Node::Text(n.to_string())];
                fv.empty = false;
                out.push(Record::Changed(format!(
                    "{at}: FixedValue {} -> {n}, by \
                     repeat-count-12:count-extra",
                    v.trim()
                )));
            }
            None => refuse(out, &v, "FixedValue"),
        }
    } else if let Some(list) = child_mut(count, "DiscreteLookupList") {
        for c in &mut list.children {
            let Node::Element(d) = c else { continue };
            if d.local() != "DiscreteLookup" {
                continue;
            }
            let v = d.get("value").unwrap_or_default();
            match v.trim().parse::<i64>().ok().and_then(|n| n.checked_add(1)) {
                Some(n) => put_attr(d, "value", &n.to_string()),
                None => {
                    refuse(out, &v, "DiscreteLookup value");
                    return;
                }
            }
        }
        out.push(Record::Changed(format!(
            "{at}: each DiscreteLookup value + 1, by \
             repeat-count-12:count-extra"
        )));
    } else if let Some(dv) = child_mut(count, "DynamicValue") {
        match child_mut(dv, "LinearAdjustment") {
            Some(la) => {
                let v = la.get("intercept").unwrap_or_else(|| "0".into());
                match v.trim().parse::<f64>() {
                    Ok(n) if n.is_finite() => {
                        put_attr(la, "intercept", &(n + 1.0).to_string());
                    }
                    _ => {
                        refuse(out, &v, "LinearAdjustment intercept");
                        return;
                    }
                }
            }
            None => {
                let mut la = sibling(dv, "LinearAdjustment", dv.id);
                la.attrs.push(Attr::new("slope", "1"));
                la.attrs.push(Attr::new("intercept", "1"));
                let n = dv
                    .children
                    .iter()
                    .filter(|c| matches!(c, Node::Element(_)))
                    .count();
                put_child(dv, n, Node::Element(la));
            }
        }
        out.push(Record::Changed(format!(
            "{at}: DynamicValue's intercept + 1, by \
             repeat-count-12:count-extra"
        )));
    }
}

/// Converts an XTCE 1.2 ParameterToSet's Derivation: it loses its
/// `xsi:type`, its TriggerSet and its outputParameterRef, leaving the
/// expression XTCE 1.3's ArgumentMathOperationType holds, as XTCE 1.2
/// says the Derivation sets the ParameterToSet's own parameter once the
/// command is verified (undefined 183). A ThisParameterOperand in it,
/// which 1.2 calls the calibrator's value, is kept, as XTCE 1.3 reads it
/// as the target's calibrated value (docs/xtce-version-differences.rst,
/// 1213-105; ambiguous 5).
///
/// # Arguments
///
/// * `e`    - The ParameterToSet.
/// * `here` - Where it is.
/// * `out`  - What the rules find, added to.
fn set_derivation_12(e: &mut Element, here: &str, out: &mut Vec<Record>) {
    let Some(d) = child_mut(e, "Derivation") else {
        return;
    };
    let at = format!("{here}/Derivation");
    // The schema check allows no other attribute named type with a
    // prefix: only XML Schema's xsi:type.
    let typed: Vec<String> = d
        .attrs
        .iter()
        .filter(|a| a.name.contains(':') && local_name(&a.name) == "type")
        .map(|a| a.name.clone())
        .collect();
    for a in typed
        .iter()
        .chain(std::iter::once(&"outputParameterRef".into()))
    {
        if let Some(v) = take_attr(d, a) {
            out.push(Record::Changed(format!(
                "{at}: @{a}=\"{v}\" left out, as a ParameterToSet's \
                 Derivation sets its own parameter (undefined 183)"
            )));
        }
    }
    if !take_children(d, "TriggerSet").is_empty() {
        out.push(Record::Changed(format!(
            "{at}: TriggerSet left out, as a ParameterToSet's Derivation \
             is evaluated once the command is verified (undefined 183)"
        )));
    }
    // A ThisParameterOperand is kept: XTCE 1.3 reads it as the target's
    // calibrated value, "the calibrated/engineering value only" (XTCE 1.3
    // schema, ArgumentMathOperationType, line 5292), and XTCE 1.2's "the
    // calibrator's value only" can't be the raw value, as its next
    // sentence sends the raw value to a ParameterInstanceRefOperand (1.2
    // schema, line 2723; ambiguous 5).
}

/// Reads an XTCE 1.2 comparison's value written with a `0x`, `0o` or `0b`
/// prefix as `--resolve-open integer-prefix-12` says (contradictory 46):
/// 1.2's ComparisonType allows the prefixes for a number ("Numerical
/// values are assumed to be base 10 unless proceeded by 0x (hexadecimal),
/// 0o (octal), or 0b (binary)", 1.2 schema, line 4412) while its `value`
/// is an xs:integer (line 4423), which has none, and 1.3 allows none
/// ("For integer types it is base 10 form", 1.3 schema, line 4686).
/// Under `prefixed` the number is written in base 10, so that the
/// document is valid XTCE 1.3; under `reject` it is refused. A value
/// compared with what isn't a number, a string or an enumeration's label,
/// is taken as written, as a prefix is no part of the point there; one
/// compared with a parameter the conversion can't find is refused, as it
/// can't tell which it is.
///
/// # Arguments
///
/// * `e`     - The Comparison.
/// * `here`  - Where it is.
/// * `path`  - The places of it and its ancestors, outermost first.
/// * `cx`    - The answers to needs and the readings of open points.
/// * `types` - The document's data types and parameters.
/// * `out`   - What the rules find, added to.
fn integer_prefix_12(
    e: &mut Element,
    here: &str,
    path: &[String],
    cx: &Ctx<'_>,
    types: &Types,
    out: &mut Vec<Record>,
) {
    let Some(v) = e.get("value") else { return };
    let Some(d) = prefixed_decimal(&v) else {
        return;
    };
    let raw =
        e.get("useCalibratedValue").as_deref().map(str::trim) == Some("false");
    let r = e.get("parameterRef").unwrap_or_default();
    let numeric = compared_is_number(&r, raw, path, cx, types);
    if numeric == Some(false) {
        return;
    }
    let what = format!(
        "its value {v:?} is written with a {} prefix, which XTCE 1.2's \
         ComparisonType allows for a number while its value is an \
         xs:integer, which has none (contradictory 46)",
        &v.trim()[..2]
    );
    if cx
        .point("integer-prefix-12", e.id, here, &what, out)
        .is_none()
    {
        return;
    }
    if numeric.is_none() {
        out.push(Record::Refused(
            e.id,
            format!(
                "{here}: its value {v:?} has a {} prefix, which \
                 integer-prefix-12:prefixed reads only where the value is \
                 compared with an integer or a float, and the conversion \
                 can't tell what {r:?} is; write the value in base 10, as \
                 {d}, if it is a number",
                &v.trim()[..2]
            ),
        ));
        return;
    }
    put_attr(e, "value", &d);
    out.push(Record::Changed(format!(
        "{here}: @value {v} -> {d}, by integer-prefix-12:prefixed"
    )));
}

/// Says whether a comparison's value is compared with a number: an
/// integer or a float, as a calibrated value its parameter's type says,
/// as a raw value its encoding says.
///
/// # Arguments
///
/// * `r`     - The comparison's `parameterRef`.
/// * `raw`   - Whether it compares the raw value.
/// * `path`  - The places of the comparison and its ancestors.
/// * `cx`    - The readings that say how a reference is looked up.
/// * `types` - The document's data types and parameters.
///
/// # Returns
///
/// Whether it is a number; `None` where the parameter or its type isn't
/// found.
fn compared_is_number(
    r: &str,
    raw: bool,
    path: &[String],
    cx: &Ctx<'_>,
    types: &Types,
) -> Option<bool> {
    let space = space_of(path);
    let has = |k: &Key| types.params.contains_key(k);
    let p = find_key(r, &space, cx.scopes(), &has, "parameter").ok()??;
    let (t, at) = &types.params[&p];
    let has = |k: &Key| types.parameters.contains_key(k);
    let t = find_key(t, at, cx.scopes(), &has, "parameter type").ok()??;
    if raw {
        let enc = types.encodings.get(&t)?;
        return Some(matches!(
            enc.as_str(),
            "IntegerDataEncoding" | "FloatDataEncoding"
        ));
    }
    let kind = &types.parameters[&t];
    Some(kind.starts_with("Integer") || kind.starts_with("Float"))
}

/// Writes a number written with a `0x`, `0o` or `0b` prefix, in either
/// case and with no sign, in base 10.
///
/// # Arguments
///
/// * `v` - The number as written.
///
/// # Returns
///
/// The number in base 10, or `None` if it isn't in one of those forms
/// or doesn't fit in 128 unsigned bits, the widest integer tcs-xtce
/// reads.
fn prefixed_decimal(v: &str) -> Option<String> {
    let t = v.trim();
    let (digits, radix) = match t.get(..2) {
        Some("0x" | "0X") => (&t[2..], 16),
        Some("0o" | "0O") => (&t[2..], 8),
        Some("0b" | "0B") => (&t[2..], 2),
        _ => return None,
    };
    // from_str_radix takes a sign, which the forms don't have.
    if digits.starts_with(['+', '-']) {
        return None;
    }
    Some(u128::from_str_radix(digits, radix).ok()?.to_string())
}

/// The largest code point each of XTCE 1.2's string encodings can code
/// (StringEncodingType, 1.2 schema, line 4083's type): US-ASCII's
/// U+007F, ISO-8859-1's U+00FF, Windows-1252's U+2122 (the trade mark
/// sign, which it codes as 0x99), and Unicode's U+10FFFF for the UTF
/// encodings.
///
/// # Arguments
///
/// * `encoding` - The encoding's name.
///
/// # Returns
///
/// The code point.
fn widest_code_point(encoding: &str) -> u32 {
    match encoding.trim() {
        "US-ASCII" => 0x7F,
        "ISO-8859-1" => 0xFF,
        "Windows-1252" => 0x2122,
        _ => 0x10_FFFF,
    }
}

/// Applies character-width-12 to an XTCE 1.2 string type with a
/// characterWidth: the point is met where its encoding can code a
/// character whose code point needs more bits than the width, or where
/// the type has no encoding of its own, whose values may then hold any
/// character.  Under `hint` the width stays, as the hint XTCE 1.3 reads
/// it as.
///
/// # Arguments
///
/// * `e`     - The string type.
/// * `width` - Its characterWidth, as written.
/// * `here`  - Where it is.
/// * `cx`    - The answers to needs and the readings of open points.
/// * `out`   - What the rules find, added to.
fn character_width_12(
    e: &Element,
    width: &str,
    here: &str,
    cx: &Ctx<'_>,
    out: &mut Vec<Record>,
) {
    // The 1.2 schema allows 8 and 16 alone.
    let Ok(bits) = width.trim().parse::<u32>() else {
        return;
    };
    let encoding = e
        .elements()
        .find(|c| c.local() == "StringDataEncoding")
        .map(|c| c.get("encoding").unwrap_or_else(|| "UTF-8".to_string()));
    let widest = encoding.as_deref().map_or(0x10_FFFF, widest_code_point);
    if widest < 1 << bits {
        return;
    }
    let by = match &encoding {
        Some(name) => format!("its encoding, {name}, can code"),
        None => {
            "it has no StringDataEncoding, so its values may hold".to_string()
        }
    };
    let what = format!(
        "the string type's characterWidth is {bits} bits, and {by} a \
         character whose code point needs more; XTCE 1.2 doesn't say \
         whether the width limits the characters a value may hold, as \
         the Green Book has it, or is a hint, as XTCE 1.3 says"
    );
    cx.point("character-width-12", e.id, here, &what, out);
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
    // 12-timeunits-picoseconds, the other way.
    for (el, a) in TIME_UNITS {
        if e.local() == el && e.get(a).as_deref() == Some("picoseconds") {
            put_attr(e, a, "picoSeconds");
            out.push(Record::Changed(format!(
                "{here}: @{a} picoseconds -> picoSeconds"
            )));
        }
    }
    // A Derivation's type in 1.2, MathOperationType, is abstract, and
    // the one type the 1.2 schema derives from it,
    // TriggeredMathOperationType, requires a TriggerSet and an
    // outputParameterRef, which a 1.3 Derivation has nothing to give.
    if e.local() == "Derivation"
        && ends_with(path, &["ParameterToSet", "Derivation"])
    {
        out.push(Record::Refused(
            e.id,
            format!(
                "{here}: XTCE 1.2's schema makes a Derivation's type \
                 abstract, and the only type it derives from that one, \
                 TriggeredMathOperationType, requires a TriggerSet and an \
                 outputParameterRef, which this XTCE 1.3 Derivation has \
                 nothing to give; take it out first"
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

/// The key of a definition: the names of the SpaceSystems it is in,
/// outermost first, then its own name, as the reader keys it.
type Key = Vec<String>;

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
        // Two things are unsaid: the reading of a 1.2 Variable string with
        // both a size and a TerminationChar (contradictory 7), and the
        // lookup's defaultValue, which 1.3 needs.
        let keys: Vec<&str> = o.needs.iter().map(|n| n.key.as_str()).collect();
        let default = "SpaceSystem[S]/TelemetryMetaData/ParameterTypeSet/\
            StringParameterType[s]/StringDataEncoding/Variable/\
            DiscreteLookupList@defaultValue";
        assert_eq!(
            keys,
            ["resolve-open:string-sizes", default],
            "{:?}",
            o.needs
        );
        let mut a = Answers::new();
        a.insert(
            "resolve-open:string-sizes".to_string(),
            "tag-or-terminator".to_string(),
        );
        a.insert(default.to_string(), "0".to_string());
        let o = convert(&d, Version::V1_3, &a);
        assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
        assert!(o.doc.unwrap().write().contains("defaultValue=\"0\""));
    }

    #[test]
    fn asks_string_sizes_of_a_terminator_00_supplies() {
        // A 1.2 Variable string sized by a DynamicValue with no end
        // written: v12-variable-string:terminator-00 gives it a 00
        // TerminationChar, after which it has a size and a terminator,
        // string-sizes' question (contradictory 7), as a written one has.
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
            <IntegerParameterType name=\"n\"><IntegerDataEncoding/>\
            </IntegerParameterType>\
            <StringParameterType name=\"s\"><StringDataEncoding>\
            <Variable maxSizeInBits=\"64\"><DynamicValue>\
            <ParameterInstanceRef parameterRef=\"n\"/></DynamicValue>\
            </Variable></StringDataEncoding></StringParameterType>\
            </ParameterTypeSet><ParameterSet>\
            <Parameter name=\"n\" parameterTypeRef=\"n\"/>\
            </ParameterSet></TelemetryMetaData>";
        let d = doc(Version::V1_2, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let keys = |o: &Outcome| -> Vec<String> {
            o.needs.iter().map(|n| n.key.clone()).collect()
        };
        let mut a = Answers::new();
        let o = convert(&d, Version::V1_3, &a);
        assert_eq!(keys(&o), ["resolve-open:v12-variable-string"]);
        a.insert(
            "resolve-open:v12-variable-string".to_string(),
            "terminator-00".to_string(),
        );
        let o = convert(&d, Version::V1_3, &a);
        assert_eq!(keys(&o), ["resolve-open:string-sizes"], "{:?}", o.refused);
        assert!(
            o.needs[0]
                .question
                .contains("v12-variable-string:terminator-00"),
            "{:?}",
            o.needs
        );
        a.insert(
            "resolve-open:string-sizes".to_string(),
            "reject".to_string(),
        );
        let o = convert(&d, Version::V1_3, &a);
        assert!(o.doc.is_none());
        assert!(
            o.refused.iter().any(|r| r.contains("string-sizes")),
            "{:?}",
            o.refused
        );
        a.insert(
            "resolve-open:string-sizes".to_string(),
            "tag-or-terminator".to_string(),
        );
        let o = convert(&d, Version::V1_3, &a);
        assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
        assert!(o.doc.unwrap().write().contains("TerminationChar>00<"));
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
        up_from_12_with(inside, Answers::new())
    }

    /// Converts a 1.2 document to 1.3 as [`up_from_12`] does, with some
    /// answers given beforehand, such as the reading of an open point.
    ///
    /// # Arguments
    ///
    /// * `inside`  - What the 1.2 SpaceSystem holds.
    /// * `answers` - The answers given before the conversion asks.
    ///
    /// # Returns
    ///
    /// The conversion's outcome, its document checked.
    fn up_from_12_with(inside: &str, answers: Answers) -> Outcome {
        let d = doc(Version::V1_2, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let mut answers = answers;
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
            // container-order has one reading, reject, so the
            // conversion refuses both orders without asking.
            let d = doc(Version::V1_2, &inside);
            let o = convert(&d, Version::V1_3, &Answers::new());
            assert!(!o.done());
            assert!(o.needs.is_empty(), "{:?}", o.needs);
            assert!(o.lost.is_empty(), "{:?}", o.lost);
            let refused = o
                .refused
                .iter()
                .filter(|r| r.contains("container-order"))
                .count();
            assert_eq!(refused, 2, "{:?}", o.refused);
            // The reading ignore is gone.
            let mut a = Answers::new();
            a.insert(reading_key("container-order"), "ignore".to_string());
            let o = convert(&d, Version::V1_3, &a);
            assert!(!o.done());
            assert!(
                o.refused.iter().any(|r| r.contains("isn't a reading")),
                "{:?}",
                o.refused
            );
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
        rules_up_12_13(&mut e, &path, &cx, &Types::default(), &mut out);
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

    /// Converts an XTCE 1.2 command that sets a parameter to a
    /// Derivation, given as XTCE 1.2 allows, a TriggeredMathOperationType
    /// through xsi:type, which this crate's own check doesn't read.
    ///
    /// # Arguments
    ///
    /// * `operand` - The Derivation's first operand, written out.
    /// * `answers` - The readings, as answers.
    ///
    /// # Returns
    ///
    /// The conversion's outcome.
    fn set_derivation(operand: &str, answers: &Answers) -> Outcome {
        let d = Document::parse(&format!(
            "<?xml version=\"1.0\"?>\n<SpaceSystem xmlns=\"{}\" \
             xmlns:xsi=\"{XSI}\" name=\"S\"><TelemetryMetaData>\
             <ParameterTypeSet><FloatParameterType name=\"R\"/>\
             </ParameterTypeSet><ParameterSet>\
             <Parameter name=\"p\" parameterTypeRef=\"R\"/>\
             <Parameter name=\"o\" parameterTypeRef=\"R\"/>\
             </ParameterSet></TelemetryMetaData><CommandMetaData>\
             <MetaCommandSet><MetaCommand name=\"m\"><ParameterToSetList>\
             <ParameterToSet parameterRef=\"p\"><Derivation \
             xsi:type=\"TriggeredMathOperationType\" \
             outputParameterRef=\"o\">{operand}\
             <ValueOperand>1</ValueOperand><Operator>+</Operator>\
             <TriggerSet><OnParameterUpdateTrigger parameterRef=\"o\"/>\
             </TriggerSet></Derivation></ParameterToSet>\
             </ParameterToSetList></MetaCommand></MetaCommandSet>\
             </CommandMetaData></SpaceSystem>\n",
            Version::V1_2.namespace()
        ))
        .unwrap();
        convert_checked(&d, Version::V1_3, answers, answers)
    }

    #[test]
    fn reads_a_12_set_derivation_without_its_trigger() {
        // With no reading given: XTCE 1.2 settles it (undefined 183).
        let a = Answers::new();
        let o = set_derivation("<ValueOperand>2</ValueOperand>", &a);
        assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
        let text = o.doc.unwrap().write();
        for gone in ["xsi:type", "outputParameterRef", "TriggerSet"] {
            assert!(!text.contains(gone), "{gone}: {text}");
        }
        assert!(
            text.contains(
                "<Derivation><ValueOperand>2</ValueOperand>\
                 <ValueOperand>1</ValueOperand><Operator>+</Operator>\
                 </Derivation>"
            ),
            "{text}"
        );
    }

    #[test]
    fn keeps_a_12_set_derivations_own_operand() {
        // XTCE 1.2 calls ThisParameterOperand the calibrator's value, which
        // can't be the raw value, and XTCE 1.3 reads it as the target's
        // calibrated value (1213-105; ambiguous 5): it is kept with no
        // reading asked for.
        let o = set_derivation("<ThisParameterOperand/>", &Answers::new());
        assert!(o.done(), "{:?} {:?}", o.refused, o.needs);
        let text = o.doc.unwrap().write();
        assert!(
            text.contains("<Derivation><ThisParameterOperand/>"),
            "{text}"
        );
    }

    #[test]
    fn writes_a_12_members_prefixed_initial_value_in_decimal() {
        // XTCE 1.2's MemberType allows 0x, 0o and 0b for an integer
        // member (1213-055); a string member's text is left as written.
        // A parameter's aggregate names parameter types and an argument's
        // argument types, which here differ in kind under one name.
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
             <IntegerParameterType name=\"U8\" signed=\"false\" \
             sizeInBits=\"8\"><IntegerDataEncoding sizeInBits=\"8\"/>\
             </IntegerParameterType>\
             <StringParameterType name=\"S\"><StringDataEncoding>\
             <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>\
             </SizeInBits></StringDataEncoding></StringParameterType>\
             <AggregateParameterType name=\"Pair\"><MemberList>\
             <Member name=\"x\" typeRef=\"U8\" initialValue=\"0x1F\"/>\
             <Member name=\"y\" typeRef=\"S\" initialValue=\"0x1E\"/>\
             </MemberList></AggregateParameterType>\
             </ParameterTypeSet></TelemetryMetaData>\
             <CommandMetaData><ArgumentTypeSet>\
             <StringArgumentType name=\"U8\"><StringDataEncoding>\
             <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>\
             </SizeInBits></StringDataEncoding></StringArgumentType>\
             <IntegerArgumentType name=\"S\" signed=\"false\" \
             sizeInBits=\"8\"><IntegerDataEncoding sizeInBits=\"8\"/>\
             </IntegerArgumentType>\
             <AggregateArgumentType name=\"Pair\"><MemberList>\
             <Member name=\"x\" typeRef=\"U8\" initialValue=\"0x1D\"/>\
             <Member name=\"y\" typeRef=\"S\" initialValue=\"0b11\"/>\
             </MemberList></AggregateArgumentType>\
             </ArgumentTypeSet></CommandMetaData>";
        // An argument member's initialValue is member-initial-argument-12
        // (undefined 181), which reject refuses; applied keeps it.
        let mut answers = Answers::new();
        answers.insert(
            "resolve-open:member-initial-argument-12".to_string(),
            "applied".to_string(),
        );
        let o = up_from_12_with(inside, answers);
        let text = o.doc.as_ref().unwrap().write();
        assert!(text.contains("initialValue=\"31\""), "{text}");
        assert!(text.contains("initialValue=\"0x1E\""), "{text}");
        assert!(text.contains("initialValue=\"0x1D\""), "{text}");
        assert!(text.contains("initialValue=\"3\""), "{text}");
    }

    /// A 1.2 document with parameters of an integer, a float, a string,
    /// an enumerated and an aggregate type, and a
    /// container whose entry's IncludeCondition compares `what` with
    /// `value`.
    ///
    /// # Arguments
    ///
    /// * `what`  - The Comparison's attributes but its value.
    /// * `value` - Its value.
    ///
    /// # Returns
    ///
    /// What the SpaceSystem holds.
    fn prefixed_comparison(what: &str, value: &str) -> String {
        format!(
            "<TelemetryMetaData><ParameterTypeSet>\
             <IntegerParameterType name=\"I\" signed=\"false\" \
             sizeInBits=\"8\"><IntegerDataEncoding sizeInBits=\"8\"/>\
             </IntegerParameterType>\
             <FloatParameterType name=\"F\"><FloatDataEncoding \
             sizeInBits=\"32\"/></FloatParameterType>\
             <StringParameterType name=\"S\"><StringDataEncoding>\
             <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>\
             </SizeInBits></StringDataEncoding></StringParameterType>\
             <EnumeratedParameterType name=\"E\"><IntegerDataEncoding \
             sizeInBits=\"8\"/><EnumerationList><Enumeration value=\"1\" \
             label=\"0x1\"/></EnumerationList></EnumeratedParameterType>\
             <AggregateParameterType name=\"A\"><MemberList>\
             <Member name=\"m\" typeRef=\"I\"/></MemberList>\
             </AggregateParameterType>\
             </ParameterTypeSet><ParameterSet>\
             <Parameter name=\"PI\" parameterTypeRef=\"I\"/>\
             <Parameter name=\"PF\" parameterTypeRef=\"F\"/>\
             <Parameter name=\"PS\" parameterTypeRef=\"S\"/>\
             <Parameter name=\"PE\" parameterTypeRef=\"E\"/>\
             <Parameter name=\"PA\" parameterTypeRef=\"A\"/>\
             </ParameterSet><ContainerSet><SequenceContainer name=\"C\">\
             <EntryList><ParameterRefEntry parameterRef=\"PI\"/>\
             <ParameterRefEntry parameterRef=\"PF\"><IncludeCondition>\
             <Comparison {what} value=\"{value}\"/></IncludeCondition>\
             </ParameterRefEntry></EntryList></SequenceContainer>\
             </ContainerSet></TelemetryMetaData>"
        )
    }

    /// Converts [`prefixed_comparison`]'s document to 1.3 under a reading
    /// of integer-prefix-12.
    ///
    /// # Arguments
    ///
    /// * `what`    - The Comparison's attributes but its value.
    /// * `value`   - Its value.
    /// * `reading` - The reading of integer-prefix-12.
    ///
    /// # Returns
    ///
    /// The converted document's text.
    ///
    /// # Errors
    ///
    /// What the conversion refused, as text.
    fn convert_prefixed(
        what: &str,
        value: &str,
        reading: &str,
    ) -> Result<String, Vec<String>> {
        let d = doc(Version::V1_2, &prefixed_comparison(what, value));
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let mut answers = Answers::new();
        answers.insert(reading_key("integer-prefix-12"), reading.into());
        let o = convert(&d, Version::V1_3, &answers);
        assert!(o.needs.is_empty(), "{what} {value}: asked {:?}", o.needs);
        match o.doc {
            Some(out) if o.refused.is_empty() => {
                let r = check(&out);
                assert!(!r.has_errors(), "{:?}", r.problems);
                Ok(out.write())
            }
            _ => Err(o.refused),
        }
    }

    #[test]
    fn reads_a_12_comparisons_prefixed_number_by_integer_prefix_12() {
        // Contradictory 46: 1.2's ComparisonType allows 0x, 0o and 0b for
        // a number while its value is an xs:integer.  reject refuses one
        // compared with an integer or a float, calibrated or raw, naming
        // the point; prefixed writes it in base 10.
        for (what, value, ten) in [
            ("parameterRef=\"PI\"", "0x1F", "31"),
            ("parameterRef=\"PI\"", "0O17", "15"),
            ("parameterRef=\"PF\"", "0b101", "5"),
            (
                "parameterRef=\"PI\" useCalibratedValue=\"false\"",
                "0xff",
                "255",
            ),
            (
                "parameterRef=\"PE\" useCalibratedValue=\"false\"",
                "0x1",
                "1",
            ),
        ] {
            let got = convert_prefixed(what, value, "reject").unwrap_err();
            assert!(
                got.iter().any(|r| r.contains("integer-prefix-12")
                    && r.contains("contradictory 46")),
                "{what} {value}: {got:?}"
            );
            let text = convert_prefixed(what, value, "prefixed").unwrap();
            assert!(text.contains(&format!("value=\"{ten}\"")), "{text}");
            let was = format!("value=\"{value}\"");
            assert!(!text.contains(&was), "{text}");
        }
        // A string's value and an enumeration's label are taken as they
        // are written under either reading.
        for what in ["parameterRef=\"PS\"", "parameterRef=\"PE\""] {
            for reading in ["reject", "prefixed"] {
                let text = convert_prefixed(what, "0x1", reading).unwrap();
                assert!(text.contains("value=\"0x1\""), "{what}: {text}");
            }
        }
        // A parameter the conversion can't find is refused under both.
        for reading in ["reject", "prefixed"] {
            let got = convert_prefixed("parameterRef=\"PZ\"", "0x1", reading)
                .unwrap_err();
            assert!(
                got.iter().any(|r| r.contains("integer-prefix-12")),
                "{reading}: {got:?}"
            );
        }
        // Base 10, and a sign before a prefix, aren't the point.
        let text = convert_prefixed("parameterRef=\"PI\"", "31", "reject");
        assert!(text.unwrap().contains("value=\"31\""));
        assert_eq!(prefixed_decimal("-0x1F"), None);
        assert_eq!(prefixed_decimal("0x+1F"), None);
        assert_eq!(prefixed_decimal(" 0X1f ").as_deref(), Some("31"));
    }

    #[test]
    fn a_looked_up_repeat_count_gains_one_under_count_extra() {
        // A 1.2 Count read as the number of repeats after the first
        // (repeat-count-12:count-extra, contradictory 15): each value a
        // DiscreteLookup gives is one more entry in 1.3.  The list's
        // defaultValue, which 1.2 lacks, is asked for as a 1.3 count.
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
            <IntegerParameterType name=\"U8\" signed=\"false\">\
            <IntegerDataEncoding sizeInBits=\"8\"/>\
            </IntegerParameterType></ParameterTypeSet><ParameterSet>\
            <Parameter name=\"n\" parameterTypeRef=\"U8\"/>\
            <Parameter name=\"x\" parameterTypeRef=\"U8\"/>\
            </ParameterSet><ContainerSet>\
            <SequenceContainer name=\"P\"><EntryList>\
            <ParameterRefEntry parameterRef=\"n\"/>\
            <ParameterRefEntry parameterRef=\"x\"><RepeatEntry><Count>\
            <DiscreteLookupList><DiscreteLookup value=\"2\">\
            <Comparison parameterRef=\"n\" value=\"1\"/>\
            </DiscreteLookup></DiscreteLookupList></Count>\
            <Offset><FixedValue>0</FixedValue></Offset></RepeatEntry>\
            </ParameterRefEntry></EntryList></SequenceContainer>\
            </ContainerSet></TelemetryMetaData>";
        let mut answers = Answers::new();
        answers.insert(
            "resolve-open:repeat-count-12".to_string(),
            "count-extra".to_string(),
        );
        let o = up_from_12_with(inside, answers);
        let text = o.doc.as_ref().unwrap().write();
        assert!(text.contains("DiscreteLookup value=\"3\""), "{text}");
        assert!(text.contains("defaultValue=\"8\""), "{text}");
    }

    #[test]
    fn spells_a_time_alarms_picoseconds_as_each_version_does() {
        // Both of a time type's alarm ranges have timeUnits, of
        // TimeUnitsType, whose picoseconds 1.2 spells picoSeconds.
        let inside = |units: &str| {
            format!(
                "<TelemetryMetaData><ParameterTypeSet>\
                 <RelativeTimeParameterType name=\"T\"><Encoding>\
                 <FloatDataEncoding sizeInBits=\"64\"/></Encoding>\
                 <DefaultAlarm>\
                 <StaticAlarmRanges timeUnits=\"{units}\">\
                 <WarningRange minInclusive=\"1\"/></StaticAlarmRanges>\
                 <ChangePerSecondAlarmRanges timeUnits=\"{units}\">\
                 <WarningRange minInclusive=\"1\"/>\
                 </ChangePerSecondAlarmRanges></DefaultAlarm>\
                 </RelativeTimeParameterType></ParameterTypeSet>\
                 </TelemetryMetaData>"
            )
        };
        let o = up_from_12(&inside("picoSeconds"));
        let up = o.doc.unwrap();
        let text = up.write();
        assert_eq!(text.matches("timeUnits=\"picoseconds\"").count(), 2);
        let back = convert(&up, Version::V1_2, &Answers::new());
        assert!(back.refused.is_empty(), "{:?}", back.refused);
        let text = back.doc.unwrap().write();
        assert_eq!(text.matches("timeUnits=\"picoSeconds\"").count(), 2);
    }

    #[test]
    fn says_why_a_13_derivation_has_no_12_form() {
        // XTCE 1.2 can hold a ParameterToSet's Derivation through
        // TriggeredMathOperationType (1.2 schema, lines 2604 to 2610), so
        // the refusal says what that type needs, not that 1.2 has none.
        let inside = "<TelemetryMetaData><ParameterTypeSet>\
             <FloatParameterType name=\"R\"/></ParameterTypeSet>\
             <ParameterSet><Parameter name=\"p\" parameterTypeRef=\"R\"/>\
             </ParameterSet></TelemetryMetaData>\
             <CommandMetaData><MetaCommandSet><MetaCommand name=\"m\">\
             <ParameterToSetList><ParameterToSet parameterRef=\"p\">\
             <Derivation><ValueOperand>1</ValueOperand></Derivation>\
             </ParameterToSet></ParameterToSetList></MetaCommand>\
             </MetaCommandSet></CommandMetaData>";
        let d = doc(Version::V1_3, inside);
        assert!(!check(&d).has_errors(), "{:?}", check(&d).problems);
        let o = convert(&d, Version::V1_2, &Answers::new());
        assert!(
            matches!(&o.refused[..], [m]
                if m.contains("TriggeredMathOperationType")
                    && m.contains("TriggerSet")
                    && !m.contains("no 1.2 document")),
            "{:?}",
            o.refused
        );
    }

    #[test]
    fn writes_prefixed_numbers_in_decimal() {
        assert_eq!(to_decimal("0x1F").as_deref(), Some("31"));
        assert_eq!(to_decimal("0b101").as_deref(), Some("5"));
        assert_eq!(to_decimal("12"), None);
    }
}

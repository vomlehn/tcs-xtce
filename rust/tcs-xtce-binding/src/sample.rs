//! Generates schema-valid sample XTCE documents that exercise the
//! bindings.
//!
//! Samples are made from the same binding model as the libraries. Choice
//! alternatives and enumeration values are rotated across samples until
//! every alternative and every element of every type has been written at
//! least once, so round-tripping the samples covers the whole generated
//! API.

use std::collections::{HashMap, HashSet};

use crate::binding::{Binding, Card, ChoiceField, ContentField, Record};
use crate::model::TypeRef;

/// The most samples made.
const MAX_SAMPLES: usize = 64;
/// How many times a type is written in full in one sample.
const EXPANSIONS_PER_TYPE: usize = 2;

/// Values for the simple types that a pattern restricts, by type.
const PATTERN_VALUES: &[(&str, &[&str])] = &[
    ("BinaryType", &["0b101"]),
    ("HexadecimalType", &["0x1F"]),
    ("OctalType", &["0o17"]),
    ("ByteOrderArbitraryType", &["0,1", "1,0"]),
    ("ByteOrderType", &["mostSignificantByteFirst", "1,0"]),
    ("EpochType", &["TAI", "2024-01-02", "1970-01-01T00:00:00Z"]),
    ("FixedIntegerValueType", &["42", "0x2A", "0o52", "0b101010"]),
];

/// Values for the XSD builtin types, by type.
const LEXICAL: &[(&str, &[&str])] = &[
    (
        "dateTime",
        &["2024-01-02T03:04:05Z", "2024-06-30T23:59:59.5+01:00"],
    ),
    ("date", &["2024-01-02"]),
    ("duration", &["PT1.5S", "P1DT2H"]),
    ("hexBinary", &["0A1B", "ff00"]),
    ("anyURI", &["http://example.com/xtce", "urn:x:y"]),
    ("boolean", &["true", "false"]),
    ("int", &["7", "-3"]),
    ("long", &["42", "-9000000000"]),
    ("integer", &["17"]),
    ("unsignedShort", &["65535", "8"]),
    ("double", &["1.5", "0.25", "42.0", "1e-05", "2.5e+20"]),
];

/// Sets whose children are all selected by an xs:key on @name ("Set/*"),
/// so that children without a name attribute make an instance invalid.
const KEYED_SETS: &[&str] = &["MessageSetType"];

/// Plain strings, including characters that need escaping.
const STRINGS: &[&str] =
    &["text", "a < b & \"c\" > 'd'", "multi\nline", "üñïçødé"];

/// Looks a name up in a table of values.
///
/// # Arguments
///
/// * `table` - The table.
/// * `name`  - The name.
///
/// # Returns
///
/// The name's values, if the table has it.
fn lookup(
    table: &[(&str, &'static [&'static str])],
    name: &str,
) -> Option<&'static [&'static str]> {
    table.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Escapes text for XML content, as Python's `saxutils.escape` does.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The text with `&`, `<` and `>` escaped.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Quotes text as an XML attribute value, as Python's
/// `saxutils.quoteattr` does.
///
/// # Arguments
///
/// * `s` - The text.
///
/// # Returns
///
/// The value, escaped, in double quotes, or in single quotes if it holds
/// a double quote but no single one.
fn quoteattr(s: &str) -> String {
    let s = escape(s)
        .replace('\n', "&#10;")
        .replace('\r', "&#13;")
        .replace('\t', "&#9;");
    if !s.contains('"') {
        format!("\"{s}\"")
    } else if s.contains('\'') {
        format!("\"{}\"", s.replace('"', "&quot;"))
    } else {
        format!("'{s}'")
    }
}

/// A (type, element name) slot of the schema.
type Slot = (String, String);

/// The state of making one sample document.
struct Gen<'b> {
    /// The binding.
    b: &'b Binding,
    /// The slots that earlier samples covered.
    done: &'b HashSet<Slot>,
    /// The sample's number, which rotates the values and alternatives it
    /// picks.
    seed: usize,
    /// How many values have been made, so that successive ones differ.
    counter: usize,
    /// The next alternative of each choice, by turns.
    choice_turn: HashMap<String, usize>,
    /// The next value of each enumeration, by turns.
    enum_turn: HashMap<String, usize>,
    /// How many times each type has been written in full.
    expanded: HashMap<String, usize>,
    /// The slots this sample covers.
    covered: HashSet<Slot>,
    /// The sample's lines.
    out: Vec<String>,
}

impl Gen<'_> {
    /// Counts one more value.
    ///
    /// # Returns
    ///
    /// The count.
    fn next(&mut self) -> usize {
        self.counter += 1;
        self.counter
    }

    /// Picks a schema-valid value for an attribute, a simple element or
    /// text content.
    ///
    /// # Arguments
    ///
    /// * `t`    - The value's simple type.
    /// * `name` - The attribute's or element's name; names and references
    ///            get identifier-like values.
    ///
    /// # Returns
    ///
    /// The value's lexical form, unescaped: an enumeration's values in
    /// turn, values that match a pattern type, small integers and doubles
    /// for restricted types, or rotating plain strings.
    fn scalar(&mut self, t: &TypeRef, name: &str) -> String {
        let s = match t {
            TypeRef::Enum(n) => {
                let values = &self.b.schema.enums[n].values;
                let k = *self.enum_turn.get(n).unwrap_or(&self.seed);
                self.enum_turn.insert(n.clone(), k + 1);
                return values[k % values.len()].clone();
            }
            TypeRef::Scalar(s) => s,
            TypeRef::Complex(n) => panic!("{n} isn't a simple type"),
        };
        let n = self.next();
        let sn = s.simple_name.as_deref().unwrap_or("");
        if let Some(vals) = lookup(PATTERN_VALUES, sn) {
            return vals[(n + self.seed) % vals.len()].to_string();
        }
        if sn.contains("Name")
            || matches!(name, "name" | "ref" | "parameterRef" | "argumentRef")
        {
            return format!("n{n}");
        }
        let b = s.builtin.as_str();
        if !sn.is_empty() && matches!(b, "int" | "long" | "integer") {
            // Restricted, such as positive, integers.
            return (n % 1000 + 1).to_string();
        }
        if !sn.is_empty() && b == "double" {
            // Restricted, such as percent, doubles.
            return ["1.5", "42.0", "0.25"][n % 3].to_string();
        }
        if let Some(vals) = lookup(LEXICAL, b) {
            return vals[(n + self.seed) % vals.len()].to_string();
        }
        format!("{}{n}", STRINGS[(n + self.seed) % STRINGS.len()])
    }

    /// Appends an element to the sample.
    ///
    /// # Arguments
    ///
    /// * `tag`     - The element's name.
    /// * `t`       - Its type.
    /// * `path`    - The names of the types it is nested in, to stop
    ///               recursion.
    /// * `minimal` - Whether to write only what the schema requires.
    /// * `fixed`   - The element's fixed value, if the schema gives one.
    fn element(
        &mut self,
        tag: &str,
        t: &TypeRef,
        path: &[&str],
        minimal: bool,
        fixed: Option<&str>,
    ) {
        if let TypeRef::Complex(n) = t {
            let b = self.b;
            self.record(&b.records[n], tag, path, minimal, false);
        } else {
            let value = match fixed {
                Some(f) => f.to_string(),
                None => self.scalar(t, tag),
            };
            self.out.push(format!("<{tag}>{}</{tag}>", escape(&value)));
        }
    }

    /// Appends an element of a complex type to the sample, with its
    /// attributes and content. A type already on the path, or already
    /// written in full EXPANSIONS_PER_TYPE times, is written minimally.
    ///
    /// # Arguments
    ///
    /// * `r`       - The type's record.
    /// * `tag`     - The element's name.
    /// * `path`    - The names of the types it is nested in.
    /// * `minimal` - Whether to write only what the schema requires.
    /// * `root`    - Whether it is the document root, which declares the
    ///               namespace.
    fn record(
        &mut self,
        r: &Record,
        tag: &str,
        path: &[&str],
        mut minimal: bool,
        root: bool,
    ) {
        if !minimal {
            let seen = *self.expanded.get(&r.name).unwrap_or(&0);
            if path.contains(&r.name.as_str()) || seen >= EXPANSIONS_PER_TYPE {
                minimal = true;
            } else {
                self.expanded.insert(r.name.clone(), seen + 1);
            }
        }
        let mut path = path.to_vec();
        path.push(&r.name);
        let mut head = format!("<{tag}");
        if root {
            head += &format!(" xmlns=\"{}\"", self.b.schema.namespace);
        }
        for a in &r.attrs {
            if a.required || !minimal {
                let v = self.scalar(&a.ty, &a.xml);
                head += &format!(" {}={}", a.xml, quoteattr(&v));
            }
        }
        if let Some(text) = &r.text {
            let value = if r.name == "UnitType" {
                "m/s".to_string()
            } else {
                self.scalar(&TypeRef::Scalar(text.ty.clone()), "value")
            };
            self.out.push(format!("{head}>{}</{tag}>", escape(&value)));
            return;
        }
        let start = self.out.len();
        self.out.push(format!("{head}>"));
        for f in &r.content {
            let (card, min, max) = f.occurs();
            let mut count = if minimal { min } else { min.max(1) };
            if KEYED_SETS.contains(&r.name.as_str()) && max == 1 {
                // Every child must carry the key's @name.
                count = min;
            }
            if card == Card::Many && !minimal && max != 1 {
                count = count.max(if max > 0 { max.min(2) } else { 2 });
            }
            for _ in 0..count {
                match f {
                    ContentField::Elem(e) => {
                        self.covered.insert((r.name.clone(), e.xml.clone()));
                        self.element(
                            &e.xml,
                            &e.ty,
                            &path,
                            minimal,
                            e.fixed.as_deref(),
                        );
                    }
                    ContentField::Choice(c) => self.choice(c, &path, minimal),
                }
            }
        }
        if self.out.len() == start + 1 {
            // No whitespace in empty content.
            self.out[start] = format!("{head}/>");
        } else {
            self.out.push(format!("</{tag}>"));
        }
    }

    /// Appends one alternative of a choice: the default one when minimal,
    /// otherwise one no sample has covered yet, or the next in turn.
    ///
    /// # Arguments
    ///
    /// * `f`       - The choice field.
    /// * `path`    - The names of the types it is nested in.
    /// * `minimal` - Whether to write only what the schema requires.
    fn choice(&mut self, f: &ChoiceField, path: &[&str], minimal: bool) {
        let b = self.b;
        let c = b.choice(f);
        let v = if minimal {
            &c.variants[c.default_variant]
        } else {
            // Prefer alternatives no earlier sample has covered yet.
            let fresh = c.variants.iter().find(|v| {
                let slot = (c.name.clone(), v.xml.clone());
                !self.done.contains(&slot) && !self.covered.contains(&slot)
            });
            match fresh {
                Some(v) => v,
                None => {
                    let k =
                        *self.choice_turn.get(&c.name).unwrap_or(&self.seed);
                    self.choice_turn.insert(c.name.clone(), k + 1);
                    &c.variants[k % c.variants.len()]
                }
            }
        };
        self.covered.insert((c.name.clone(), v.xml.clone()));
        self.element(&v.xml, &v.ty, path, minimal, v.fixed.as_deref());
    }
}

/// Finds every element slot of every type reachable from the root.
///
/// # Arguments
///
/// * `b`    - The binding.
/// * `root` - The name of the root element's type.
///
/// # Returns
///
/// A (type, element name) pair for each element of each record and each
/// alternative of each choice, except the single children of keyed sets.
fn all_targets(b: &Binding, root: &str) -> HashSet<Slot> {
    let mut targets = HashSet::new();
    let mut seen = HashSet::new();
    let mut todo = vec![root.to_string()];
    while let Some(n) = todo.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        if let Some(r) = b.records.get(&n) {
            for f in &r.content {
                match f {
                    ContentField::Elem(e) => {
                        if !(KEYED_SETS.contains(&n.as_str()) && e.max == 1) {
                            targets.insert((n.clone(), e.xml.clone()));
                        }
                        todo.extend(e.ty.complex().map(str::to_string));
                    }
                    ContentField::Choice(c) => todo.push(c.choice.clone()),
                }
            }
        } else {
            for v in &b.choices[&n].variants {
                targets.insert((n.clone(), v.xml.clone()));
                todo.extend(v.ty.complex().map(str::to_string));
            }
        }
    }
    targets
}

/// Makes sample documents that together cover the schema.
///
/// # Arguments
///
/// * `b` - The binding.
///
/// # Returns
///
/// (file name, XML text) pairs: up to MAX_SAMPLES samples, each covering
/// something earlier ones didn't, then COVERAGE.txt, which reports what
/// they cover.
pub fn generate(b: &Binding) -> Vec<(String, String)> {
    let (root_tag, root_type) = b.schema.root();
    let targets = all_targets(b, root_type);
    let mut covered: HashSet<Slot> = HashSet::new();
    let mut samples = Vec::new();
    for seed in 0..MAX_SAMPLES {
        let mut g = Gen {
            b,
            done: &covered,
            seed,
            counter: 0,
            choice_turn: HashMap::new(),
            enum_turn: HashMap::new(),
            expanded: HashMap::new(),
            covered: HashSet::new(),
            out: Vec::new(),
        };
        g.record(&b.records[root_type], root_tag, &[], false, true);
        let (gc, out) = (g.covered, g.out);
        let new = gc.iter().any(|s| !covered.contains(s));
        if !new && seed > 0 {
            continue;
        }
        covered.extend(gc);
        let text = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n{}\n",
            out.join("\n")
        );
        samples.push((format!("sample_{:02}.xtce", samples.len()), text));
        if targets.is_subset(&covered) {
            break;
        }
    }
    let mut missing: Vec<&Slot> = targets.difference(&covered).collect();
    missing.sort();
    let mut report = vec![
        format!("samples: {}", samples.len()),
        format!("covered: {}/{}", covered.len(), targets.len()),
    ];
    report.extend(missing.iter().map(|(t, e)| format!("uncovered: {t}.{e}")));
    samples.push(("COVERAGE.txt".to_string(), report.join("\n") + "\n"));
    samples
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoteattr_matches_saxutils() {
        assert_eq!(quoteattr("a<b"), "\"a&lt;b\"");
        assert_eq!(quoteattr("say \"hi\""), "'say \"hi\"'");
        assert_eq!(quoteattr("'\"'"), "\"'&quot;'\"");
        assert_eq!(quoteattr("a\nb"), "\"a&#10;b\"");
    }
}

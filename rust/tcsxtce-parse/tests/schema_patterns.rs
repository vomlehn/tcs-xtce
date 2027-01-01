//! Tests that libxml2, which checks every document against OMG's XTCE
//! schema before tcs-xtce reads it, enforces each `<pattern>` of the XTCE
//! 1.3 and 1.2 schemas as XML Schema defines patterns, and that tcs-xtce's
//! own reader refuses what libxml2 wrongly lets through.
//!
//! libxml2 2.15.2 mis-enforces some patterns: in an outer group repeated
//! with `*`, whose content is a literal followed by a parenthesized group
//! repeated with `*` or `+`, the literal is skipped, so that `(a(b)*)*`
//! matches `b`. A value the schema refuses can then pass the schema
//! check, and only what tcs-xtce's reader checks itself stands between it
//! and the mission.
//!
//! For each pattern, this test builds a schema holding only that pattern,
//! on its type's base, and checks strings against it with libxml2 through
//! tcsxtce-validate, as reading a document does. It holds each verdict
//! against the strict reading: the pattern translated from XML Schema's
//! syntax (XML Schema 1.1 Part 2, Appendix G, W3C, 2012,
//! <https://www.w3.org/TR/xmlschema11-2/#regexs>) into the `regex`
//! crate's, whose engine is a finite automaton (see the `xsd_regex`
//! module). A disagreement fails the test, naming the pattern, its type,
//! the string and both verdicts, unless [`KNOWN`] records the pattern: a
//! libxml2 defect, whose strings libxml2 is then expected to judge as
//! [`Known::libxml2`] says, so that any other change in libxml2's
//! behaviour still fails the test. For each string libxml2 wrongly lets
//! through, the test asks tcs-xtce's reader, through [`Known::reader`],
//! whether it refuses it, and fails on one the reader takes unless the
//! entry records that gap.
//!
//! The strings are made from each pattern in two ways:
//!
//! 1. Every string up to a length, over one character from each class of
//!    characters the pattern can't tell apart. The classes are the
//!    pattern's minterms: the characters grouped by which of its atoms
//!    (literals, character classes, escapes) match them, as symbolic
//!    automata split an alphabet (M. Veanes, P. de Halleux and
//!    N. Tillmann, "Rex: Symbolic Regular Expression Explorer", Third
//!    International Conference on Software Testing, Verification and
//!    Validation (ICST), IEEE, 2010, pp. 498-507,
//!    <https://doi.org/10.1109/ICST.2010.15>). Every string up to a
//!    bound is bounded exhaustive testing (K. Sullivan, J. Yang, D. Coppit,
//!    S. Khurshid and D. Jackson, "Software Assurance by Bounded
//!    Exhaustive Testing", Proceedings of the 2004 ACM SIGSOFT
//!    International Symposium on Software Testing and Analysis (ISSTA),
//!    pp. 133-142, <https://doi.org/10.1145/1007512.1007531>): a defect
//!    that shows in short strings, as the nested-group one does, is found.
//! 2. Each of the shortest strings the pattern allows, with each of its
//!    characters replaced in turn by every character of a pool (all of
//!    printable ASCII, tab, line feed, carriage return and a few beyond
//!    ASCII): a boundary-value check of each character class, which finds
//!    a class libxml2 reads with a wrong range or a missing member.

mod xsd_regex;

use std::collections::BTreeMap;

use tcsxtce_parse::path_reference::{self, Form};
use tcsxtce_validate::{Schema, DOMAIN_VALIDITY};
use xsd_regex::strict;

/// The most strings made in the first way for one pattern; the length
/// bound is the largest that keeps to it.
const BUDGET: usize = 150_000;

/// How many of the shortest strings a pattern allows are varied in the
/// second way.
const SEEDS: usize = 16;

/// The characters beyond ASCII in the pool: a no-break space, a letter
/// with an accent, an Arabic-Indic digit (a `\d` beyond ASCII), the line
/// separator, the replacement character and a character beyond the Basic
/// Multilingual Plane.
const BEYOND_ASCII: [char; 6] = [
    '\u{A0}',
    '\u{E9}',
    '\u{660}',
    '\u{2028}',
    '\u{FFFD}',
    '\u{10000}',
];

/// What tcs-xtce's reader makes of a value that the schema's pattern
/// refuses and libxml2 lets through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Judged {
    /// The reader refuses it, under every setting.
    Refused,
    /// The reader takes it under a setting, as the user decided: the
    /// setting and the decision.
    Deliberate(&'static str),
    /// The reader takes it, and no decision says it should: a silent gap.
    Taken,
}

/// A disagreement between libxml2 and XML Schema over a pattern of the
/// XTCE schemas, known and explained.
struct Known {
    /// The pattern, as the schema writes it.
    pattern: &'static str,
    /// A pattern that, read as XML Schema reads one, allows exactly the
    /// strings libxml2 lets through for [`Known::pattern`]: what libxml2
    /// is measured against instead, so that a change in its behaviour
    /// still fails the test.
    libxml2: &'static str,
    /// Why libxml2 differs.
    reason: &'static str,
    /// Judges a value the way tcs-xtce's reader does, for the attributes
    /// of the pattern's type.
    reader: fn(&str) -> Judged,
    /// Whether the reader is known to take some value libxml2 wrongly
    /// lets through: a silent gap, listed to be fixed.
    gap: bool,
}

/// Judges a reference of `ExpandedNameReferenceWithPathType` as the
/// reader does, through [`path_reference::form`], which every attribute
/// of the type is read with.
///
/// # Arguments
///
/// * `value` - The reference.
///
/// # Returns
///
/// What the reader makes of it.
fn path_reference_reader(value: &str) -> Judged {
    match path_reference::form(value) {
        Form::Valid => Judged::Taken,
        Form::ShortName { .. } => Judged::Deliberate(
            "--resolve-open path-short-name:any-name takes a one-character \
             name before an index or a member, as the type's annotation \
             does (contradictory 89, decision Q-dp-16)",
        ),
        Form::NameAfterIndex { .. } | Form::Invalid => Judged::Refused,
    }
}

/// The disagreements known, by pattern.
const KNOWN: &[Known] = &[Known {
    // XTCE 1.3's ExpandedNameReferenceWithPathType, the type of every
    // parameterRef and outputParameterRef.
    pattern: path_reference::WITH_PATH,
    // The name that begins each repetition of the last group made
    // optional: so a one-character name takes indexes and members
    // (`a[1]`, `a.b`), and a name may follow an index directly
    // (`a[1]x`).
    libxml2: concat!(
        r"(/?(|\.{1,2}/|[^.\[\]:/ \t]+))*[^.\[\]:/ \t]+",
        r"([^\.\[\]:/ \t]*(\[[0-9]+\])*(\.[^\.\[\]:/ \t]+(\[[0-9]+\])*)*)*",
    ),
    reason: "libxml2 2.15.2 skips the literal that begins a starred group \
             when a parenthesized group repeated with * or + follows it, as \
             in (a(b)*)*, which it lets match b",
    reader: path_reference_reader,
    gap: false,
}];

/// One `<pattern>` of a schema.
#[derive(Debug, Clone)]
struct Facet {
    /// The schema's XTCE version, such as `1.3`.
    version: &'static str,
    /// The simple type the pattern is in.
    ty: String,
    /// The built-in type the simple type restricts, without a prefix.
    base: String,
    /// The pattern, with the schema's escapes undone.
    pattern: String,
}

/// Undoes XML's escapes in an attribute value: the five predefined
/// entities and character references.
///
/// # Arguments
///
/// * `value` - The value as written.
///
/// # Returns
///
/// The value.
///
/// # Panics
///
/// If the value has an `&` that begins none of them.
fn unescape(value: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let end = rest[at..]
            .find(';')
            .unwrap_or_else(|| panic!("an '&' with no ';' in {value:?}"));
        let name = &rest[at + 1..at + end];
        let c = match name {
            "amp" => '&',
            "lt" => '<',
            "gt" => '>',
            "quot" => '"',
            "apos" => '\'',
            _ => {
                let code = match name.strip_prefix("#x") {
                    Some(hex) => u32::from_str_radix(hex, 16),
                    None => name
                        .strip_prefix('#')
                        .unwrap_or_else(|| {
                            panic!("entity &{name}; in {value:?}")
                        })
                        .parse(),
                };
                code.ok().and_then(char::from_u32).unwrap_or_else(|| {
                    panic!("character reference &{name}; in {value:?}")
                })
            }
        };
        out.push(c);
        rest = &rest[at + end + 1..];
    }
    out.push_str(rest);
    out
}

/// Escapes a string for XML, as an attribute value or as text: `&`, `<`,
/// `>` and `"` as entities, and tab, line feed and carriage return as
/// character references, which neither attribute-value normalization nor
/// line-end handling changes.
///
/// # Arguments
///
/// * `s` - The string.
///
/// # Returns
///
/// The escaped string.
fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push_str(&format!("&#{};", c as u32)),
            _ => out.push(c),
        }
    }
    out
}

/// Finds the value of an attribute in a start tag's text.
///
/// # Arguments
///
/// * `tag`  - The tag's text, from after its name to its `>`.
/// * `name` - The attribute's name.
///
/// # Returns
///
/// The value as written, if the attribute is there.
fn attribute<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    let key = format!(" {name}=\"");
    let at = tag.find(&key)? + key.len();
    let len = tag[at..].find('"')?;
    Some(&tag[at..at + len])
}

/// Finds every start tag of an element of XML Schema's, by its local
/// name, with or without a prefix.
///
/// # Arguments
///
/// * `text`  - The schema's text.
/// * `local` - The element's local name, such as `pattern`.
///
/// # Returns
///
/// Each tag's offset, and its text from after its name to its `>`.
fn tags<'t>(text: &'t str, local: &str) -> Vec<(usize, &'t str)> {
    let mut found = Vec::new();
    for (at, _) in text.match_indices('<') {
        let rest = &text[at + 1..];
        let name_len = rest
            .find(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .unwrap_or(rest.len());
        let name = &rest[..name_len];
        if name.rsplit(':').next() == Some(local) {
            let end = rest.find('>').unwrap_or(rest.len());
            found.push((at, &rest[name_len..end]));
        }
    }
    found
}

/// Finds every pattern of a schema, with its type and that type's base.
///
/// # Arguments
///
/// * `version` - The schema's XTCE version.
/// * `text`    - The schema's text.
///
/// # Returns
///
/// The patterns, in the schema's order.
///
/// # Panics
///
/// If a pattern isn't in a named simple type's restriction.
fn facets(version: &'static str, text: &str) -> Vec<Facet> {
    let types = tags(text, "simpleType");
    let restrictions = tags(text, "restriction");
    tags(text, "pattern")
        .into_iter()
        .map(|(at, tag)| {
            let value = attribute(tag, "value").unwrap_or_else(|| {
                panic!("XTCE {version}: a pattern with no value at {at}")
            });
            let ty = types
                .iter()
                .rev()
                .find(|(t, _)| *t < at)
                .and_then(|(_, t)| attribute(t, "name"))
                .unwrap_or_else(|| {
                    panic!("XTCE {version}: pattern {value} isn't in a type")
                });
            let base = restrictions
                .iter()
                .rev()
                .find(|(r, _)| *r < at)
                .and_then(|(_, r)| attribute(r, "base"))
                .unwrap_or_else(|| {
                    panic!("XTCE {version}: {ty}'s pattern has no base")
                });
            Facet {
                version,
                ty: ty.to_string(),
                base: base.rsplit(':').next().unwrap_or(base).to_string(),
                pattern: unescape(value),
            }
        })
        .collect()
}

/// Applies a base type's whiteSpace facet, as a validator does before it
/// matches a pattern.
///
/// # Arguments
///
/// * `base` - The built-in base type.
/// * `s`    - The value.
///
/// # Returns
///
/// The value the pattern is matched against.
///
/// # Panics
///
/// If the base is one whose whiteSpace facet this test doesn't know.
fn normalize(base: &str, s: &str) -> String {
    match base {
        "string" => s.to_string(),
        "normalizedString" => s.replace(['\t', '\n', '\r'], " "),
        _ => panic!(
            "base type {base}: teach this test its whiteSpace facet (XML \
             Schema Part 2, 4.3.6)"
        ),
    }
}

/// Makes the schema holding one pattern: an element `v` whose value is of
/// an anonymous type restricting the pattern's base by the pattern.
///
/// # Arguments
///
/// * `facet` - The pattern.
///
/// # Returns
///
/// The schema, compiled by libxml2.
///
/// # Panics
///
/// If libxml2 can't compile it.
fn one_pattern_schema(facet: &Facet) -> Schema {
    let text = format!(
        concat!(
            "<?xml version=\"1.0\"?>\n",
            "<xs:schema xmlns:xs=\"http://www.w3.org/2001/XMLSchema\">\n",
            "  <xs:element name=\"v\">\n",
            "    <xs:simpleType>\n",
            "      <xs:restriction base=\"xs:{}\">\n",
            "        <xs:pattern value=\"{}\"/>\n",
            "      </xs:restriction>\n",
            "    </xs:simpleType>\n",
            "  </xs:element>\n",
            "</xs:schema>\n",
        ),
        facet.base,
        escape(&facet.pattern)
    );
    Schema::read(&text, &facet.ty).unwrap_or_else(|ps| {
        panic!("libxml2 can't compile {}'s pattern: {ps:?}", facet.ty)
    })
}

/// Says whether libxml2 lets a value through a one-pattern schema.
///
/// # Arguments
///
/// * `schema` - The schema, from [`one_pattern_schema`].
/// * `value`  - The value.
///
/// # Returns
///
/// Whether it does.
///
/// # Panics
///
/// If the document holding the value can't be read, or the refusal is
/// of something other than its validity.
fn libxml2_allows(schema: &Schema, value: &str) -> bool {
    let doc = format!("<v>{}</v>", escape(value));
    match schema.validate(doc.as_bytes(), "value") {
        Ok(()) => true,
        Err(ps) => {
            assert!(
                ps.iter().all(|p| p.domain == DOMAIN_VALIDITY),
                "libxml2 couldn't read the document for {value:?}: {ps:?}"
            );
            false
        }
    }
}

/// Makes the pool of characters: tab, line feed, carriage return, all of
/// printable ASCII and [`BEYOND_ASCII`].
///
/// # Returns
///
/// The pool, in code-point order.
fn pool() -> Vec<char> {
    let mut p: Vec<char> = ['\t', '\n', '\r'].into();
    p.extend((0x20u8..=0x7E).map(char::from));
    p.extend(BEYOND_ASCII);
    p
}

/// Picks one character of each class of characters a pattern can't tell
/// apart: the pool's characters grouped by which of the pattern's atoms
/// match them, after the base's whiteSpace facet.
///
/// # Arguments
///
/// * `facet` - The pattern.
///
/// # Returns
///
/// The first character of each class, in code-point order.
fn minterms(facet: &Facet) -> Vec<char> {
    let (_, atoms) = strict(&facet.pattern);
    let mut seen = BTreeMap::new();
    for c in pool() {
        let s = normalize(&facet.base, &c.to_string());
        let sig: Vec<bool> = atoms.iter().map(|a| a.is_match(&s)).collect();
        seen.entry(sig).or_insert(c);
    }
    let mut reps: Vec<char> = seen.into_values().collect();
    reps.sort_unstable();
    reps
}

/// Makes the strings a pattern is checked with, in the two ways the
/// module's documentation gives.
///
/// # Arguments
///
/// * `facet` - The pattern.
/// * `re`    - The pattern, compiled by [`strict`].
///
/// # Returns
///
/// The strings, and the length up to which every string over the
/// pattern's classes is among them.
fn strings(facet: &Facet, re: &regex::Regex) -> (Vec<String>, usize) {
    let reps = minterms(facet);
    let mut all = vec![String::new()];
    let mut layer = vec![String::new()];
    let mut bound = 0;
    while all.len() + layer.len() * reps.len() <= BUDGET {
        layer = layer
            .iter()
            .flat_map(|s| {
                reps.iter().map(move |c| {
                    let mut t = s.clone();
                    t.push(*c);
                    t
                })
            })
            .collect();
        all.extend(layer.iter().cloned());
        bound += 1;
    }
    let seeds: Vec<String> = all
        .iter()
        .filter(|s| !s.is_empty() && re.is_match(&normalize(&facet.base, s)))
        .take(SEEDS)
        .cloned()
        .collect();
    let pool = pool();
    for seed in &seeds {
        let chars: Vec<char> = seed.chars().collect();
        for i in 0..chars.len() {
            for c in &pool {
                let mut v = chars.clone();
                v[i] = *c;
                all.push(v.into_iter().collect());
            }
        }
    }
    (all, bound)
}

/// What checking one pattern found.
struct Checked {
    /// How many strings were checked.
    strings: usize,
    /// The length up to which every string over the pattern's classes
    /// was checked.
    bound: usize,
    /// Each failure, in words.
    failures: Vec<String>,
    /// How many strings libxml2 let through that the pattern refuses.
    wrongly_allowed: usize,
    /// How many of those the reader refuses.
    refused: usize,
    /// How many of those the reader takes by a decision.
    deliberate: usize,
    /// How many of those the reader takes with no decision: a gap.
    taken: usize,
    /// One of those the reader takes with no decision, if any.
    taken_example: Option<String>,
}

/// Says whether a value is allowed, in words.
///
/// # Arguments
///
/// * `allowed` - Whether it is.
///
/// # Returns
///
/// "allows" or "refuses".
fn verb(allowed: bool) -> &'static str {
    if allowed {
        "allows"
    } else {
        "refuses"
    }
}

/// Checks one pattern with every string made for it.
///
/// # Arguments
///
/// * `facet` - The pattern.
///
/// # Returns
///
/// What was found.
fn check(facet: &Facet) -> Checked {
    let (re, _) = strict(&facet.pattern);
    let known = KNOWN.iter().find(|k| k.pattern == facet.pattern);
    let model = known.map(|k| strict(k.libxml2).0);
    // tcs-xtce's own automaton of this pattern, where its reader makes
    // one (path_reference), which must agree with the strict reading.
    let dfa = (facet.pattern == path_reference::WITH_PATH).then(|| {
        tcsxtce_parse::regex::compile_pattern(&facet.pattern)
            .unwrap_or_else(|e| panic!("{}: {e:?}", facet.pattern))
    });
    let schema = one_pattern_schema(facet);
    let (all, bound) = strings(facet, &re);
    let place = |value: &str| {
        format!(
            "XTCE {} {}: pattern {:?}, string {value:?}",
            facet.version, facet.ty, facet.pattern
        )
    };
    let mut c = Checked {
        strings: all.len(),
        bound,
        failures: Vec::new(),
        wrongly_allowed: 0,
        refused: 0,
        deliberate: 0,
        taken: 0,
        taken_example: None,
    };
    for value in &all {
        let n = normalize(&facet.base, value);
        let allowed = re.is_match(&n);
        let libxml2 = libxml2_allows(&schema, value);
        let expected = model.as_ref().map_or(allowed, |m| m.is_match(&n));
        if libxml2 != expected {
            c.failures.push(format!(
                "{}: XML Schema {}, libxml2 {}{}",
                place(value),
                verb(allowed),
                verb(libxml2),
                if known.is_some() {
                    format!(
                        ", where the known libxml2 defect would have it {}: \
                         libxml2's behaviour changed; update KNOWN",
                        verb(expected)
                    )
                } else {
                    String::new()
                }
            ));
        }
        if let Some(d) = &dfa {
            let got = tcsxtce::packet::dfa_accepts(
                &d.starts,
                &d.trans,
                &d.accept,
                n.as_bytes(),
            );
            if got != allowed {
                c.failures.push(format!(
                    "{}: XML Schema {}, tcs-xtce's automaton {}",
                    place(value),
                    verb(allowed),
                    verb(got)
                ));
            }
        }
        if libxml2 && !allowed {
            c.wrongly_allowed += 1;
            let Some(k) = known else { continue };
            match (k.reader)(value) {
                Judged::Refused => c.refused += 1,
                Judged::Deliberate(_) => c.deliberate += 1,
                Judged::Taken => {
                    c.taken += 1;
                    c.taken_example.get_or_insert_with(|| value.clone());
                }
            }
        }
    }
    if let Some(k) = known {
        if c.taken > 0 && !k.gap {
            c.failures.push(format!(
                "{}: libxml2 lets it through though the pattern refuses it, \
                 and tcs-xtce's reader takes it too: a silent gap ({} such \
                 strings); make the reader refuse them, or record the gap in \
                 KNOWN",
                place(c.taken_example.as_deref().unwrap_or_default()),
                c.taken
            ));
        }
        if c.taken == 0 && k.gap {
            c.failures.push(format!(
                "XTCE {} {}: KNOWN records a gap in the reader, but it now \
                 refuses every string libxml2 wrongly lets through: set gap \
                 to false",
                facet.version, facet.ty
            ));
        }
    }
    c
}

/// Reads the patterns of the XTCE schemas in the checkout's references
/// directory.
///
/// # Returns
///
/// The patterns of each schema found; none if neither is there, as in a
/// checkout without OMG's schemas.
fn schema_facets() -> Vec<Facet> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../references/");
    let mut all = Vec::new();
    for version in ["1.3", "1.2"] {
        let path = format!("{dir}xtce-{version}.xsd");
        match std::fs::read_to_string(&path) {
            Ok(text) => all.extend(facets(version, &text)),
            // OMG's schemas aren't in every checkout; the check is made
            // where they are.
            Err(e) => eprintln!("{path} not checked: {e}"),
        }
    }
    all
}

#[test]
fn libxml2_enforces_the_schemas_patterns() {
    let facets = schema_facets();
    let results: Vec<(Facet, Checked)> = std::thread::scope(|s| {
        let handles: Vec<_> = facets
            .iter()
            .map(|f| s.spawn(move || (f.clone(), check(f))))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut failures = Vec::new();
    for (f, c) in &results {
        eprintln!(
            "XTCE {} {} {:?}: {} strings, every one to length {}",
            f.version, f.ty, f.pattern, c.strings, c.bound
        );
        if c.wrongly_allowed > 0 {
            let reason = KNOWN
                .iter()
                .find(|k| k.pattern == f.pattern)
                .map_or("not in KNOWN", |k| k.reason);
            eprintln!(
                "  libxml2 wrongly allows {} ({reason}); tcs-xtce's reader \
                 refuses {}, takes {} by a decision and {} with none",
                c.wrongly_allowed, c.refused, c.deliberate, c.taken
            );
        }
        failures.extend(c.failures.iter().take(20).cloned());
    }
    // Every entry of KNOWN must still be met, so the list stays true.
    for k in KNOWN {
        let met = results
            .iter()
            .any(|(f, c)| f.pattern == k.pattern && c.wrongly_allowed > 0);
        if !facets.is_empty() && !met {
            failures.push(format!(
                "KNOWN has pattern {:?}, but libxml2 now agrees with XML \
                 Schema on it, or no schema has it: remove the entry",
                k.pattern
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn libxml2_skips_the_literal_before_a_nested_group() {
    // The defect KNOWN rests on, at its smallest: should this fail,
    // libxml2 is fixed, and KNOWN's entries are to be checked again.
    let facet = Facet {
        version: "none",
        ty: "test".to_string(),
        base: "string".to_string(),
        pattern: "(a(b)*)*".to_string(),
    };
    let schema = one_pattern_schema(&facet);
    assert!(libxml2_allows(&schema, "ab"));
    assert!(libxml2_allows(&schema, "b"), "libxml2 is fixed");
    assert!(!strict(&facet.pattern).0.is_match("b"));
}

#[test]
fn xml_schema_patterns_are_translated() {
    // (pattern, string, whether XML Schema allows it).
    let cases: &[(&str, &str, bool)] = &[
        ("(a(b)*)*", "", true),
        ("(a(b)*)*", "abbab", true),
        ("(a(b)*)*", "b", false),
        ("a|ab", "ab", true),
        ("[a-z-[aeiou]]", "b", true),
        ("[a-z-[aeiou]]", "e", false),
        ("[^a-z-[aeiou]]", "e", false),
        ("[^a-z-[aeiou]]", "B", true),
        ("[a-]", "-", true),
        ("[-a]", "-", true),
        ("[a&&b]", "&", true),
        ("[a~~b]", "~", true),
        ("a^b$", "a^b$", true),
        ("#", "#", true),
        (".", "\r", false),
        (".", "\n", false),
        (".", "\u{2028}", true),
        (r"\d", "\u{660}", true),
        (r"\D", "5", false),
        (r"\s", "\u{A0}", false),
        (r"\s", "\r", true),
        (r"\w", "_", false),
        (r"\w", "\u{E9}", true),
        (r"\W", " ", true),
        (r"\i\c*", "x1-.", true),
        (r"\i\c*", "1x", false),
        (r"\I", ":", false),
        (r"\C", " ", true),
        (r"\p{Lu}", "A", true),
        (r"\P{Lu}", "A", false),
        (r"[\p{Nd}x]", "x", true),
        (r"\.{1,2}", "..", true),
        (r"\.{1,2}", "...", false),
        (r"a{2,}", "aaaa", true),
        (r"a{2}", "a", false),
        (
            r"\t\n\r\\\|\.\?\*\+\(\)\{\}\-\[\]\^",
            "\t\n\r\\|.?*+(){}-[]^",
            true,
        ),
    ];
    for &(p, s, want) in cases {
        let got = strict(p).0.is_match(s);
        assert_eq!(got, want, "pattern {p:?}, string {s:?}");
    }
}

#[test]
fn what_xml_schema_forbids_is_not_translated() {
    for p in [
        "a{,3}",
        "a{3,2}",
        "[a-c-e]",
        "[z-a]",
        r"\q",
        r"\p{IsBasicLatin}",
        r"\p{Xx}",
        "(a",
        "a)",
        "*a",
        "[a",
        "[a-[b]c]",
        r"\",
    ] {
        assert!(xsd_regex::translate(p).is_err(), "{p:?} is translated");
    }
}

#[test]
fn xtce_patterns_are_found() {
    // Every pattern of each schema is found, with its type and base; a
    // checkout without OMG's schemas has none to find.
    let facets = schema_facets();
    for version in ["1.3", "1.2"] {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../references/");
        let Ok(text) =
            std::fs::read_to_string(format!("{dir}xtce-{version}.xsd"))
        else {
            continue;
        };
        let written = text.matches("pattern value=").count();
        let found = facets.iter().filter(|f| f.version == version).count();
        assert_eq!(found, written, "XTCE {version}'s patterns");
    }
    if let Some(f) = facets.iter().find(|f| {
        f.version == "1.3" && f.ty == "ExpandedNameReferenceWithPathType"
    }) {
        assert_eq!(f.pattern, path_reference::WITH_PATH);
        assert_eq!(f.base, "normalizedString");
    }
}

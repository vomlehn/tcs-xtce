//! Tests of the references of XTCE 1.3's
//! `ExpandedNameReferenceWithPathType`, the type of every `parameterRef`
//! and `outputParameterRef`, as tcs-xtce reads them (contradictory 89):
//! `--resolve-open path-short-name:reject`, the default, refuses an index
//! or a member after a name of one character, as the type's pattern does,
//! and `path-short-name:any-name` takes it, as the type's annotation
//! does; a reference that neither allows is refused under every reading.
//! Each attribute of the type that tcs-xtce reads is tried with each.

mod xtce;

use tcsxtce_parse::model::{Item, Mission};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::{render, Spelling};
use tcsxtce_parse::Document;
use xtce::{
    aggregate, aggregate_mission, array_mission, compile_with, criterion, dim,
    first, fixed, space, Options,
};

/// An attribute of `ExpandedNameReferenceWithPathType`, in a piece of a
/// document that holds it.
struct Site {
    /// The attribute's name.
    attr: &'static str,
    /// The element it is on, as the message names it.
    element: &'static str,
    /// Whether its piece goes in CommandMetaData, rather than in
    /// TelemetryMetaData.
    command: bool,
}

/// A container P whose entries are `{e}`.
const PACKET: &str = r#"<ContainerSet><SequenceContainer name="P">
    <EntryList>{e}</EntryList></SequenceContainer></ContainerSet>"#;

/// A container P with a check `{c}` in its encoding.
const CHECKED: &str = r#"<ContainerSet><SequenceContainer name="P">
    <BinaryEncoding><ErrorDetectCorrect>{c}</ErrorDetectCorrect>
    </BinaryEncoding><EntryList><ParameterRefEntry parameterRef="S"/>
    </EntryList></SequenceContainer></ContainerSet>"#;

/// A math algorithm whose output is `{o}` and whose trigger is `{t}`.
const MATH: &str = r#"<AlgorithmSet><MathAlgorithm name="M">
    <MathOperation outputParameterRef="{o}"><ValueOperand>2</ValueOperand>
    <TriggerSet><OnParameterUpdateTrigger parameterRef="{t}"/></TriggerSet>
    </MathOperation></MathAlgorithm></AlgorithmSet>"#;

/// A meta-command C whose container's entries are `{e}`.
const COMMAND: &str = r#"<MetaCommandSet><MetaCommand name="C">
    <CommandContainer name="CC"><EntryList>{e}</EntryList>
    </CommandContainer></MetaCommand></MetaCommandSet>"#;

/// Fills one of the pieces above.
///
/// # Arguments
///
/// * `piece` - The piece.
/// * `key`   - The name of what it leaves to fill, as `{e}`.
/// * `with`  - What fills it.
///
/// # Returns
///
/// The piece, filled.
fn fill(piece: &str, key: &str, with: &str) -> String {
    piece.replace(key, with)
}

/// Gives every attribute of the type, each in a document piece, `{r}`
/// standing for the reference, in the order of the names of the schema
/// types that have them.
///
/// # Returns
///
/// The sites.
fn sites() -> Vec<(Site, String)> {
    let entry = |e: &str| fill(PACKET, "{e}", e);
    let check = |c: &str| fill(CHECKED, "{c}", c);
    let command = |e: &str| fill(COMMAND, "{e}", e);
    let math = |o: &str, t: &str| fill(&fill(MATH, "{o}", o), "{t}", t);
    let tm = |attr, element, text: String| {
        let command = false;
        (
            Site {
                attr,
                element,
                command,
            },
            text,
        )
    };
    let tc = |attr, element, text: String| {
        let command = true;
        (
            Site {
                attr,
                element,
                command,
            },
            text,
        )
    };
    vec![
        // ArgumentArrayParameterRefEntryType.
        tc(
            "parameterRef",
            "ArrayParameterRefEntry",
            command(r#"<ArrayParameterRefEntry parameterRef="{r}"/>"#),
        ),
        // ArgumentParameterRefEntryType.
        tc(
            "parameterRef",
            "ParameterRefEntry",
            command(r#"<ParameterRefEntry parameterRef="{r}"/>"#),
        ),
        // ArgumentParameterSegmentRefEntryType.
        tc(
            "parameterRef",
            "ParameterSegmentRefEntry",
            command(
                r#"<ParameterSegmentRefEntry parameterRef="{r}"
                   sizeInBits="8"/>"#,
            ),
        ),
        // ArrayParameterRefEntryType.
        tm(
            "parameterRef",
            "ArrayParameterRefEntry",
            entry(r#"<ArrayParameterRefEntry parameterRef="{r}"/>"#),
        ),
        // ChecksumType.
        tm(
            "parameterRef",
            "Checksum",
            check(r#"<Checksum name="sum8" parameterRef="{r}"/>"#),
        ),
        // CRCType.
        tm(
            "parameterRef",
            "CRC",
            check(
                r#"<CRC width="8" parameterRef="{r}">
                   <Polynomial>07</Polynomial></CRC>"#,
            ),
        ),
        // OnParameterUpdateTriggerType.
        tm("parameterRef", "OnParameterUpdateTrigger", math("O", "{r}")),
        // ParameterRefEntryType.
        tm(
            "parameterRef",
            "ParameterRefEntry",
            entry(r#"<ParameterRefEntry parameterRef="{r}"/>"#),
        ),
        // ParameterRefType, through ComparisonType.
        tm(
            "parameterRef",
            "Comparison",
            entry(
                r#"<ParameterRefEntry parameterRef="N"><IncludeCondition>
                   <Comparison parameterRef="{r}" value="1"/>
                   </IncludeCondition></ParameterRefEntry>"#,
            ),
        ),
        // ParameterSegmentRefEntryType.
        tm(
            "parameterRef",
            "ParameterSegmentRefEntry",
            entry(
                r#"<ParameterSegmentRefEntry parameterRef="{r}"
                   sizeInBits="8"/>"#,
            ),
        ),
        // ParityType.
        tm(
            "parameterRef",
            "Parity",
            check(r#"<Parity type="Even" parameterRef="{r}"/>"#),
        ),
        // TriggeredMathOperationType.
        tm("outputParameterRef", "MathOperation", math("{r}", "Q")),
        // XORType.
        tm("parameterRef", "XOR", check(r#"<XOR parameterRef="{r}"/>"#)),
    ]
}

/// Makes a document holding a site with a reference.
///
/// # Arguments
///
/// * `site`  - The site.
/// * `piece` - Its document piece.
/// * `r`     - The reference.
///
/// # Returns
///
/// The document.
fn document(site: &Site, piece: &str, r: &str) -> String {
    let filled = piece.replace("{r}", r);
    if site.command {
        space("Sat", "", &filled)
    } else {
        space("Sat", &filled, "")
    }
}

/// Reads a document as the command line reads one with a
/// `--resolve-open` value.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The `--resolve-open` value; empty for the defaults.
///
/// # Returns
///
/// Nothing.
///
/// # Errors
///
/// Fails, if the document is refused, with what the error says, as the
/// command line words it, after its line and column.
///
/// # Panics
///
/// Panics if `resolve` isn't a valid `--resolve-open` value.
fn read_text(text: &str, resolve: &str) -> Result<(), String> {
    let given = [resolve].into_iter().filter(|r| !r.is_empty());
    let resolve = Resolutions::parse(given).expect("a valid --resolve-open");
    Document::read_at(text.as_bytes(), None, &resolve)
        .map(|_| ())
        .map_err(|e| {
            let m = render(&e.message, Spelling::CommandLine);
            format!("{}:{}: {m}", e.line, e.column)
        })
}

/// Reads a document holding a site with a reference, as [`read_text`]
/// does.
///
/// # Arguments
///
/// * `site`    - The site.
/// * `piece`   - Its document piece.
/// * `r`       - The reference.
/// * `resolve` - The `--resolve-open` value; empty for the defaults.
///
/// # Returns
///
/// Nothing, or what the error says.
fn read(
    site: &Site,
    piece: &str,
    r: &str,
    resolve: &str,
) -> Result<(), String> {
    read_text(&document(site, piece, r), resolve)
}

/// References with an index or a member after a name of one character.
const SHORT: [&str; 4] = ["a[1]", "a.b", "S/a[1]", "/S/a.b[2]"];

/// References that every reading allows.
const AGREED: [&str; 5] = ["a", "ab[1]", "ab.c", "S/ab[1]", "/S/ab.c[2]"];

/// References that no reading allows.
const NEITHER: [&str; 12] = [
    "", "a[1]x", "a[]", "a[x]", "a[-1]", "a.", "a..b", "ab..c", "ab[1", "a/",
    "a/b[1]/c", "S/..",
];

/// Checks each site with a reference and a `--resolve-open` value.
///
/// # Arguments
///
/// * `r`       - The reference.
/// * `resolve` - The `--resolve-open` value; empty for the defaults.
/// * `check`   - Judges what reading gave, given the site and its result.
fn each_site(
    r: &str,
    resolve: &str,
    check: impl Fn(&Site, Result<(), String>),
) {
    let all = sites();
    assert_eq!(all.len(), 13, "an attribute of each type that has one");
    for (site, piece) in &all {
        check(site, read(site, piece, r, resolve));
    }
}

/// Asserts that the default refuses a reference with a one-character name
/// before an index or a member at a site, naming the attribute, the
/// element, the issue and the resolution that takes it.
///
/// # Arguments
///
/// * `r`       - The reference.
/// * `resolve` - The `--resolve-open` value: the default or `reject`.
fn assert_short_refused(r: &'static str, resolve: &'static str) {
    each_site(r, resolve, |site, got| {
        let m = got.expect_err(r);
        let at = format!("attribute {} on <{}>", site.attr, site.element);
        assert!(m.contains(&at), "{at}: {m}");
        let name = r.rsplit('/').next().unwrap();
        let name = &name[..1];
        for want in [
            format!("reference '{r}' has an index or a member after the"),
            format!("one-character name '{name}'"),
            "(contradictory 89)".to_string(),
            "path-short-name:reject rejects it".to_string(),
            "give path-short-name its other resolution, any-name".to_string(),
            "path-short-name:tcsxtce-0 or all:tcsxtce-0".to_string(),
        ] {
            assert!(m.contains(&want), "{}: {want}: {m}", site.element);
        }
    });
}

#[test]
fn the_default_refuses_a_short_name_before_an_index() {
    assert_short_refused("a[1]", "");
}

#[test]
fn the_default_refuses_a_short_name_before_a_member() {
    assert_short_refused("a.b", "");
}

#[test]
fn the_default_refuses_a_short_name_after_a_relative_path() {
    assert_short_refused("S/a[1]", "");
}

#[test]
fn the_default_refuses_a_short_name_after_an_absolute_path() {
    assert_short_refused("/S/a.b[2]", "");
}

#[test]
fn reject_refuses_a_short_name_as_the_default_does() {
    for r in SHORT {
        assert_short_refused(r, "path-short-name:reject");
    }
}

#[test]
fn any_name_takes_a_short_name() {
    for resolve in [
        "path-short-name:any-name",
        "path-short-name:tcsxtce-0",
        "all:tcsxtce-0",
    ] {
        for r in SHORT {
            each_site(r, resolve, |site, got| {
                assert_eq!(got, Ok(()), "{resolve}: {r} in {}", site.element)
            });
        }
    }
}

#[test]
fn every_reading_takes_a_longer_name() {
    for resolve in ["", "path-short-name:reject", "path-short-name:any-name"] {
        for r in AGREED {
            each_site(r, resolve, |site, got| {
                assert_eq!(got, Ok(()), "{resolve}: {r} in {}", site.element)
            });
        }
    }
}

#[test]
fn every_reading_refuses_what_neither_allows() {
    for resolve in ["", "path-short-name:any-name"] {
        for r in NEITHER {
            each_site(r, resolve, |site, got| {
                let m = got.expect_err(r);
                let at =
                    format!("attribute {} on <{}>", site.attr, site.element);
                let want =
                    format!("{at}: reference '{r}' is not one XTCE 1.3 allows");
                assert!(m.contains(&want), "{resolve}: {want}: {m}");
                assert!(m.contains("write it in that form"), "{m}");
                assert!(!m.contains("path-short-name"), "{m}");
            });
        }
    }
}

#[test]
fn a_refusal_is_placed_at_its_element() {
    let all = sites();
    let (site, piece) = all
        .iter()
        .find(|(s, _)| s.element == "ParameterRefEntry" && !s.command)
        .unwrap();
    let text = document(site, piece, "a[1]");
    let at = text.find("<ParameterRefEntry").unwrap();
    let line = text[..at].matches('\n').count() + 1;
    let m = read_text(&text, "").unwrap_err();
    assert!(m.starts_with(&format!("{line}:")), "line {line}: {m}");
}

/// References with a name directly after an index, with the name's
/// first character put in the message and the fix it gives.
const AFTER_INDEX: [(&str, &str, &str); 4] = [
    ("ab[1]c", "c", "ab[1].c"),
    ("ab.c[1]d", "d", "ab.c[1].d"),
    ("S/ab[1]c", "c", "S/ab[1].c"),
    ("ab[1][2]c", "c", "ab[1][2].c"),
];

/// Every `--resolve-open` value that reads path-short-name: none, and
/// each of its readings.
const READINGS: [&str; 4] = [
    "",
    "path-short-name:reject",
    "path-short-name:any-name",
    "path-short-name:tcsxtce-0",
];

#[test]
fn every_reading_refuses_a_name_after_an_index() {
    for resolve in READINGS {
        for (r, name, fixed) in AFTER_INDEX {
            each_site(r, resolve, |site, got| {
                let m = got.expect_err(r);
                let at =
                    format!("attribute {} on <{}>", site.attr, site.element);
                for want in [
                    at,
                    format!("reference '{r}' has the name '{name}' directly"),
                    "after an index".to_string(),
                    "nothing in XTCE says what that means".to_string(),
                    "no setting allows it (undefined 143)".to_string(),
                    format!("put a '.' before its name, as in '{fixed}'"),
                ] {
                    let m = m.replace("\n", " ");
                    assert!(m.contains(&want), "{resolve}: {want}: {m}");
                }
                assert!(!m.contains("contradictory 89"), "{m}");
            });
        }
    }
}

#[test]
fn a_name_after_an_index_is_refused_at_its_element() {
    let all = sites();
    let (site, piece) = all
        .iter()
        .find(|(s, _)| s.element == "ParameterRefEntry" && !s.command)
        .unwrap();
    let text = document(site, piece, "ab[1]c");
    let at = text.find("<ParameterRefEntry").unwrap();
    let line = text[..at].matches('\n').count() + 1;
    for resolve in READINGS {
        let m = read_text(&text, resolve).unwrap_err();
        assert!(m.starts_with(&format!("{line}:")), "line {line}: {m}");
    }
}

#[test]
fn a_member_or_another_index_after_an_index_is_taken() {
    for resolve in READINGS {
        for r in ["ab[1].c", "ab[1][2]", "ab[1].c[2]", "S/ab[1].c"] {
            each_site(r, resolve, |site, got| {
                assert_eq!(got, Ok(()), "{resolve}: {r} in {}", site.element)
            });
        }
    }
}

#[test]
fn an_alias_reference_is_left_to_alias_refs() {
    // The schema's pattern has no ':', so the check against it refuses an
    // alias reference, naming the reading that takes it; under that
    // reading, the check leaves it to the reader, which leaves it to
    // alias-refs, whatever path-short-name says.
    each_site("ns:a[1]", "", |site, got| {
        let m = got.expect_err("ns:a[1]");
        assert!(m.contains("alias-refs:namespace"), "{}: {m}", site.element);
    });
    each_site("ns:a[1]", "alias-refs:namespace", |site, got| {
        assert_eq!(got, Ok(()), "{}", site.element)
    });
}

/// The readings the documents of the tests that follow a reference are
/// compiled with: `path-short-name:any-name`, and readings of the other
/// issues they meet, which this version's defaults refuse.
const ANY_NAME: &str = "path-short-name:any-name,valid-range:accept";

/// Finds the criterion of the condition on item `i` of a mission's first
/// container.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `i` - The item's index.
///
/// # Returns
///
/// The criterion's text.
///
/// # Panics
///
/// If the item has no condition.
fn condition_text(m: &Mission, i: usize) -> String {
    match &first(m).items[i] {
        Item::Cond(c) => criterion(&c.criteria[0], m).text.clone(),
        _ => panic!("item {i} has no condition"),
    }
}

#[test]
fn any_name_finds_the_element_a_short_name_indexes() {
    // An array parameter named with one character, A, its element 1
    // compared.
    let text = array_mission(
        &dim(&fixed(0), &fixed(2)),
        r#"<ParameterRefEntry parameterRef="Arr"/>
           <ParameterRefEntry parameterRef="F"><IncludeCondition>
           <Comparison parameterRef="A[1]" value="1"/>
           </IncludeCondition></ParameterRefEntry>"#,
        "U8",
        "U16",
    )
    .replace(r#"<Parameter name="Arr""#, r#"<Parameter name="A""#)
    .replace(r#"parameterRef="Arr""#, r#"parameterRef="A""#);
    let m = compile_with(&[&text], &Options::current(ANY_NAME));
    assert_eq!(condition_text(&m, 1), "/Sat/A[1] == 1");
}

#[test]
fn any_name_finds_the_member_after_a_short_name() {
    // An aggregate parameter named with one character, G, its member N
    // compared.
    let text = aggregate_mission(
        &aggregate("A", &[("N", "U8")]),
        r#"<ParameterRefEntry parameterRef="G"/>
           <ParameterRefEntry parameterRef="N"><IncludeCondition>
           <Comparison parameterRef="G.N" value="1"/>
           </IncludeCondition></ParameterRefEntry>"#,
    )
    .replace(r#"<Parameter name="Agg""#, r#"<Parameter name="G""#);
    let m = compile_with(&[&text], &Options::current(ANY_NAME));
    assert_eq!(condition_text(&m, 1), "/Sat/G.N == 1");
}

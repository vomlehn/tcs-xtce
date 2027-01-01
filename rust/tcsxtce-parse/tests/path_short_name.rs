//! Tests of the references of XTCE 1.3's
//! `ExpandedNameReferenceWithPathType`, the type of every `parameterRef`
//! and `outputParameterRef`, as tcs-xtce reads them (contradictory 89):
//! an index or a member after a name of one character, as in `a[1]`, is
//! valid and read like any other reference, as XTCE's texts but the
//! type's pattern say, with no option; every other reference the pattern
//! refuses is still refused. Each attribute of the type that tcs-xtce
//! reads is tried, with this version's defaults and with tcs-xtce 0's,
//! and references with a one-character name are followed to what they
//! name.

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

/// The `--resolve-open` values the references are read with: none, for
/// this version's defaults, and tcs-xtce 0's.
const READINGS: [&str; 2] = ["", "all:tcsxtce-0"];

/// References with an index or a member after a name of one character.
const SHORT: [&str; 6] =
    ["a[1]", "q.w", "S/a[1]", "/S/a.b[2]", "a[1][2].b", "../a[1]"];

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

#[test]
fn a_short_name_before_an_index_or_a_member_is_taken() {
    // The type's pattern refuses these, but XTCE's other texts allow
    // them, and the Green Book breaks the tie (contradictory 89): no
    // option, and no reading refuses them.
    for resolve in READINGS {
        for r in SHORT {
            each_site(r, resolve, |site, got| {
                assert_eq!(got, Ok(()), "{resolve}: {r} in {}", site.element)
            });
        }
    }
}

#[test]
fn path_short_name_is_no_option() {
    for old in ["path-short-name:reject", "path-short-name:any-name"] {
        let e = Resolutions::parse([old]).unwrap_err().to_string();
        assert!(e.contains("no issue 'path-short-name'"), "{old}: {e}");
    }
}

#[test]
fn every_reading_takes_a_longer_name() {
    for resolve in READINGS {
        for r in AGREED {
            each_site(r, resolve, |site, got| {
                assert_eq!(got, Ok(()), "{resolve}: {r} in {}", site.element)
            });
        }
    }
}

#[test]
fn every_reading_refuses_what_neither_allows() {
    for resolve in READINGS {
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
    let text = document(site, piece, "a[x]");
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
fn an_alias_reference_is_refused_by_the_schema() {
    // The schema's pattern has no ':', so the check against it refuses an
    // alias reference, though a one-character name may have an index
    // (contradictory 89): no reference names an item by an alias
    // (contradictory 70).
    each_site("ns:a[1]", "", |site, got| {
        let m = got.expect_err("ns:a[1]");
        assert!(!m.contains("alias-refs"), "{}: {m}", site.element);
    });
}

/// The readings the documents of the tests that follow a reference are
/// compiled with: readings of the other issues they meet, which this
/// version's defaults refuse.
const OTHERS: &str = "valid-range:accept";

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
fn a_short_name_finds_the_element_it_indexes() {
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
    let m = compile_with(&[&text], &Options::current(OTHERS));
    assert_eq!(condition_text(&m, 1), "/Sat/A[1] == 1");
}

#[test]
fn a_short_name_finds_the_member_it_names() {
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
    let m = compile_with(&[&text], &Options::current(OTHERS));
    assert_eq!(condition_text(&m, 1), "/Sat/G.N == 1");
}

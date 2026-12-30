//! Tests `--resolve-open assignment-whole-value` (undefined 179): an
//! ArgumentAssignment whose argumentValue gives the whole value of an
//! array or an aggregate argument. XTCE 1.3's schema gives the form of
//! such a value only for an initialValue, in JSON; its annotation of
//! argumentValue gives a form for each scalar type alone. `reject`, the
//! default, refuses it; `json` reads it as JSON, as an initialValue is,
//! but with every element and member given, as an assignment fixes the
//! whole value. With it, `assignment-whole-and-part:part-overrides` and
//! `--match-implementation assignment-whole-and-part:yamcs` (undefined
//! 173) can be read.

mod assign;
mod xtce;

use assign::{assign, assigns, derived, pack_d, packed_with, WHOLE};
use tcsxtce_parse::dynxtce::{numbered, Mission};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use xtce::{assert_rejects, try_compile_with, Options, TCSXTCE_0};

/// The JSON of an AG whose member m is 1 and n is 2, as an XML attribute
/// holds it.
const MN: &str = "{&quot;m&quot;: 1, &quot;n&quot;: 2}";

/// The reading that takes a whole value, as `--resolve-open` takes it.
const JSON: &str = "assignment-whole-value:json";

/// Compiles a document under `--resolve-open` settings, which must
/// refuse it.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The settings, as `tag:reading` separated by commas.
///
/// # Returns
///
/// The refusal's class, as [`Error::class`] names it, and its text.
///
/// # Panics
///
/// If it compiles.
fn refused(text: &str, flags: &'static str) -> (&'static str, String) {
    match try_compile_with(&[text], &Options::resolving(flags)) {
        Err(e) => (e.class(), e.render(Spelling::CommandLine)),
        Ok(_) => panic!("compiled, but should be refused"),
    }
}

/// Compiles a document under `--resolve-open` settings, which must
/// refuse it as invalid.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The settings, as `tag:reading` separated by commas.
///
/// # Returns
///
/// The refusal's text.
///
/// # Panics
///
/// If it compiles, or is refused otherwise.
fn invalid(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &Options::resolving(flags)) {
        Err(Error::Invalid(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Invalid: {e}", e.class()),
        Ok(_) => panic!("compiled, but is invalid"),
    }
}

#[test]
fn a_whole_aggregate_value_is_rejected_by_default() {
    let bad = derived("AG", &assign("x", MN), WHOLE);
    let fine = derived("AG", &assigns(&[("x.m", "1"), ("x.n", "2")]), WHOLE);
    assert_rejects(&bad, &fine, "assignment-whole-value:reject");
}

#[test]
fn a_whole_array_value_is_rejected_by_default() {
    let bad = derived("AB", &assign("x", "[true, false]"), WHOLE);
    let fine = derived(
        "AB",
        &assigns(&[("x[0]", "true"), ("x[1]", "false")]),
        WHOLE,
    );
    assert_rejects(&bad, &fine, "assignment-whole-value:reject");
}

#[test]
fn the_refusal_names_the_point_and_the_other_reading() {
    let doc = derived("AG", &assign("x", MN), WHOLE);
    let (_, got) = refused(&doc, "");
    for want in [
        "meta-command /Sat/D",
        "gives argument 'x', of an aggregate type /Sat/AG, the whole value",
        "undefined 179",
        "json reads it as JSON",
        "give assignment-whole-value its other resolution, json",
    ] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
}

#[test]
fn json_takes_a_whole_aggregate_value() {
    let doc = derived("AG", &assign("x", MN), WHOLE);
    assert_eq!(packed_with(&doc, JSON), Ok(vec![10, 0x5a, 1, 2]));
}

#[test]
fn json_takes_a_whole_array_value() {
    let doc = derived("AB", &assign("x", "[false, true]"), WHOLE);
    assert_eq!(packed_with(&doc, JSON), Ok(vec![10, 0x5a, 0, 1]));
}

#[test]
fn json_takes_an_array_of_aggregates() {
    let v = "[{&quot;m&quot;: 1, &quot;n&quot;: 2}, \
             {&quot;n&quot;: 4, &quot;m&quot;: 3}]";
    let doc = derived("AA", &assign("x", v), WHOLE);
    assert_eq!(packed_with(&doc, JSON), Ok(vec![10, 0x5a, 1, 2, 3, 4]));
}

#[test]
fn json_needs_every_member() {
    let doc = derived("AG", &assign("x", "{&quot;m&quot;: 1}"), WHOLE);
    let got = invalid(&doc, JSON);
    assert!(got.contains("leaves out member 'n'"), "{got}");
    assert!(got.contains("add 'n'"), "{got}");
}

#[test]
fn json_needs_every_member_of_each_element() {
    let v = "[{&quot;m&quot;: 1, &quot;n&quot;: 2}, {&quot;m&quot;: 3}]";
    let doc = derived("AA", &assign("x", v), WHOLE);
    let got = invalid(&doc, JSON);
    assert!(got.contains("'x'[1]"), "{got}");
    assert!(got.contains("leaves out member 'n'"), "{got}");
}

#[test]
fn json_needs_every_element() {
    let doc = derived("AB", &assign("x", "[true]"), WHOLE);
    let got = invalid(&doc, JSON);
    assert!(got.contains("1 element"), "{got}");
}

#[test]
fn json_refuses_a_member_the_type_has_not() {
    let v = "{&quot;m&quot;: 1, &quot;n&quot;: 2, &quot;o&quot;: 3}";
    let doc = derived("AG", &assign("x", v), WHOLE);
    let got = invalid(&doc, JSON);
    assert!(got.contains("has no member 'o'"), "{got}");
}

#[test]
fn json_refuses_text_that_is_not_json() {
    let doc = derived("AG", &assign("x", "m=1, n=2"), WHOLE);
    let got = invalid(&doc, JSON);
    assert!(got.contains("is not JSON as RFC 8259 defines it"), "{got}");
    assert!(got.contains("assignment-whole-value:json"), "{got}");
}

#[test]
fn json_refuses_a_member_value_outside_its_type() {
    let v = "{&quot;m&quot;: 1, &quot;n&quot;: 300}";
    let doc = derived("AG", &assign("x", v), WHOLE);
    let got = invalid(&doc, JSON);
    assert!(got.contains("member n"), "{got}");
}

#[test]
fn a_multi_dimensional_value_follows_json_dimensions() {
    let v = "[[1, 2, 3], [4, 5, 6]]";
    let doc = derived("M2", &assign("x", v), WHOLE);
    let (_, got) = refused(&doc, "assignment-whole-value:json");
    assert!(got.contains("json-dimensions:reject rejects it"), "{got}");
    assert_eq!(
        packed_with(&doc, "assignment-whole-value:json,json-dimensions:nested"),
        Ok(vec![10, 0x5a, 1, 2, 3, 4, 5, 6])
    );
}

#[test]
fn an_array_sized_when_sent_is_not_yet_supported() {
    let doc = derived("V", &assign("x", "[1, 2]"), WHOLE);
    let (class, got) = refused(&doc, JSON);
    assert_eq!(class, "Unsupported", "{got}");
    assert!(got.contains("isn't yet supported"), "{got}");
    assert!(got.contains("type /Sat/V"), "{got}");
}

#[test]
fn a_program_value_that_contradicts_the_whole_value_is_refused() {
    use tcsxtce_parse::buffer::Buffer;
    use tcsxtce_parse::dynxtce::Form;
    let doc = derived("AG", &assign("x", MN), WHOLE);
    let m = xtce::runtime(&doc, JSON);
    let c = m.meta_command(m.top(), "/Sat/D").unwrap();
    let mut store = m.store();
    m.set_field_text(&mut store, c, "x.n", Form::Engineering, "3")
        .unwrap();
    let mut out = Buffer::with_capacity(32);
    let e = m.pack(c, &store, &mut out).unwrap_err().to_string();
    assert!(e.contains("Mismatch") || e.contains("requires"), "{e}");
}

#[test]
fn part_overrides_lays_the_part_over_the_whole_value() {
    let doc = derived("AG", &assigns(&[("x", MN), ("x.m", "7")]), WHOLE);
    let flags = "assignment-whole-and-part:part-overrides,\
                 assignment-whole-value:json";
    assert_eq!(packed_with(&doc, flags), Ok(vec![10, 0x5a, 7, 2]));
    // The part first, then the whole: the part still holds.
    let doc = derived("AG", &assigns(&[("x.n", "9"), ("x", MN)]), WHOLE);
    assert_eq!(packed_with(&doc, flags), Ok(vec![10, 0x5a, 1, 9]));
}

#[test]
fn part_overrides_lays_an_element_over_an_array() {
    let doc = derived(
        "AA",
        &assigns(&[
            ("x[1].n", "9"),
            (
                "x",
                "[{&quot;m&quot;: 1, &quot;n&quot;: 2}, \
                 {&quot;m&quot;: 3, &quot;n&quot;: 4}]",
            ),
            ("x[0]", "{&quot;m&quot;: 5, &quot;n&quot;: 6}"),
        ]),
        WHOLE,
    );
    let flags = "assignment-whole-and-part:part-overrides,\
                 assignment-whole-value:json";
    // x[0] names an aggregate, a part an argumentValue can't give.
    let (class, got) = refused(&doc, flags);
    assert_eq!(class, "Invalid", "{got}");
    let doc = derived(
        "AA",
        &assigns(&[
            ("x[1].n", "9"),
            (
                "x",
                "[{&quot;m&quot;: 1, &quot;n&quot;: 2}, \
                 {&quot;m&quot;: 3, &quot;n&quot;: 4}]",
            ),
        ]),
        WHOLE,
    );
    assert_eq!(packed_with(&doc, flags), Ok(vec![10, 0x5a, 1, 2, 3, 9]));
}

#[test]
fn part_overrides_still_needs_json_for_the_whole_value() {
    let doc = derived("AG", &assigns(&[("x", MN), ("x.m", "7")]), WHOLE);
    let (_, got) = refused(&doc, "assignment-whole-and-part:part-overrides");
    assert!(
        got.contains("assignment-whole-value:reject rejects it"),
        "{got}"
    );
}

#[test]
fn yamcs_takes_the_whole_value_and_leaves_the_parts_out() {
    let doc = derived("AG", &assigns(&[("x", MN), ("x.m", "7")]), WHOLE);
    let mut r = Resolutions::parse([TCSXTCE_0, JSON]).unwrap();
    r.match_implementations(["assignment-whole-and-part:yamcs"])
        .unwrap();
    let m = Mission::read_from_with(numbered([doc.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pack_d(&m), Ok(vec![10, 0x5a, 1, 2]));
}

#[test]
fn yamcs_still_needs_json_for_the_whole_value() {
    let doc = derived("AG", &assigns(&[("x", MN), ("x.m", "7")]), WHOLE);
    let mut opts = Options::resolving("");
    opts.matching.push("assignment-whole-and-part:yamcs");
    let got = match try_compile_with(&[&doc], &opts) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("compiled without assignment-whole-value:json"),
    };
    assert!(
        got.contains("assignment-whole-value:reject rejects it"),
        "{got}"
    );
}

//! Tests `--resolve-open assignment-whole-and-part` (undefined 173): one
//! ArgumentAssignmentList assigning an argument whole and an element or
//! member of it too. No XTCE document says whether the assignment to the
//! whole or the one to the part holds for the part. `reject`, the
//! default, refuses it; `part-overrides` takes the whole value with each
//! part assigned replacing its piece; `--match-implementation
//! assignment-whole-and-part:yamcs` takes the whole value and leaves the
//! parts out, as Yamcs does. Both of those need the whole value of an
//! aggregate or an array, which an argumentValue can't yet give (XTCE
//! gives such a value's form only for an initialValue), and so are
//! refused as not yet supported.

mod assign;
mod xtce;

use assign::{assigns, derived, WHOLE};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{assert_rejected, try_compile_with, Options};

/// Compiles a document, which must be refused as unsupported.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - The options to compile it with.
///
/// # Returns
///
/// The refusal's text.
///
/// # Panics
///
/// If it compiles, or fails otherwise.
fn refused(text: &str, opts: &Options) -> String {
    match try_compile_with(&[text], opts) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled, but should be refused"),
    }
}

#[test]
fn the_whole_then_a_part_is_rejected() {
    let doc = derived("AG", &assigns(&[("x", "1"), ("x.m", "2")]), WHOLE);
    assert_rejected(&doc, "assignment-whole-and-part:reject");
}

#[test]
fn a_part_then_the_whole_is_rejected() {
    let doc = derived("AB", &assigns(&[("x[1]", "true"), ("x", "1")]), WHOLE);
    assert_rejected(&doc, "assignment-whole-and-part:reject");
}

#[test]
fn the_refusal_names_the_point_and_the_other_readings() {
    let doc = derived("AG", &assigns(&[("x", "1"), ("x.m", "2")]), WHOLE);
    let got = refused(&doc, &Options::current(""));
    for want in [
        "assigns argument 'x' whole and 'x.m'",
        "undefined 173",
        "part-overrides",
        "--match-implementation assignment-whole-and-part:yamcs",
    ] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
}

#[test]
fn part_overrides_is_not_yet_supported() {
    let doc = derived("AG", &assigns(&[("x", "1"), ("x.m", "2")]), WHOLE);
    let got = refused(
        &doc,
        &Options::current("assignment-whole-and-part:part-overrides"),
    );
    assert!(got.contains("isn't yet supported"), "{got}");
    assert!(got.contains("assign the argument by its parts"), "{got}");
}

#[test]
fn yamcs_is_not_yet_supported() {
    let doc = derived("AG", &assigns(&[("x", "1"), ("x.m", "2")]), WHOLE);
    let mut opts = Options::current("");
    opts.matching.push("assignment-whole-and-part:yamcs");
    let got = refused(&doc, &opts);
    assert!(got.contains("as Yamcs does"), "{got}");
    assert!(got.contains("isn't yet supported"), "{got}");
}

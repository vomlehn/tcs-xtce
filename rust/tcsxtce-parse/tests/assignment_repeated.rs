//! Tests `--resolve-open assignment-repeated` (undefined 172): one
//! ArgumentAssignmentList assigning an argument, or an element or member
//! of one, more than once. No XTCE document says whether a list may, nor
//! which value then holds. `reject`, the default, refuses it;
//! `last-wins`, tcs-xtce 0's reading, which its `tcsxtce-0` pin gives,
//! takes the last value given. A derived meta-command's assignment to an
//! argument its base assigns is not this point: the Green Book's Table
//! 4-20 says the derived one's holds (CCSDS 660.1-G-2).

mod assign;
mod xtce;

use assign::{assign, assigns, derived, packed, packed_with, WHOLE};
use xtce::{assert_rejected, compile, Options};

#[test]
fn an_argument_assigned_twice_is_rejected() {
    let doc = derived("U8", &assigns(&[("x", "5"), ("x", "6")]), WHOLE);
    assert_rejected(&doc, "assignment-repeated:reject");
}

#[test]
fn a_member_assigned_twice_is_rejected() {
    let doc = derived(
        "AG",
        &assigns(&[("x.m", "1"), ("x.n", "2"), ("x.m", "3")]),
        WHOLE,
    );
    assert_rejected(&doc, "assignment-repeated:reject");
}

#[test]
fn an_element_assigned_twice_is_rejected() {
    let doc = derived(
        "AB",
        &assigns(&[("x[0]", "true"), ("x[1]", "false"), ("x[0]", "false")]),
        WHOLE,
    );
    assert_rejected(&doc, "assignment-repeated:reject");
}

#[test]
fn the_refusal_names_the_point_and_the_other_reading() {
    let doc = derived("U8", &assigns(&[("x", "5"), ("x", "6")]), WHOLE);
    let got = match xtce::try_compile_with(&[&doc], &Options::current("")) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("compiled, but assigns x twice"),
    };
    for want in ["'x' more than once", "undefined 172", "last-wins"] {
        assert!(got.contains(want), "{got:?} does not say {want:?}");
    }
}

#[test]
fn last_wins_takes_the_last_value_of_an_argument() {
    let doc = derived("U8", &assigns(&[("x", "5"), ("x", "6")]), WHOLE);
    assert_eq!(
        packed_with(&doc, "assignment-repeated:last-wins"),
        Ok(vec![10, 0x5a, 6])
    );
    // tcs-xtce 0's reading, as its pin gives it.
    assert_eq!(packed(&doc), Ok(vec![10, 0x5a, 6]));
}

#[test]
fn last_wins_takes_the_last_value_of_a_part() {
    let doc = derived(
        "AG",
        &assigns(&[("x.m", "1"), ("x.n", "2"), ("x.m", "3")]),
        WHOLE,
    );
    assert_eq!(
        packed_with(&doc, "assignment-repeated:last-wins"),
        Ok(vec![10, 0x5a, 3, 2])
    );
}

#[test]
fn one_value_for_each_argument_is_no_repeat() {
    // Each argument and each part assigned once is not the point.
    let doc = derived("AG", &assigns(&[("x.m", "1"), ("x.n", "2")]), WHOLE);
    compile(&doc);
    let doc = derived("U8", &assign("x", "5"), WHOLE);
    compile(&doc);
}

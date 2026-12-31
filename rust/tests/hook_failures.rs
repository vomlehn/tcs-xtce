//! Tests of custom algorithms whose functions report that they can't
//! answer: each failure is an error naming the algorithm, in generated
//! Rust and in the run-time codec alike, never a silent false, level or
//! checksum. The Makefile generates the Rust of
//! `tests/mission/hook-failures.xtce` under `validity-effect:no-alarm`
//! and, for a value an algorithm reads as withheld,
//! `validity-effect:withhold`.
//!
//! Every function here answers from C, the packet's first byte: Present
//! can't answer for 0xFA, Valid for 0xFF (and says false for 0xF8),
//! Context for 0xF9, Level gives no level for 0xFE and level 6, no level,
//! for 0xFD, and Sum can't compute the checksum when the packet's first
//! byte is 0xFC. Otherwise Present and Valid hold, Context holds for 1,
//! and Level gives 2, a warning. WValid, which says whether container
//! R's array W is valid, is given Valid's function, of R's first byte,
//! K.

#[path = "mission/hook_failures.rs"]
mod hf;

#[path = "mission/hook_failures_withhold.rs"]
mod withhold;

mod support;

use tcsxtce::packet::{
    self as pk, AlarmLevel, Alarms, Derived, Packet, PacketError,
};
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{
    self, Algorithm, Datum, Inputs, Resolutions, RunError,
};

/// C for which Present can't answer.
const NO_PRESENT: u8 = 0xFA;
/// C for which Valid can't answer.
const NO_VALID: u8 = 0xFF;
/// C for which Valid says false.
const INVALID: u8 = 0xF8;
/// C for which Context can't answer.
const NO_CONTEXT: u8 = 0xF9;
/// C for which Level gives no level.
const NO_LEVEL: u8 = 0xFE;
/// C for which Level gives 6, which is no level.
const LEVEL_SIX: u8 = 0xFD;
/// The first byte for which Sum can't compute the checksum.
const NO_SUM: u8 = 0xFC;

/// The readings both layers share; the alarm context has no DefaultAlarm,
/// so context-none-active is given tcs-xtce 0's reading (incomplete 42),
/// as mk/hook-failures.mk gives it.
const BASE: &str = "custom-alarm-level:hook-level,algorithm-names:share,\
                    trigger-update:every-sample,context-none-active:normal";

/// Present: whether Q is there.
///
/// # Arguments
///
/// * `c` - C.
///
/// # Returns
///
/// True, or `None` for [`NO_PRESENT`].
fn present(c: u8) -> Option<bool> {
    (c != NO_PRESENT).then_some(true)
}

/// Valid: whether V and A are valid; given K, WValid, whether W is.
///
/// # Arguments
///
/// * `c` - C.
///
/// # Returns
///
/// False for [`INVALID`], `None` for [`NO_VALID`], and otherwise true.
fn valid(c: u8) -> Option<bool> {
    match c {
        NO_VALID => None,
        INVALID => Some(false),
        _ => Some(true),
    }
}

/// Context: whether A's context alarm applies.
///
/// # Arguments
///
/// * `c` - C.
///
/// # Returns
///
/// Whether C is 1, or `None` for [`NO_CONTEXT`].
fn context(c: u8) -> Option<bool> {
    (c != NO_CONTEXT).then_some(c == 1)
}

/// Level: L's alarm level.
///
/// # Arguments
///
/// * `c` - C.
///
/// # Returns
///
/// `None` for [`NO_LEVEL`], 6 for [`LEVEL_SIX`], and otherwise 2.
fn level(c: u8) -> Option<u8> {
    match c {
        NO_LEVEL => None,
        LEVEL_SIX => Some(6),
        _ => Some(2),
    }
}

/// Sum: the low byte of the sum of the bytes covered.
///
/// # Arguments
///
/// * `d`     - The packet's bytes.
/// * `start` - The first bit covered.
/// * `end`   - The bit after the last.
///
/// # Returns
///
/// The sum, or `None` when the packet's first byte is [`NO_SUM`].
fn sum(d: &[u8], start: usize, end: usize) -> Option<u64> {
    if d.first() == Some(&NO_SUM) {
        return None;
    }
    Some(
        d[start / 8..end / 8]
            .iter()
            .map(|&b| u64::from(b))
            .sum::<u64>()
            & 0xff,
    )
}

/// Gives an output's float.
///
/// # Arguments
///
/// * `d` - The output.
///
/// # Returns
///
/// The float, or `None` when the output is absent.
///
/// # Panics
///
/// If the output is neither.
fn number(d: Derived<'_>) -> Option<f64> {
    match d {
        Derived::Absent => None,
        Derived::Float(f) => Some(f),
        other => panic!("{other:?} is not a float"),
    }
}

/// Sets the functions of both generated modules' algorithms but Unset,
/// once for the test program.
fn set_hooks() {
    hf::hooks::PRESENT.set(|i| present(i.c)).ok();
    hf::hooks::VALID.set(|i| valid(i.c)).ok();
    hf::hooks::CONTEXT.set(|i| context(i.c)).ok();
    hf::hooks::LEVEL.set(|i| level(i.c)).ok();
    hf::hooks::SUM.set(sum).ok();
    hf::hooks::W_VALID.set(|i| valid(i.c)).ok();
    withhold::hooks::PRESENT.set(|i| present(i.c)).ok();
    withhold::hooks::VALID.set(|i| valid(i.c)).ok();
    withhold::hooks::CONTEXT.set(|i| context(i.c)).ok();
    withhold::hooks::LEVEL.set(|i| level(i.c)).ok();
    withhold::hooks::SUM.set(sum).ok();
    withhold::hooks::W_VALID.set(|i| valid(i.c)).ok();
}

/// Gives a packet's bytes: C, Q 0, V 3, A 9, L 0, U 0 and the checksum,
/// encoded with C 1, then C set to `c`.
///
/// # Arguments
///
/// * `c` - C.
///
/// # Returns
///
/// The bytes, whose checksum is then right only for C 1.
fn bytes(c: u8) -> Vec<u8> {
    set_hooks();
    let mut b = hf::P {
        c: 1,
        q: Some(0),
        v: 3,
        a: 9,
        ..hf::P::default()
    }
    .to_bytes()
    .unwrap();
    b[0] = c;
    b
}

/// Gives a packet's bytes with a right checksum.
///
/// # Arguments
///
/// * `c` - C, which must not stop Present or Sum.
///
/// # Returns
///
/// The bytes.
fn packet(c: u8) -> Vec<u8> {
    set_hooks();
    hf::P {
        c,
        q: Some(0),
        v: 3,
        a: 9,
        ..hf::P::default()
    }
    .to_bytes()
    .unwrap()
}

/// Gives the levels the generated Rust's `alarms` gives a packet, and
/// what it returns.
///
/// # Arguments
///
/// * `c` - C.
///
/// # Returns
///
/// The levels of A, L and U, in order, and the result.
fn generated_levels(c: u8) -> (Vec<Option<AlarmLevel>>, pk::Result<()>) {
    let p = hf::P::decode(&packet(c)).unwrap();
    let mut out = Alarms::<{ hf::P::ALARMS }>::new();
    let got = p.alarms(&mut out);
    (out.as_slice().iter().map(|a| a.level).collect(), got)
}

#[test]
fn the_generated_rust_judges_every_value_when_each_function_answers() {
    let (levels, got) = generated_levels(1);
    assert_eq!(got, Ok(()));
    // A warning outside 0 to 5 in Context; L's level 2; U's Unset, whose
    // function isn't set, gives level 0, normal.
    assert_eq!(
        levels,
        [
            Some(AlarmLevel::Warning),
            Some(AlarmLevel::Warning),
            Some(AlarmLevel::Normal),
        ]
    );
    let p = hf::P::decode(&packet(1)).unwrap();
    let v: Vec<_> = p
        .validity()
        .unwrap()
        .as_slice()
        .iter()
        .map(|v| v.valid)
        .collect();
    assert_eq!(v, [Some(true), Some(true)]);
}

#[test]
fn a_criterion_that_fails_stops_the_generated_decoding_and_encoding() {
    set_hooks();
    let want = Err(PacketError::CriterionFailed {
        algorithm: "Present",
    });
    assert_eq!(hf::P::decode(&bytes(NO_PRESENT)).map(|_| ()), want);
    let p = hf::P {
        c: NO_PRESENT,
        q: Some(0),
        ..hf::P::default()
    };
    assert_eq!(p.to_bytes().map(|_| ()), want);
}

#[test]
fn a_validity_criterion_that_fails_is_an_error_of_the_generated_rust() {
    let p = hf::P::decode(&packet(NO_VALID)).unwrap();
    let want = PacketError::CriterionFailed { algorithm: "Valid" };
    assert_eq!(p.validity().map(|_| ()), Err(want.clone()));
    // A's own condition can't be evaluated: it has no level, and the
    // others are still judged.
    let (levels, got) = generated_levels(NO_VALID);
    assert_eq!(got, Err(want));
    assert_eq!(
        levels,
        [None, Some(AlarmLevel::Warning), Some(AlarmLevel::Normal)]
    );
    // Without withholding, the algorithm doesn't read the condition.
    assert!(p.algorithms().is_ok());
}

#[test]
fn an_alarm_context_criterion_that_fails_is_an_error_of_the_generated_rust() {
    let (levels, got) = generated_levels(NO_CONTEXT);
    assert_eq!(
        got,
        Err(PacketError::CriterionFailed {
            algorithm: "Context"
        })
    );
    assert_eq!(
        levels,
        [None, Some(AlarmLevel::Warning), Some(AlarmLevel::Normal)]
    );
    // monitor fails as alarms does.
    let p = hf::P::decode(&packet(NO_CONTEXT)).unwrap();
    let mut m = hf::AlarmMonitor::default();
    let mut out = Alarms::<{ hf::P::ALARMS }>::new();
    assert_eq!(p.monitor(&mut m, 0.0, &mut out), got);
}

#[test]
fn a_custom_alarm_that_fails_is_an_error_of_the_generated_rust() {
    let (levels, got) = generated_levels(NO_LEVEL);
    assert_eq!(
        got,
        Err(PacketError::AlarmFailed {
            field: "l",
            algorithm: "Level"
        })
    );
    assert_eq!(
        levels,
        [Some(AlarmLevel::Normal), None, Some(AlarmLevel::Normal)]
    );
    let (levels, got) = generated_levels(LEVEL_SIX);
    assert_eq!(
        got,
        Err(PacketError::AlarmLevel {
            field: "l",
            algorithm: "Level",
            level: 6
        })
    );
    assert_eq!(
        levels,
        [Some(AlarmLevel::Normal), None, Some(AlarmLevel::Normal)]
    );
}

#[test]
fn a_custom_checksum_that_fails_is_an_error_of_the_generated_rust() {
    let want = Err(PacketError::ChecksumFailed {
        field: "S",
        algorithm: "Sum",
    });
    assert_eq!(hf::P::decode(&bytes(NO_SUM)).map(|_| ()), want);
    set_hooks();
    let p = hf::P {
        c: NO_SUM,
        q: Some(0),
        ..hf::P::default()
    };
    assert_eq!(p.to_bytes().map(|_| ()), want);
}

#[test]
fn a_withholding_criterion_that_fails_is_an_error_of_the_algorithms() {
    // Under validity-effect:withhold, Plus reads V as absent when its
    // condition doesn't hold, and can't run when it can't be evaluated.
    let d = |c: u8| {
        let p = withhold::P::decode(&packet(c)).unwrap();
        p.algorithms().map(|o| number(o.as_slice()[0].value))
    };
    assert_eq!(d(1), Ok(Some(4.0)));
    assert_eq!(d(INVALID), Ok(None));
    assert_eq!(
        d(NO_VALID),
        Err(PacketError::CriterionFailed { algorithm: "Valid" })
    );
    // A's alarm reads A itself as it is, which its own condition mutes:
    // the alarm gives no level when it doesn't hold or can't be
    // evaluated.
    let a = |c: u8| {
        let p = withhold::P::decode(&packet(c)).unwrap();
        let mut out = Alarms::<{ withhold::P::ALARMS }>::new();
        let got = p.alarms(&mut out);
        (out.as_slice()[0].level, got)
    };
    assert_eq!(a(1), (Some(AlarmLevel::Warning), Ok(())));
    assert_eq!(a(INVALID), (None, Ok(())));
    assert_eq!(
        a(NO_VALID),
        (
            None,
            Err(PacketError::CriterionFailed { algorithm: "Valid" })
        )
    );
}

/// Gives the bytes of a packet of container R: K, then W 9 and 3, a
/// warning and normal while W is valid.
///
/// # Arguments
///
/// * `k` - K.
///
/// # Returns
///
/// The bytes.
fn r_packet(k: u8) -> Vec<u8> {
    hf::R { k, w_: vec![9, 3] }.to_bytes().unwrap()
}

#[test]
fn a_withheld_arrays_own_alarm_lists_each_element_in_generated_rust() {
    // Under validity-effect:withhold, W's alarm reads W itself as it is,
    // not as withheld: when W's condition doesn't hold, or can't be
    // evaluated, each element is still listed, with no level.
    set_hooks();
    let a = |k: u8| {
        let p = withhold::R::decode(&r_packet(k)).unwrap();
        let mut out = Alarms::<{ withhold::R::ALARMS }>::new();
        let got = p.alarms(&mut out);
        let levels: Vec<_> = out.as_slice().iter().map(|a| a.level).collect();
        (levels, got)
    };
    assert_eq!(
        a(1),
        (
            vec![Some(AlarmLevel::Warning), Some(AlarmLevel::Normal)],
            Ok(())
        )
    );
    assert_eq!(a(INVALID), (vec![None, None], Ok(())));
    assert_eq!(
        a(NO_VALID),
        (
            vec![None, None],
            Err(PacketError::CriterionFailed {
                algorithm: "WValid"
            })
        )
    );
}

/// Reads the mission into the run-time codec, with the functions of its
/// algorithms but Unset set.
///
/// # Arguments
///
/// * `flags` - The readings besides [`BASE`].
///
/// # Returns
///
/// The mission.
fn mission(flags: &str) -> dynxtce::Mission {
    let path = support::top().join("tests/mission/hook-failures.xtce");
    let text = std::fs::read_to_string(&path).unwrap();
    let r = Resolutions::parse([BASE, flags]).unwrap();
    let mut m =
        dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
            .unwrap();
    let c = |i: &Inputs<'_>| match i.named("c") {
        Some(Datum::Int(c)) => c as u8,
        other => panic!("C is {other:?}"),
    };
    let all = [
        ("Present", Algorithm::criterion(move |i| present(c(i)))),
        ("Valid", Algorithm::criterion(move |i| valid(c(i)))),
        ("WValid", Algorithm::criterion(move |i| valid(c(i)))),
        ("Context", Algorithm::criterion(move |i| context(c(i)))),
        ("Level", Algorithm::alarm(move |i| level(c(i)))),
        ("Sum", Algorithm::checksum(sum)),
    ];
    for (name, f) in all {
        m.set_algorithm(name, f).unwrap();
    }
    m
}

/// Says what the run-time codec gave: the kind of its error, and the
/// error's text, or `ok`.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `got` - What it gave.
///
/// # Returns
///
/// The kind, or `ok`, and the text.
fn said(m: &dynxtce::Mission, got: Result<(), RunError>) -> (String, String) {
    match got {
        Ok(()) => ("ok".into(), String::new()),
        Err(e @ RunError::Packet(_)) => {
            let RunError::Packet(p) = &e else {
                unreachable!()
            };
            (p.kind().to_string(), m.describe(&e))
        }
        Err(e) => panic!("{e:?}"),
    }
}

/// Unpacks a packet in the run-time codec and gives its alarms' levels.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `c` - C.
///
/// # Returns
///
/// The levels of A, L and U, in order, and what [`said`] says of the
/// result.
fn codec_levels(
    m: &dynxtce::Mission,
    c: u8,
) -> (Vec<Option<AlarmLevel>>, (String, String)) {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &packet(c), &mut scratch).unwrap();
    let mut levels = Vec::new();
    let got = m.alarms(&scratch, |_, _, l| levels.push(l));
    (levels, said(m, got))
}

#[test]
fn the_run_time_codec_judges_every_value_when_each_function_answers() {
    let m = mission("validity-effect:no-alarm");
    let (levels, (kind, _)) = codec_levels(&m, 1);
    assert_eq!(kind, "ok");
    assert_eq!(
        levels,
        [
            Some(AlarmLevel::Warning),
            Some(AlarmLevel::Warning),
            Some(AlarmLevel::Normal),
        ]
    );
}

#[test]
fn a_criterion_that_fails_stops_the_run_time_unpacking_and_packing() {
    let m = mission("validity-effect:no-alarm");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, &bytes(NO_PRESENT), &mut scratch).map(|_| ());
    let (kind, text) = said(&m, got);
    assert_eq!(kind, "CriterionFailed");
    assert!(text.contains("Present"), "{text}");
    // Packing a C of NO_PRESENT fails as well.
    m.unpack(p, &packet(1), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let c = m.parameter(m.top(), "/Sat/C").unwrap();
    store.set(c, Datum::Int(i128::from(NO_PRESENT))).unwrap();
    let mut out = tcsxtce::Buffer::with_capacity(16);
    let got = m.pack(p, &store, &mut out).map(|_| ());
    let (kind, text) = said(&m, got);
    assert_eq!(kind, "CriterionFailed");
    assert!(text.contains("Present"), "{text}");
}

#[test]
fn a_validity_criterion_that_fails_is_an_error_of_the_run_time_codec() {
    let m = mission("validity-effect:no-alarm");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &packet(NO_VALID), &mut scratch).unwrap();
    let mut valid = Vec::new();
    let got = m.validity(&scratch, |_, v| valid.push(v));
    let (kind, text) = said(&m, got);
    assert_eq!(kind, "CriterionFailed");
    assert!(text.contains("Valid"), "{text}");
    assert_eq!(valid, [None, None]);
    let got = m.judge(&mut scratch);
    assert_eq!(said(&m, got).0, "CriterionFailed");
    let (levels, (kind, text)) = codec_levels(&m, NO_VALID);
    assert_eq!(kind, "CriterionFailed");
    assert!(text.contains("Valid"), "{text}");
    assert_eq!(
        levels,
        [None, Some(AlarmLevel::Warning), Some(AlarmLevel::Normal)]
    );
}

#[test]
fn an_alarm_context_criterion_that_fails_is_an_error_of_the_run_time_codec() {
    let m = mission("validity-effect:no-alarm");
    let (levels, (kind, text)) = codec_levels(&m, NO_CONTEXT);
    assert_eq!(kind, "CriterionFailed");
    assert!(text.contains("Context"), "{text}");
    assert_eq!(
        levels,
        [None, Some(AlarmLevel::Warning), Some(AlarmLevel::Normal)]
    );
}

#[test]
fn a_custom_alarm_that_fails_is_an_error_of_the_run_time_codec() {
    let m = mission("validity-effect:no-alarm");
    let (levels, (kind, text)) = codec_levels(&m, NO_LEVEL);
    assert_eq!(kind, "AlarmFailed");
    assert!(text.contains("Level"), "{text}");
    assert_eq!(
        levels,
        [Some(AlarmLevel::Normal), None, Some(AlarmLevel::Normal)]
    );
    let (levels, (kind, text)) = codec_levels(&m, LEVEL_SIX);
    assert_eq!(kind, "AlarmLevel");
    assert!(text.contains("Level") && text.contains('6'), "{text}");
    assert_eq!(
        levels,
        [Some(AlarmLevel::Normal), None, Some(AlarmLevel::Normal)]
    );
}

#[test]
fn a_custom_checksum_that_fails_is_an_error_of_the_run_time_codec() {
    let m = mission("validity-effect:no-alarm");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, &bytes(NO_SUM), &mut scratch).map(|_| ());
    let (kind, text) = said(&m, got);
    assert_eq!(kind, "ChecksumFailed");
    assert!(text.contains("Sum"), "{text}");
    m.unpack(p, &packet(1), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let c = m.parameter(m.top(), "/Sat/C").unwrap();
    store.set(c, Datum::Int(i128::from(NO_SUM))).unwrap();
    let mut out = tcsxtce::Buffer::with_capacity(16);
    let got = m.pack(p, &store, &mut out).map(|_| ());
    let (kind, text) = said(&m, got);
    assert_eq!(kind, "ChecksumFailed");
    assert!(text.contains("Sum"), "{text}");
}

#[test]
fn a_withheld_arrays_own_alarm_lists_each_element_in_the_run_time_codec() {
    // As the generated Rust's does: W[0] and W[1] are listed, with no
    // level, when W's condition doesn't hold or can't be evaluated.
    set_hooks();
    let m = mission("validity-effect:withhold,withheld-input:absent");
    let r = m.container(m.top(), "/Sat/R").unwrap();
    let a = |k: u8| {
        let mut scratch = m.scratch();
        m.unpack(r, &r_packet(k), &mut scratch).unwrap();
        let mut levels = Vec::new();
        let got = m.alarms(&scratch, |_, _, l| levels.push(l));
        let (kind, _) = said(&m, got);
        (levels, kind)
    };
    assert_eq!(
        a(1),
        (
            vec![Some(AlarmLevel::Warning), Some(AlarmLevel::Normal)],
            "ok".into()
        )
    );
    assert_eq!(a(INVALID), (vec![None, None], "ok".into()));
    assert_eq!(a(NO_VALID), (vec![None, None], "CriterionFailed".into()));
}

#[test]
fn a_withholding_criterion_that_fails_is_an_error_of_the_run_time_outputs() {
    let m = mission("validity-effect:withhold,withheld-input:absent");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let d = |c: u8| {
        let mut scratch = m.scratch();
        m.unpack(p, &packet(c), &mut scratch).unwrap();
        let mut out = Vec::new();
        let got = m.derived(&scratch, |_, d| out.push(number(d)));
        (out, said(&m, got))
    };
    let (out, (kind, _)) = d(1);
    assert_eq!((out, kind.as_str()), (vec![Some(4.0)], "ok"));
    let (out, (kind, _)) = d(INVALID);
    assert_eq!((out, kind.as_str()), (vec![None], "ok"));
    let (out, (kind, text)) = d(NO_VALID);
    assert_eq!((out, kind.as_str()), (vec![None], "CriterionFailed"));
    assert!(text.contains("Valid"), "{text}");
    // A's alarm reads A itself as it is, as the generated Rust's does.
    let a = |c: u8| {
        let (levels, (kind, _)) = codec_levels(&m, c);
        (levels[0], kind)
    };
    assert_eq!(a(1), (Some(AlarmLevel::Warning), "ok".into()));
    assert_eq!(a(INVALID), (None, "ok".into()));
    assert_eq!(a(NO_VALID), (None, "CriterionFailed".into()));
}

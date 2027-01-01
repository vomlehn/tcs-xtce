//! Tests of alarms: the patterns the parser compiles to automata, the
//! integer bands it makes of alarm ranges, the alarms it binds to each
//! packet, and the valid ranges of types. Ported from the Python parser's
//! `python/tests/compiler/test_alarms.py`.

mod xtce;

use tcsxtce_parse::compile::types::int_band;
use tcsxtce_parse::model::{
    AlarmContext, AlarmDef, Band, Dfa, Encoding, IntEnc, Num, Order, Term,
    VType,
};
use tcsxtce_parse::regex::compile_pattern;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_invalid, assert_loop, assert_reject_only, assert_rejected,
    assert_unsupported, compile, compile_skipping, compile_with, dim, fixed,
    mission, node, param_refs, resolved, try_compile_with, typed, unsupported,
    Options,
};

/// Runs an automaton over a string, as the runtimes do.
///
/// # Arguments
///
/// * `dfa` - The automaton.
/// * `s`   - The string.
///
/// # Returns
///
/// Whether the whole of it matches.
fn matches(dfa: &Dfa, s: &str) -> bool {
    tcsxtce_parse::packet::dfa_accepts(
        &dfa.starts,
        &dfa.trans,
        &dfa.accept,
        s.as_bytes(),
    )
}

/// The patterns of the Python test, each with strings that Python's `re`
/// (ASCII classes, as Java's are, but for the Greek pattern) matches in
/// full and strings it doesn't. The strings were drawn from the Python
/// test's random strings and a few chosen ones, and `re` decided which
/// match.
const PATTERNS: &[(&str, &[&str], &[&str])] = &[
    (
        "OK",
        &["OK"],
        &[
            "AB1", "aabb", "αa", "aaab", "x", "\nx", "Oα  ", "izαbZ9", "",
        ],
    ),
    (
        "ERR.*",
        &["ERR"],
        &[
            "1..",
            "FAULT",
            "αβω",
            "ab_9 Z",
            "ABCDE1",
            "a  α",
            "αé\nFzdd",
            "é",
            "A0dxLK",
        ],
    ),
    (
        "[A-Z]{2,4}\\d+",
        &["ABCD09", "AB1", "FE9", "IA1", "AI9"],
        &[
            "FAULT", "aab", "fail", "xéy", "0.9", "Rd1IfAA", "REf ", "x\n", "β",
        ],
    ),
    (
        "^a+b?$",
        &["aab", "a", "ab", "aaab", "aa"],
        &[
            "aabb", "faults", "abababab", "a\nx", "a b", "ldz", "", "y ω9u",
            "O9",
        ],
    ),
    (
        "[^x]*x",
        &["a\nx", "abx", "x", "lx", "ffx", "EcFx", "αe Zx", "Eax"],
        &[
            "a", "abcd", "OK\n", "a\tb", "ABCD09", "eé a", "A \nyy", "αaéx ",
            "dZ_é",
        ],
    ),
    (
        "\\w+\\s\\w+",
        &[
            "a b", "a\tb", "ab_9 Z", "a\nx", "FlOO eb", "aO ee", "Rdi K1a",
            "zLi aZA",
        ],
        &[
            "ABCD09", "b", "\né\n", "FaIlEd", "", "Kbβ_", "ceO", "FxIω", "Oc",
        ],
    ),
    (
        ".é.",
        &["xéy", "ué ", "ωéa", "Oéz", " é "],
        &[
            "abx", "ab_9 Z", "ABCD09", "", "αa", "a", "éωO", "OZi α", "αlK_Lx",
        ],
    ),
    (
        "[α-ω]+",
        &["αβω", "ω", "β", "ββ", "α", "ωβ"],
        &[
            "abcd", "a", "abcdab", "a\tb", "FAULT", "9OO", "z ", "éfRd", "y_",
        ],
    ),
    (
        "(ab|cd){1,3}",
        &["ab", "abcdab", "abcd"],
        &[
            "αa", "b", "é", "αβω", "abababab", "α", "9ωZ A", "", "ZRFA.αZ",
        ],
    ),
    (
        "a*?b",
        &["ab", "b", "aaab", "aab"],
        &[
            "AB1",
            "αa",
            "a\nx",
            "faults",
            "fail",
            "é",
            "",
            "é R0alf",
            "é\naO AF",
        ],
    ),
    (
        "[\\d.]+",
        &["0.9", "1..", ".", "1", "9", "0", "99", ".."],
        &[
            "ERR",
            "OK\n",
            "abb\n",
            "\né\n",
            "FAULT",
            "ωaéZadx",
            "a ",
            " x0",
            "AEZ1R",
        ],
    ),
    (
        "",
        &[""],
        &[
            "a b", "é", "aaab", "fail", "1..", "F ic _", "β_", "xFIdia",
            " RRIi",
        ],
    ),
    (
        "(a|b)*abb",
        &["aabb", "babb", "abb"],
        &[
            "aaab", "ABCDE1", "abcd", "a\nx", "é", "bc1", "x 99y ", "ωEcFI9x",
            "zLKyL",
        ],
    ),
];

/// The Python test's pattern whose `(?i)` starts an alternation, with
/// strings as in [`PATTERNS`].
const CASELESS_ALTERNATION: &[(&str, &[&str], &[&str])] = &[(
    "(?i)fault|fail(ed)?",
    &["FaIlEd", "FAULT", "fail"],
    &[
        "a\tb", "aab", "1..", "xéy", "abcdab", "ezαLu", "A", "lωE1FE", "x1",
    ],
)];

/// Checks that patterns compile, and that each matches the strings it
/// should and no others.
///
/// # Arguments
///
/// * `patterns` - Each pattern, with strings it matches and strings it
///                doesn't.
///
/// # Panics
///
/// If a pattern doesn't compile or matches wrongly.
fn check_patterns(patterns: &[(&str, &[&str], &[&str])]) {
    for (p, yes, no) in patterns {
        let dfa =
            compile_pattern(p).unwrap_or_else(|e| panic!("pattern {p:?}: {e}"));
        for s in *yes {
            assert!(matches(&dfa, s), "pattern {p:?} should match {s:?}");
        }
        for s in *no {
            assert!(!matches(&dfa, s), "pattern {p:?} matches {s:?}");
        }
    }
}

#[test]
fn patterns_match_as_python_re_does() {
    check_patterns(PATTERNS);
}

#[test]
fn a_caseless_alternation_matches_as_python_re_does() {
    check_patterns(CASELESS_ALTERNATION);
}

/// Makes the type of an unsigned 8-bit integer.
///
/// # Returns
///
/// The type.
fn u8_type() -> VType {
    let enc = IntEnc {
        bits: 8,
        encoding: "unsigned".into(),
        order: Order::Be,
        lsb: false,
    };
    VType::new("U8", "U8", "int", Encoding::Int(enc))
}

/// Gives a bound as a float, whatever kind of number it is.
///
/// # Arguments
///
/// * `n` - The bound, if there is one.
///
/// # Returns
///
/// It as a float.
fn num(n: &Option<Num>) -> Option<f64> {
    n.as_ref().map(Num::as_f64)
}

/// Makes a band, as the Python's `Band(level, lo, lo_incl, hi, hi_incl,
/// inside)` does.
///
/// # Arguments
///
/// * `level`   - The level.
/// * `lo`      - The lower bound, if any.
/// * `lo_incl` - Whether the lower bound is in the range.
/// * `hi`      - The upper bound, if any.
/// * `hi_incl` - Whether the upper bound is in the range.
/// * `inside`  - Whether a value inside raises the level.
///
/// # Returns
///
/// The band.
fn band(
    level: i64,
    lo: Option<f64>,
    lo_incl: bool,
    hi: Option<f64>,
    hi_incl: bool,
    inside: bool,
) -> Band {
    Band {
        level,
        lo: lo.map(Num::Float),
        lo_incl,
        hi: hi.map(Num::Float),
        hi_incl,
        inside,
    }
}

/// Checks that bands are those wanted, comparing their bounds as numbers,
/// as Python does, whether ints or floats.
///
/// # Arguments
///
/// * `got`  - The bands.
/// * `want` - The bands wanted.
/// * `what` - Which bands they are, for the message.
///
/// # Panics
///
/// If they differ.
fn assert_bands(got: &[Band], want: &[Band], what: &str) {
    let key = |b: &Band| {
        (
            b.level,
            num(&b.lo),
            b.lo_incl,
            num(&b.hi),
            b.hi_incl,
            b.inside,
        )
    };
    let got: Vec<_> = got.iter().map(key).collect();
    let want: Vec<_> = want.iter().map(key).collect();
    assert_eq!(got, want, "{what}");
}

#[test]
fn int_band_bounds() {
    let bounds = |lo: Option<f64>, lo_incl, hi: Option<f64>, hi_incl| {
        let b = int_band(&band(2, lo, lo_incl, hi, hi_incl, false), &u8_type());
        (num(&b.lo), num(&b.hi))
    };
    assert_eq!(
        bounds(Some(9.5), true, Some(20.0), false),
        (Some(10.0), Some(19.0))
    );
    assert_eq!(
        bounds(Some(10.0), false, Some(20.5), true),
        (Some(11.0), Some(20.0))
    );
    // At or beyond the type's limits, a bound is no bound.
    assert_eq!(bounds(Some(-3.0), true, Some(255.0), true), (None, None));
    assert_eq!(bounds(None, true, Some(1e9), true), (None, None));
    // Empty ranges, inside the type or out of it.
    assert_eq!(
        bounds(Some(5.5), true, Some(5.7), true),
        (Some(1.0), Some(0.0))
    );
    assert_eq!(
        bounds(Some(300.0), true, None, true),
        (Some(1.0), Some(0.0))
    );
    assert_eq!(
        bounds(Some(f64::NEG_INFINITY), true, Some(f64::INFINITY), true),
        (None, None)
    );
}

/// Builds telemetry for alarm tests: a U8 parameter A whose type has
/// `alarm`, U8 B, and a packet P of `entries`.
///
/// # Arguments
///
/// * `alarm`   - The XML that follows the encoding in A's type: its alarms.
/// * `entries` - The names of the parameters in P, separated by spaces.
///
/// # Returns
///
/// The XTCE document.
fn alarm_mission(alarm: &str, entries: &str) -> String {
    let refs = param_refs(entries.split_whitespace());
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}</IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="AT"/>
          <Parameter name="B" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{refs}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// A warning range of 10 to 20.
const RANGES: &str = r#"<DefaultAlarm><StaticAlarmRanges>
    <WarningRange minInclusive="10" maxInclusive="20"/>
    </StaticAlarmRanges></DefaultAlarm>"#;

/// A watch range to 5 when B is 1.
const CONTEXT: &str = r#"<ContextAlarmList><ContextAlarm><StaticAlarmRanges>
    <WatchRange maxInclusive="5"/></StaticAlarmRanges>
    <ContextMatch><Comparison parameterRef="B" value="1"/></ContextMatch>
    </ContextAlarm></ContextAlarmList>"#;

#[test]
fn alarms_are_bound() {
    let text = alarm_mission(&format!("{RANGES}{CONTEXT}"), "B A");
    let m = compile(&text);
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.alarms.len(), 1);
    let site = &n.alarms[0];
    let (name, lc, a) = (&site.name, &site.local, &site.alarm);
    assert_eq!((name.as_str(), lc.get(&m.recs).name.as_str()), ("a", "A"));
    assert_eq!((site.pattern.as_str(), site.xtce.as_str()), ("a", "A"));
    assert_eq!((site.rank, site.room), (0, 1));
    // An inclusive bound is in alarm, as the Element Description's
    // example (4.3.2.3.7.2.1) has it: the normal values are 11 to 19.
    let d = a.default.as_ref().expect("a default alarm");
    assert_bands(
        &d.bands,
        &[band(2, Some(11.0), true, Some(19.0), true, false)],
        "default",
    );
    assert_eq!(a.contexts.len(), 1);
    let (ctx, cd) = &a.contexts[0];
    let AlarmContext::Bound(terms) = ctx else {
        panic!("context not bound: {ctx:?}");
    };
    let Term::Criterion(c) = &terms[0] else {
        panic!("not a comparison: {:?}", terms[0]);
    };
    assert_eq!(c.get(&m.recs).text, "/Sat/B == 1");
    assert_bands(
        &cd.bands,
        &[band(1, None, true, Some(4.0), true, false)],
        "context",
    );
    // As Yamcs reads it, an inclusive bound is normal.
    let opts = Options::matching("alarm-bounds:yamcs");
    let m = compile_with(&[&text], &opts);
    let n = m.nodes[0].get(&m.recs);
    let a = &n.alarms[0].alarm;
    assert_bands(
        &a.default.as_ref().expect("a default alarm").bands,
        &[band(2, Some(10.0), true, Some(20.0), true, false)],
        "yamcs default",
    );
    assert_bands(
        &a.contexts[0].1.bands,
        &[band(1, None, true, Some(5.0), true, false)],
        "yamcs context",
    );
}

/// Gives the bands of A's default alarm, compiled with `--resolve-open`
/// choices.
///
/// # Arguments
///
/// * `alarm`   - The XML that follows the encoding in A's type.
/// * `resolve` - The choices, as `--resolve-open` takes them.
///
/// # Returns
///
/// The bands.
fn default_bands(alarm: &str, resolve: &'static str) -> Vec<Band> {
    let text = alarm_mission(alarm, "A");
    let opts = Options::resolving(resolve);
    let m = compile_with(&[&text], &opts);
    let n = m.nodes[0].get(&m.recs);
    let a = &n.alarms[0].alarm;
    a.default.as_ref().expect("a default alarm").bands.clone()
}

/// Ranges below 10 at watch, a normal one from 50 to 60, and from 200 at
/// severe, all inside.
const MULTI: &str = r#"<DefaultAlarm><AlarmMultiRanges>
    <Range maxExclusive="10" level="watch" rangeForm="inside"/>
    <Range minInclusive="50" maxInclusive="60" level="normal"
      rangeForm="inside"/>
    <Range minInclusive="200" level="severe" rangeForm="inside"/>
    </AlarmMultiRanges></DefaultAlarm>"#;

#[test]
fn values_in_no_multi_range_are_not_normal() {
    // The schema: "Ranges within the value spectrum non-specified are
    // non-normal" (XTCE 1.3 schema, line 5837) (undefined 43). 10 to 50 and 60
    // to 200 are in no range, so at watch; a range at normal covers its values.
    // A's type is an integer, so each band's bounds are whole numbers.
    let bands = default_bands(MULTI, "");
    let ranges = &bands[..3];
    let gaps = &bands[3..];
    assert_eq!(ranges.len(), 3);
    assert_bands(
        gaps,
        &[
            band(1, Some(10.0), true, Some(49.0), true, true),
            band(1, Some(61.0), true, Some(199.0), true, true),
        ],
        "gaps",
    );
    // multi-range-outside chooses their level.
    let bands = default_bands(MULTI, "multi-range-outside:critical");
    assert!(bands[3..].iter().all(|b| b.level == 4), "{bands:?}");
    // normal, as the schema's picture of the inside form draws the values
    // beyond its ranges ("+normal", XTCE 1.3 schema, line 6162).
    let bands = default_bands(MULTI, "multi-range-outside:normal");
    assert!(bands[3..].iter().all(|b| b.level == 0), "{bands:?}");
    assert_eq!(alarm_resolved(MULTI, "multi-range-outside:normal"), Ok(()));
}

#[test]
fn an_outside_multi_range_covers_what_is_outside_it() {
    // A range outside 20 to 30 covers all but 21 to 29 (its normal
    // values, its inclusive bounds being in alarm), which is in no range.
    let alarm = r#"<DefaultAlarm><AlarmMultiRanges>
        <Range minInclusive="20" maxInclusive="30" level="warning"
          rangeForm="outside"/>
        </AlarmMultiRanges></DefaultAlarm>"#;
    let bands = default_bands(alarm, "");
    assert_bands(
        &bands[1..],
        &[band(1, Some(21.0), true, Some(29.0), true, true)],
        "gap",
    );
    // multi-range-inside:normal-inside makes them normal (ambiguous 26):
    // no band raises them.
    let bands = default_bands(alarm, "multi-range-inside:normal-inside");
    assert_eq!(bands.len(), 1, "{bands:?}");
}

#[test]
fn change_alarms_are_monitored() {
    let change = r#"<DefaultAlarm minViolations="3"><ChangeAlarmRanges
        changeType="changePerSample" changeBasis="percentageChange"
        spanOfInterestInSamples="4">
        <WarningRange maxInclusive="3"/></ChangeAlarmRanges>
        </DefaultAlarm>"#;
    let m = compile(&alarm_mission(change, "A A"));
    let w = &m.monitored;
    assert_eq!(w.len(), 1);
    assert_eq!(
        (w[0].key.as_str(), w[0].ident.as_str(), w[0].history),
        ("/Sat/A", "a", 4)
    );
    assert_eq!(w[0].elements, 0);
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.alarms.len(), 2);
    let (a1, a2) = (&n.alarms[0].alarm, &n.alarms[1].alarm);
    let d = a1.default.as_ref().expect("a default alarm");
    let c = d.change.as_ref().expect("change ranges");
    assert_eq!((c.per_second, c.percent, c.samples), (false, true, 4));
    assert_eq!(d.min_violations, 3);
    assert!(a1.stateful() && a2.stateful());
    // Stateless alarms need no state.
    assert!(compile(&alarm_mission(RANGES, "A")).monitored.is_empty());
}

#[test]
fn change_alarms_over_seconds_are_refused() {
    // A change per second over a span in seconds is incomplete 30's
    // reject; one per sample waits for a time tcs-xtce doesn't implement.
    // Either drops only that alarm under --skip-unsupported.
    let change = r#"<DefaultAlarm><ChangeAlarmRanges
        spanOfInterestInSeconds="10"><WarningRange maxInclusive="3"/>
        </ChangeAlarmRanges></DefaultAlarm>"#;
    assert_alarm_dropped(
        change,
        "alarm of A: type /Sat/AT: its ChangeAlarmRanges of a change per \
         second has a spanOfInterestInSeconds other than 0",
    );
    let per_sample = change.replace(
        "<ChangeAlarmRanges",
        r#"<ChangeAlarmRanges changeType="changePerSample""#,
    );
    assert_alarm_dropped(
        &per_sample,
        "alarm of A: type /Sat/AT: ChangeAlarmRanges of a change per \
         sample with a spanOfInterestInSeconds",
    );
}

#[test]
fn change_rate_span_rejects_a_change_per_second() {
    // A change per second waits for spanOfInterestInSamples under the
    // schema and ignores it under the Element Description (contradictory
    // 71), given or not; a change per sample is read alike.
    let change = |attrs: &str| {
        format!(
            r#"<DefaultAlarm><ChangeAlarmRanges {attrs}><WarningRange
            maxInclusive="3"/></ChangeAlarmRanges></DefaultAlarm>"#
        )
    };
    for bad in [
        "",
        r#"changeType="changePerSecond""#,
        r#"spanOfInterestInSamples="1""#,
    ] {
        assert_alarm_rejected(&change(bad), "change-rate-span:reject");
    }
    let fine = change(r#"changeType="changePerSample""#);
    assert_eq!(alarm_resolved(&fine, "change-rate-span:reject"), Ok(()));
    let m = compile_with(
        &[&alarm_mission(&change(""), "A")],
        &Options::resolving("change-rate-span:samples"),
    );
    let n = m.nodes[0].get(&m.recs);
    let d = n.alarms[0].alarm.default.as_ref().expect("a default alarm");
    let c = d.change.as_ref().expect("change ranges");
    assert_eq!((c.per_second, c.samples), (true, 1));
    // Under samples, a span above 1 is refused: the schema takes a time
    // based change over spanOfInterestInSeconds, and nothing takes one
    // over several samples. A span of 1 is taken, as is a per sample
    // change of 4 samples.
    let why = alarm_resolved(
        &change(r#"spanOfInterestInSamples="4""#),
        "change-rate-span:samples",
    )
    .unwrap_err();
    assert!(why.contains("spanOfInterestInSamples of 4"), "{why}");
    assert!(why.contains("(contradictory 71)"), "{why}");
    for fine in [
        r#"spanOfInterestInSamples="1""#,
        r#"changeType="changePerSample" spanOfInterestInSamples="4""#,
    ] {
        assert_eq!(
            alarm_resolved(
                &change(fine),
                "change-rate-span:samples,change-sample-span:total"
            ),
            Ok(()),
            "{fine}"
        );
    }
}

/// Gives a mission whose packet P holds T, a relative time with a
/// ChangePerSecondAlarmRanges, encoded as given.
///
/// # Arguments
///
/// * `encoding` - T's encoding, inside its Encoding element.
///
/// # Returns
///
/// The XTCE document.
fn time_alarm_mission(encoding: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <RelativeTimeParameterType name="TT"><Encoding>{encoding}
          </Encoding><DefaultAlarm><ChangePerSecondAlarmRanges>
          <WarningRange maxInclusive="3"/></ChangePerSecondAlarmRanges>
          </DefaultAlarm></RelativeTimeParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="T" parameterTypeRef="TT"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="T"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn change_per_second_alarms_on_a_time_held_as_bytes_are_monitored() {
    // Transform algorithms give the bytes' seconds.
    let bytes = r#"<BinaryDataEncoding><SizeInBits><FixedValue>32
        </FixedValue></SizeInBits>
        <FromBinaryTransformAlgorithm name="Secs"/>
        <ToBinaryTransformAlgorithm name="Bytes"/></BinaryDataEncoding>"#;
    let m = compile(&time_alarm_mission(bytes));
    assert_eq!(m.monitored.len(), 1);
    let n = m.nodes[0].get(&m.recs);
    let d = n.alarms[0].alarm.default.as_ref().expect("a default alarm");
    let c = d.change.as_ref().expect("change ranges");
    assert_eq!((c.per_second, c.percent, c.samples), (true, false, 1));
}

#[test]
fn change_per_second_alarms_on_a_time_without_seconds_are_refused() {
    let raw = r#"<BinaryDataEncoding><SizeInBits><FixedValue>32
        </FixedValue></SizeInBits></BinaryDataEncoding>"#;
    let e = unsupported(&time_alarm_mission(raw));
    assert!(e.contains("give its BinaryDataEncoding transform"), "{e}");
    let text = r#"<StringDataEncoding><SizeInBits><Fixed><FixedValue>32
        </FixedValue></Fixed></SizeInBits></StringDataEncoding>"#;
    let e = unsupported(&time_alarm_mission(text));
    assert!(e.contains("(undefined 19)"), "{e}");
    assert_reject_only(&e, "change-rate-text");
}

/// What says an alarm of A's condition tests B, which isn't in the
/// packet (undefined 168).
const B_OUTSIDE: &str = "alarm of A: the condition tests parameter B \
                         (/Sat/B), which is not decoded before it in \
                         this packet";

/// What says a custom alarm of A reads B, which isn't in the packet: an
/// algorithm's input, not a condition's comparison, so not undefined 168.
const INPUT_OUTSIDE: &str =
    "alarm of A: criterion on /Sat/B, which is not decoded before it";

/// Checks that an alarm of A that reads B, which isn't in a packet of A
/// alone, is refused, and that skipping drops that alarm alone and
/// reports it, the packet keeping A.
///
/// # Arguments
///
/// * `alarm` - The XML of A's type's alarm.
/// * `why`   - What the refusal and the report say.
fn assert_alarm_dropped(alarm: &str, why: &str) {
    let text = alarm_mission(alarm, "A");
    let e = unsupported(&text);
    assert!(e.contains(why), "{why}: {e}");
    let m = compile_skipping(&text);
    let n = m.nodes[0].get(&m.recs);
    assert!(n.alarms.is_empty(), "{why}: {:?}", n.alarms);
    assert_eq!(n.fields.len(), 1, "{why}: A is still decoded");
    assert_eq!(m.skipped.len(), 1, "{why}: {:?}", m.skipped);
    assert!(m.skipped[0].contains(why), "{why}: {:?}", m.skipped);
}

#[test]
fn alarm_conditions_that_cannot_be_evaluated_are_refused() {
    let alarm = r#"<DefaultAlarm><AlarmConditions><WarningAlarm>
        <Comparison parameterRef="B" value="1"/></WarningAlarm>
        </AlarmConditions></DefaultAlarm>"#;
    assert_alarm_dropped(alarm, B_OUTSIDE);
    assert_not_yet_supported(&unsupported(&alarm_mission(alarm, "A")));
}

#[test]
fn custom_alarms_that_cannot_be_evaluated_are_refused() {
    let alarm = r#"<DefaultAlarm><CustomAlarm><InputAlgorithm name="Level">
        <InputSet><InputParameterInstanceRef parameterRef="B"/></InputSet>
        </InputAlgorithm></CustomAlarm></DefaultAlarm>"#;
    assert_alarm_dropped(alarm, INPUT_OUTSIDE);
}

/// A change alarm, warning when the value grows by more than 3 a sample.
const CHANGE: &str = r#"<DefaultAlarm><ChangeAlarmRanges
    changeType="changePerSample"><WarningRange maxInclusive="3"/>
    </ChangeAlarmRanges></DefaultAlarm>"#;

/// Builds a mission whose packet P holds Arr, an array of two values of
/// type AT, with an alarm.
///
/// # Arguments
///
/// * `alarm` - The XML of AT's alarm.
///
/// # Returns
///
/// The document.
fn array_alarm_mission(alarm: &str) -> String {
    let dims = dim(&fixed(0), &fixed(1));
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}</IntegerParameterType>
          <ArrayParameterType name="ArrT" arrayTypeRef="AT">
            <DimensionList>{dims}</DimensionList></ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="Arr" parameterTypeRef="ArrT"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="Arr"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn change_alarms_on_arrays_are_refused() {
    let text = array_alarm_mission(CHANGE);
    let why = "alarm of Arr[]: change ranges on an array";
    let e = unsupported(&text);
    assert!(e.contains(why), "{e}");
    let m = compile_skipping(&text);
    let n = m.nodes[0].get(&m.recs);
    assert!(n.alarms.is_empty(), "{:?}", n.alarms);
    assert_eq!(n.fields.len(), 1, "Arr is still decoded");
    assert_eq!(m.skipped.len(), 1, "{:?}", m.skipped);
    assert!(m.skipped[0].contains(why), "{:?}", m.skipped);
    // Without change ranges, each element has its own alarm.
    let m = compile(&array_alarm_mission(RANGES));
    assert_eq!(m.nodes[0].get(&m.recs).alarms.len(), 1);
}

#[test]
fn alarms_in_a_loop_of_types_fail_whatever_the_options() {
    let types = format!(
        r#"<IntegerParameterType name="T" baseType="T2">{RANGES}
           </IntegerParameterType>
           <IntegerParameterType name="T2" baseType="T"/>"#
    );
    assert_loop(&typed(&types, "T"), "its baseType chain is a loop");
}

#[test]
fn alarms_on_unknown_labels_fail_whatever_the_options() {
    let types = r#"<EnumeratedParameterType name="E">
        <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
        <Enumeration value="0" label="OFF"/></EnumerationList>
        <DefaultAlarm><EnumerationAlarmList>
        <EnumerationAlarm alarmLevel="warning" enumerationLabel="ON"/>
        </EnumerationAlarmList></DefaultAlarm></EnumeratedParameterType>"#;
    assert_invalid(
        &typed(types, "E"),
        "has an alarm on 'ON', which is not one of its labels",
    );
}

/// Builds a mission whose packet P holds S, a string of 4 bytes whose
/// alarm is a warning when it matches a pattern.
///
/// # Arguments
///
/// * `pattern` - The pattern, as XML text.
///
/// # Returns
///
/// The document.
fn pattern_mission(pattern: &str) -> String {
    typed(
        &format!(
            r#"<StringParameterType name="ST"><StringDataEncoding>
                 <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
                 </SizeInBits></StringDataEncoding>
               <DefaultAlarm><StringAlarmList><StringAlarm
                 alarmLevel="warning" matchPattern="{pattern}"/>
               </StringAlarmList></DefaultAlarm></StringParameterType>"#
        ),
        "ST",
    )
}

#[test]
fn patterns_with_bad_syntax_fail_whatever_the_options() {
    assert_invalid(&pattern_mission("(ab"), "matchPattern '(ab'");
}

#[test]
fn patterns_using_what_is_not_supported_are_refused() {
    let text = pattern_mission(r"(a)\1");
    let why = "it has a backreference, but XTCE doesn't say which";
    let e = unsupported(&text);
    assert!(e.contains(why), "{e}");
    let m = compile_skipping(&text);
    let n = m.nodes[0].get(&m.recs);
    assert!(n.alarms.is_empty(), "{:?}", n.alarms);
    assert_eq!(n.fields.len(), 1, "X is still decoded");
    assert_eq!(m.skipped.len(), 1, "{:?}", m.skipped);
    assert!(m.skipped[0].contains(why), "{:?}", m.skipped);
}

#[test]
fn errors_in_alarm_criteria_are_refused() {
    let context = |cmp: &str| {
        format!(
            r#"{RANGES}<ContextAlarmList><ContextAlarm><StaticAlarmRanges>
            <WatchRange maxInclusive="5"/></StaticAlarmRanges>
            <ContextMatch>{cmp}</ContextMatch>
            </ContextAlarm></ContextAlarmList>"#
        )
    };
    let condition = r#"<DefaultAlarm><AlarmConditions><WarningAlarm>
        <Comparison parameterRef="Nope" value="1"/></WarningAlarm>
        </AlarmConditions></DefaultAlarm>"#;
    // Each, and whether it is an issue, which fails whatever the options:
    // a parameterRef that names nothing is unsupported instead, as no
    // validation rule requires the parameter to exist.
    let cases = [
        (
            context(r#"<Comparison parameterRef="Nope" value="1"/>"#),
            "unresolved parameter reference 'Nope'",
            false,
        ),
        (
            context(r#"<Comparison parameterRef="B" value="high"/>"#),
            "'high'",
            true,
        ),
        (
            condition.to_string(),
            "unresolved parameter reference 'Nope'",
            false,
        ),
    ];
    for (alarm, why, issue) in cases {
        let text = alarm_mission(&alarm, "A B");
        if issue {
            assert_invalid(&text, why);
        } else {
            assert_unsupported(&text, why);
        }
    }
}

#[test]
fn a_validity_condition_naming_nothing_is_unsupported() {
    let text = validity_mission("A B").replace(
        r#"<Comparison parameterRef="B" value="1"/>"#,
        r#"<Comparison parameterRef="Nope" value="1"/>"#,
    );
    assert_unsupported(&text, "unresolved parameter reference 'Nope'");
}

/// What says an alarm context of A tests B, which isn't in the packet
/// (undefined 168).
const OUTSIDE: &str = "alarm of A: context 1: the condition tests \
                       parameter B (/Sat/B), which is not decoded before \
                       it in this packet";

/// Checks that a refusal of a condition on a parameter the packet
/// doesn't carry says that the document is valid, and that reading the
/// parameter's last recorded value, as the Green Book does, is not yet
/// supported, with no `--resolve-open` point (undefined 168).
///
/// # Arguments
///
/// * `got` - The refusal.
fn assert_not_yet_supported(got: &str) {
    for part in [
        "not yet supported",
        "the document is valid",
        "CCSDS 660.1-G-2, 3.4.4",
        "last recorded value",
        "(undefined 168;",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    assert!(!got.contains("--resolve-open"), "{got}");
}

#[test]
fn alarm_contexts_that_cannot_be_evaluated_are_refused() {
    let e = unsupported(&alarm_mission(&format!("{RANGES}{CONTEXT}"), "A"));
    assert!(e.contains(OUTSIDE), "{e}");
    assert_not_yet_supported(&e);
}

#[test]
fn skipping_drops_alarm_contexts_that_cannot_be_evaluated() {
    let text = alarm_mission(&format!("{RANGES}{CONTEXT}"), "A");
    let m = compile_skipping(&text);
    let n = m.nodes[0].get(&m.recs);
    // The alarm keeps its default; only the context is dropped.
    assert_eq!(n.alarms.len(), 1);
    let a = &n.alarms[0].alarm;
    assert!(a.default.is_some() && a.contexts.is_empty());
    assert_eq!(n.dropped.len(), 1);
    assert_eq!(m.skipped.len(), 1, "{:?}", m.skipped);
    assert!(m.skipped[0].contains(OUTSIDE), "{:?}", m.skipped);
}

/// Builds a mission whose parameter A is valid only when B is 1, and a
/// packet P of some of its parameters.
///
/// # Arguments
///
/// * `entries` - The names of P's parameters, in order.
///
/// # Returns
///
/// The document.
fn validity_mission(entries: &str) -> String {
    let refs = param_refs(entries.split_whitespace());
    validity_containers(&format!(
        r#"<SequenceContainer name="P"><EntryList>{refs}</EntryList>
          </SequenceContainer>"#
    ))
}

/// Builds a mission whose parameter A is valid only when B is 1.
///
/// # Arguments
///
/// * `containers` - The XML inside its ContainerSet.
///
/// # Returns
///
/// The document.
fn validity_containers(containers: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"><ParameterProperties>
            <ValidityCondition><Comparison parameterRef="B" value="1"/>
            </ValidityCondition></ParameterProperties></Parameter>
          <Parameter name="B" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>{containers}</ContainerSet>"#
        ),
        "",
    )
}

/// Containers in which A only has a value that D's inheritance fixes.
const FIXED_A: &str = r#"
    <SequenceContainer name="Base" abstract="true"><EntryList>
      <ParameterRefEntry parameterRef="A"/>
      <ParameterRefEntry parameterRef="B"/></EntryList>
    </SequenceContainer>
    <SequenceContainer name="D"><EntryList/>
      <BaseContainer containerRef="Base"><RestrictionCriteria>
        <Comparison parameterRef="A" value="3"/>
      </RestrictionCriteria></BaseContainer></SequenceContainer>"#;

/// Containers in which A is only inside P's repeated Rec.
const INNER_A: &str = r#"
    <SequenceContainer name="Rec" abstract="true"><EntryList>
      <ParameterRefEntry parameterRef="A"/>
      <ParameterRefEntry parameterRef="B"/></EntryList>
    </SequenceContainer>
    <SequenceContainer name="P"><EntryList>
      <ContainerRefEntry containerRef="Rec"><RepeatEntry><Count>
        <FixedValue>2</FixedValue></Count></RepeatEntry>
      </ContainerRefEntry></EntryList></SequenceContainer>"#;

#[test]
fn validity_conditions_on_values_not_listed_are_refused() {
    let cases = [
        (
            FIXED_A,
            "validity condition of A: a value the packet only fixes",
        ),
        (INNER_A, "validity condition of A: inside"),
    ];
    for (containers, why) in cases {
        let e = unsupported(&validity_containers(containers));
        assert!(e.contains(why), "{why}: {e}");
    }
}

#[test]
fn skipping_drops_validity_conditions_on_values_not_listed() {
    let cases = [
        (FIXED_A, "D", "a value the packet only fixes"),
        (INNER_A, "P", "an aggregate or array"),
    ];
    for (containers, packet, why) in cases {
        let m = compile_skipping(&validity_containers(containers));
        let n = node(&m, packet);
        assert!(n.validity.is_empty(), "{why}: {:?}", n.validity);
        assert_eq!(n.dropped.len(), 1, "{why}: {:?}", n.dropped);
        assert_eq!(m.skipped.len(), 1, "{why}: {:?}", m.skipped);
        assert!(m.skipped[0].contains(why), "{why}: {:?}", m.skipped);
    }
}

#[test]
fn validity_conditions_are_bound() {
    // B may come after A: the condition is evaluated once the packet is
    // decoded.
    let m = compile(&validity_mission("A B"));
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.validity.len(), 1);
    let (name, lc, terms) = &n.validity[0];
    assert_eq!(name, "a");
    assert_eq!(lc.get(&m.recs).key, "/Sat/A");
    assert_eq!(terms.len(), 1);
    let Term::Criterion(c) = &terms[0] else {
        panic!("a comparison: {:?}", terms[0])
    };
    assert_eq!(c.get(&m.recs).local.get(&m.recs).key, "/Sat/B");
    assert!(n.dropped.is_empty(), "{:?}", n.dropped);
}

#[test]
fn validity_conditions_that_cannot_be_evaluated_are_refused() {
    // B isn't in the packet, so A's validity can't be told from it.
    let e = unsupported(&validity_mission("A"));
    assert!(
        e.contains(
            "validity condition of A: the condition tests parameter \
                    B (/Sat/B), which is not decoded before it"
        ),
        "{e}"
    );
    assert_not_yet_supported(&e);
}

#[test]
fn skipping_drops_validity_conditions_that_cannot_be_evaluated() {
    let m = compile_skipping(&validity_mission("A"));
    let n = m.nodes[0].get(&m.recs);
    assert!(n.validity.is_empty(), "{:?}", n.validity);
    assert_eq!(n.dropped.len(), 1);
    assert_eq!(m.skipped.len(), 1, "{:?}", m.skipped);
    assert!(
        m.skipped[0].contains("validity condition of A")
            && m.skipped[0].contains("/Sat/B"),
        "{:?}",
        m.skipped
    );
}

#[test]
fn valid_ranges_are_bands() {
    let m = compile(&mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="I" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>
          <ValidRange minInclusive="2" maxInclusive="300"/>
          </IntegerParameterType>
          <FloatParameterType name="F">
          <FloatDataEncoding sizeInBits="32"/>
          <ValidRange minExclusive="-1.5" maxInclusive="2.5"/>
          </FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="A" parameterTypeRef="I"/>
          <Parameter name="B" parameterTypeRef="F"/></ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="A"/>
          <ParameterRefEntry parameterRef="B"/></EntryList>
        </SequenceContainer></ContainerSet>"#,
        "",
    ));
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.fields.len(), 2);
    let vtype = |i: usize| {
        n.fields[i]
            .1
            .get(&m.recs)
            .vtype
            .clone()
            .expect("a field's type")
    };
    // 300 is beyond what the field holds, so the top is no bound.
    assert_bands(
        &vtype(0).valid,
        &[band(0, Some(2.0), true, None, true, true)],
        "A",
    );
    assert_bands(
        &vtype(1).valid,
        &[band(0, Some(-1.5), false, Some(2.5), true, true)],
        "B",
    );
}

/// Builds a mission whose packet P holds B, then St, an aggregate whose
/// member X has an alarm, and Recs, an array of aggregates, each holding
/// Id and Gain, of the same type as X, in three dimensions: two rows
/// numbered from 1, each a grid of two by three. (An aggregate can't hold
/// the grid: XTCE's MemberType allows no array types.)
///
/// # Arguments
///
/// * `alarm` - The XML of X's and the gains' type's alarm.
///
/// # Returns
///
/// The document.
fn member_alarm_mission(alarm: &str) -> String {
    let rows = format!(
        "{}{}{}",
        dim(&fixed(1), &fixed(2)),
        dim(&fixed(0), &fixed(1)),
        dim(&fixed(0), &fixed(2))
    );
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{alarm}</IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <AggregateParameterType name="ST"><MemberList>
            <Member name="X" typeRef="AT"/><Member name="Y" typeRef="U8"/>
          </MemberList></AggregateParameterType>
          <AggregateParameterType name="RecT"><MemberList>
            <Member name="Id" typeRef="U8"/>
            <Member name="Gain" typeRef="AT"/>
          </MemberList></AggregateParameterType>
          <ArrayParameterType name="RecsT" arrayTypeRef="RecT">
            <DimensionList>{rows}</DimensionList></ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="St" parameterTypeRef="ST"/>
          <Parameter name="Recs" parameterTypeRef="RecsT"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="B"/>
            <ParameterRefEntry parameterRef="St"/>
            <ParameterRefEntry parameterRef="Recs"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn members_and_elements_have_alarms_of_their_own() {
    let m = compile(&member_alarm_mission(&format!("{RANGES}{CONTEXT}")));
    let n = m.nodes[0].get(&m.recs);
    let sites: Vec<_> = n
        .alarms
        .iter()
        .map(|s| (s.pattern.as_str(), s.xtce.as_str(), s.rank, s.room))
        .collect();
    assert_eq!(
        sites,
        [
            ("st.x", "St.X", 0, 1),
            ("recs[][][].gain", "Recs[][][].Gain", 3, 12),
        ]
    );
    // A context on another parameter stays.
    assert!(n.alarms.iter().all(|s| s.alarm.contexts.len() == 1));
}

#[test]
fn change_alarms_on_members_are_monitored_but_not_on_elements() {
    let text = member_alarm_mission(CHANGE);
    let why = "alarm of Recs[][][].Gain: change ranges on an array";
    let e = unsupported(&text);
    assert!(e.contains(why), "{e}");
    let m = compile_skipping(&text);
    let n = m.nodes[0].get(&m.recs);
    assert_eq!(n.alarms.len(), 1, "{:?}", n.alarms);
    assert_eq!(n.alarms[0].xtce, "St.X");
    assert_eq!(m.skipped.len(), 1, "{:?}", m.skipped);
    let w = &m.monitored;
    assert_eq!(w.len(), 1, "{w:?}");
    assert_eq!((w[0].history, w[0].elements), (1, 0));
    // Without change ranges, each element keeps its own state.
    let sticky = r#"<DefaultAlarm minViolations="2"><StaticAlarmRanges>
        <WarningRange maxInclusive="5"/></StaticAlarmRanges>
        </DefaultAlarm>"#;
    let m = compile(&member_alarm_mission(sticky));
    let w: Vec<_> = m.monitored.iter().map(|w| w.elements).collect();
    assert_eq!(w, [0, 12]);
}

/// Builds the alarms of each kind that read a value.
///
/// # Arguments
///
/// * `r` - The value's reference.
///
/// # Returns
///
/// A context, AlarmConditions and a CustomAlarm, each reading it.
fn alarms_reading(r: &str) -> [String; 3] {
    [
        format!(
            r#"<ContextAlarmList><ContextAlarm><StaticAlarmRanges>
        <WatchRange maxInclusive="5"/></StaticAlarmRanges>
        <ContextMatch><Comparison parameterRef="{r}" value="1"/>
        </ContextMatch></ContextAlarm></ContextAlarmList>"#
        ),
        format!(
            r#"<DefaultAlarm><AlarmConditions><WarningAlarm>
        <Comparison parameterRef="{r}" value="1"/></WarningAlarm>
        </AlarmConditions></DefaultAlarm>"#
        ),
        format!(
            r#"<DefaultAlarm><CustomAlarm><InputAlgorithm name="Level">
        <InputSet><InputParameterInstanceRef parameterRef="{r}"/>
        </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>"#
        ),
    ]
}

#[test]
fn alarms_may_read_one_member_of_their_own_parameter() {
    // St.Y names one value, for St.X and for every gain.
    for alarm in alarms_reading("St.Y") {
        let m = compile(&member_alarm_mission(&alarm));
        let n = m.nodes[0].get(&m.recs);
        assert_eq!(n.alarms.len(), 2, "{alarm}");
    }
}

#[test]
fn alarms_reading_their_own_array_by_index_are_refused() {
    // For a gain, Recs[1][0][0].Id means nothing relative to the gain's
    // own record; for St.X it is one value.
    // Undefined 82, whose only resolution is reject.
    let why = "reads an element of Recs's array that the value is in";
    for alarm in alarms_reading("Recs[1][0][0].Id") {
        let text = member_alarm_mission(&alarm);
        let e = unsupported(&text);
        assert!(e.contains(why), "{e}");
        assert!(e.contains("alarm-own-array:reject rejects it"), "{e}");
        assert!(e.contains("alarm of Recs[][][].Gain"), "{e}");
        let m = compile_skipping(&text);
        let n = m.nodes[0].get(&m.recs);
        assert!(n.alarms.iter().any(|s| s.xtce == "St.X"), "{alarm}");
    }
}

#[test]
fn alarms_in_more_than_8_dimensions_are_refused() {
    let dims = (0..9)
        .map(|_| dim(&fixed(0), &fixed(0)))
        .collect::<String>();
    let text = mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="AT" signed="false">
          <IntegerDataEncoding sizeInBits="8"/>{RANGES}
          </IntegerParameterType>
          <ArrayParameterType name="ArrT" arrayTypeRef="AT">
            <DimensionList>{dims}</DimensionList></ArrayParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="Arr" parameterTypeRef="ArrT"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="Arr"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    );
    let e = unsupported(&text);
    assert!(e.contains("in arrays of more than 8 dimensions"), "{e}");
}

/// The alarm of A, with `alarm` as its default alarm, read with
/// `--resolve-open resolve`.
///
/// # Arguments
///
/// * `alarm`   - The DefaultAlarm element.
/// * `resolve` - The resolutions, as `--resolve-open` takes them.
///
/// # Returns
///
/// The default alarm's definition.
fn default_alarm(alarm: &str, resolve: &'static str) -> AlarmDef {
    let text = alarm_mission(alarm, "A");
    let m = compile_with(&[&text], &Options::resolving(resolve));
    let n = m.nodes[0].get(&m.recs);
    n.alarms[0].alarm.default.clone().expect("a default alarm")
}

#[test]
fn min_conformance_defaults_to_one_or_to_min_violations() {
    // The XTCE 1.3 schema's default is 1; its annotation says
    // minViolations (contradictory 26). Given, it is what it says.
    let alarm = |attrs: &str| {
        format!(
            r#"<DefaultAlarm minViolations="3"{attrs}><StaticAlarmRanges>
            <WarningRange minInclusive="0" maxInclusive="10"/>
            </StaticAlarmRanges></DefaultAlarm>"#
        )
    };
    let bare = alarm("");
    assert_eq!(default_alarm(&bare, "").min_conformance, 1);
    let by = default_alarm(&bare, "min-conformance:min-violations");
    assert_eq!(by.min_conformance, 3);
    let given = alarm(r#" minConformance="2""#);
    let by = default_alarm(&given, "min-conformance:min-violations");
    assert_eq!(by.min_conformance, 2);
}

#[test]
fn ranges_that_dont_nest_are_taken_as_they_are() {
    // The 1.2 and 1.3 schemas' documentation says static ranges nest,
    // which can't make a document invalid; each level's range stands as
    // written (undefined 45). The option that refused them is gone.
    let c = r#"minInclusive="0" maxInclusive="100""#;
    let w = r#"minInclusive="10" maxInclusive="90""#;
    for form in [r#" rangeForm="outside""#, r#" rangeForm="inside""#] {
        let text = alarm_mission(
            &format!(
                r#"<DefaultAlarm><StaticAlarmRanges{form}>
                <WarningRange {c}/><CriticalRange {w}/>
                </StaticAlarmRanges></DefaultAlarm>"#
            ),
            "A",
        );
        try_compile_with(&[&text], &Options::current(""))
            .map_err(|e| e.render(Spelling::CommandLine))
            .unwrap();
    }
    let e =
        tcsxtce_parse::resolve::Resolutions::parse(["alarm-nesting:reject"])
            .unwrap_err();
    assert!(e.to_string().contains("no issue 'alarm-nesting'"), "{e}");
}

#[test]
fn a_disabled_context_cuts_the_rest_short_when_reached_on_request() {
    // Whether a disabled context alarm disables the alarm only when it is
    // chosen, or whenever it is reached, is ambiguous (ambiguous 14).
    let list = r#"<ContextAlarmList>
      <ContextAlarm><StaticAlarmRanges>
        <WatchRange maxInclusive="5"/></StaticAlarmRanges>
        <ContextMatch><Comparison parameterRef="B" value="1"/></ContextMatch>
      </ContextAlarm>
      <ContextAlarm disabled="true">
        <ContextMatch><Comparison parameterRef="B" value="2"/></ContextMatch>
      </ContextAlarm>
      <ContextAlarm><StaticAlarmRanges>
        <WatchRange maxInclusive="7"/></StaticAlarmRanges>
        <ContextMatch><Comparison parameterRef="B" value="3"/></ContextMatch>
      </ContextAlarm></ContextAlarmList>"#;
    let text = alarm_mission(&format!("{RANGES}{list}"), "B A");
    // When chosen: three contexts, and the default's warning band.
    let m = compile(&text);
    let a = &m.nodes[0].get(&m.recs).alarms[0].alarm;
    assert_eq!(a.contexts.len(), 3);
    assert!(a.contexts[1].1.bands.is_empty());
    assert_eq!(a.default.as_ref().expect("a default").bands.len(), 1);
    // When reached: the first context, then nothing.
    let opts = Options::resolving("alarm-disabled:reached");
    let m = compile_with(&[&text], &opts);
    let a = &m.nodes[0].get(&m.recs).alarms[0].alarm;
    assert_eq!(a.contexts.len(), 1);
    assert!(a.default.as_ref().expect("a default").bands.is_empty());
}

/// Compiles an alarm on A with `--resolve-open` values.
///
/// # Arguments
///
/// * `alarm`   - A's type's alarms.
/// * `resolve` - The `--resolve-open` values.
///
/// # Returns
///
/// Nothing, or the error's text.
fn alarm_resolved(alarm: &str, resolve: &'static str) -> Result<(), String> {
    resolved(&alarm_mission(alarm, "B A"), resolve)
}

/// Asserts that an issue's `reject` rejects an alarm, naming the issue.
///
/// # Arguments
///
/// * `alarm`  - A's type's alarms.
/// * `reject` - The issue's `reject`, as `issue:reject`.
fn assert_alarm_rejected(alarm: &str, reject: &'static str) {
    assert_rejected(&alarm_mission(alarm, "B A"), reject);
}

#[test]
fn alarm_ranges_without_a_range_form_are_taken() {
    // No rangeForm is the schema's default, outside (contradictory 33):
    // taken by this version's defaults, with no --resolve-open option,
    // where they used to refuse it.
    let current = |alarm: &str| {
        try_compile_with(
            &[alarm_mission(alarm, "B A").as_str()],
            &Options::current(""),
        )
        .map(|_| ())
        .map_err(|e| e.render(Spelling::CommandLine))
    };
    assert_eq!(current(RANGES), Ok(()));
    let form = |f: &str| RANGES.replace("<StaticAlarmRanges>", f);
    let outside = form(r#"<StaticAlarmRanges rangeForm="outside">"#);
    let inside = form(r#"<StaticAlarmRanges rangeForm="inside">"#);
    assert_eq!(current(&outside), Ok(()));
    assert_eq!(current(&inside), Ok(()));
    // An AlarmMultiRanges range without one is outside too, and reaches
    // another point, what lies between its bounds (ambiguous 26).
    let multi = r#"<DefaultAlarm><AlarmMultiRanges>
        <Range minInclusive="20" maxInclusive="30" level="warning"/>
        </AlarmMultiRanges></DefaultAlarm>"#;
    let got = current(multi).unwrap_err();
    assert!(got.contains("of the outside form"), "{got}");
    assert!(got.contains("multi-range-inside:reject"), "{got}");
}

#[test]
fn reject_rejects_a_missing_min_conformance_only_where_it_matters() {
    // Without minConformance the schema says 1, its annotation
    // minViolations (contradictory 26): alike when that is 1.
    let alarm = |attrs: &str| {
        RANGES.replace("<DefaultAlarm>", &format!("<DefaultAlarm {attrs}>"))
    };
    assert_alarm_rejected(
        &alarm(r#"minViolations="3""#),
        "min-conformance:reject",
    );
    for fine in [r#"minViolations="3" minConformance="2""#, ""] {
        assert_eq!(
            alarm_resolved(&alarm(fine), "min-conformance:reject"),
            Ok(()),
            "{fine}"
        );
    }
}

#[test]
fn reject_rejects_values_in_no_multi_range_only_if_reachable() {
    // Values in no range are at a level XTCE doesn't give (undefined
    // 43): MULTI leaves 10 to 49 in none.
    assert_alarm_rejected(MULTI, "multi-range-outside:reject");
    // Ranges that cover all an 8-bit unsigned integer holds leave none
    // it can reach, though the number line goes on beyond them.
    let all = r#"<DefaultAlarm><AlarmMultiRanges>
        <Range maxExclusive="10" level="watch" rangeForm="inside"/>
        <Range minInclusive="10" level="normal" rangeForm="inside"/>
        </AlarmMultiRanges></DefaultAlarm>"#;
    assert_eq!(alarm_resolved(all, "multi-range-outside:reject"), Ok(()));
    let reaching =
        all.replace(r#"minInclusive="10" level"#, r#"minInclusive="11" level"#);
    assert_alarm_rejected(&reaching, "multi-range-outside:reject");
}

/// A range outside 20 to 30 at warning, its inclusive bounds in alarm,
/// and an inside range from `lo` to `hi` at normal.
///
/// # Arguments
///
/// * `lo` - The inside range's minInclusive.
/// * `hi` - The inside range's maxInclusive.
///
/// # Returns
///
/// The DefaultAlarm.
fn outside_and_normal(lo: u32, hi: u32) -> String {
    format!(
        r#"<DefaultAlarm><AlarmMultiRanges>
        <Range minInclusive="20" maxInclusive="30" level="warning"
          rangeForm="outside"/>
        <Range minInclusive="{lo}" maxInclusive="{hi}" level="normal"
          rangeForm="inside"/>
        </AlarmMultiRanges></DefaultAlarm>"#
    )
}

#[test]
fn reject_rejects_an_outside_multi_range_middle_only_if_reachable() {
    // 21 to 29, between an outside range's bounds, is normal as the
    // schema draws the outside form, or in no range (ambiguous 26).
    let middle = outside_and_normal(100, 110);
    assert_alarm_rejected(&middle, "multi-range-inside:reject");
    // The refusal names multi-range-inside, not multi-range-outside, even
    // when both refuse.
    let both = "multi-range-inside:reject,multi-range-outside:reject";
    let got = alarm_resolved(&middle, both).unwrap_err();
    assert!(
        got.contains("multi-range-inside:reject rejects it"),
        "{got}"
    );
    assert!(got.contains("(ambiguous 26)"), "{got}");
    assert!(!got.contains("multi-range-outside"), "{got}");
    // Read as in no range, multi-range-outside's own refusal is left.
    let got = alarm_resolved(
        &middle,
        "multi-range-inside:unspecified-inside,multi-range-outside:reject",
    )
    .unwrap_err();
    assert!(
        got.contains("multi-range-outside:reject rejects it"),
        "{got}"
    );
    // Read as normal, nothing is in no range.
    let normal = "multi-range-inside:normal-inside,multi-range-outside:reject";
    assert_eq!(alarm_resolved(&middle, normal), Ok(()));
    // A range at normal over the middle's integers leaves none to read;
    // one that misses 29 doesn't.
    let covered = outside_and_normal(21, 29);
    assert_eq!(alarm_resolved(&covered, both), Ok(()));
    assert_alarm_rejected(
        &outside_and_normal(21, 28),
        "multi-range-inside:reject",
    );
    // A middle that holds no integer, between bounds in alarm at 20 and
    // 21, is refused by neither.
    let narrow = r#"<DefaultAlarm><AlarmMultiRanges>
        <Range minInclusive="20" maxInclusive="21" level="warning"
          rangeForm="outside"/>
        </AlarmMultiRanges></DefaultAlarm>"#;
    assert_eq!(alarm_resolved(narrow, both), Ok(()));
    // Values in no range but in no outside range's middle are left to
    // multi-range-outside.
    assert_eq!(alarm_resolved(MULTI, "multi-range-inside:reject"), Ok(()));
    let got = alarm_resolved(MULTI, both).unwrap_err();
    assert!(
        got.contains("multi-range-outside:reject rejects it"),
        "{got}"
    );
}

#[test]
fn reject_rejects_a_disabled_context_only_if_something_follows() {
    // A disabled context alarm, then another or a default, is read two
    // ways (ambiguous 14); last, and with no default, both leave no
    // alarm.
    let ctx = |n: u32, disabled: bool| {
        format!(
            r#"<ContextAlarm{}><StaticAlarmRanges rangeForm="inside">
            <WatchRange maxInclusive="5"/></StaticAlarmRanges>
            <ContextMatch><Comparison parameterRef="B" value="{n}"/>
            </ContextMatch></ContextAlarm>"#,
            if disabled { r#" disabled="true""# } else { "" }
        )
    };
    let list = |a: String, b: String| {
        format!("<ContextAlarmList>{a}{b}</ContextAlarmList>")
    };
    assert_alarm_rejected(
        &list(ctx(1, true), ctx(2, false)),
        "alarm-disabled:reject",
    );
    assert_alarm_rejected(
        &format!("{RANGES}{}", list(ctx(1, false), ctx(2, true))),
        "alarm-disabled:reject",
    );
    assert_eq!(
        alarm_resolved(
            &list(ctx(1, false), ctx(2, true)),
            "alarm-disabled:reject"
        ),
        Ok(())
    );
}

//! Tests what a false ValidityCondition does to what its value feeds
//! (undefined 119, `--resolve-open validity-effect` and
//! `--resolve-open withheld-input`), on
//! `tests/mission/validity-withhold.xtce`: in the run-time codec, the
//! generated Rust, C and Python, and the refusals of the readings' reject.
//! The Makefile generates the Rust under four readings; the C and Python
//! are generated here. cpp/tests/dyn_test.c and
//! python/tests/test_dynxtce.py run the codec's C and Python bridges on
//! the same mission.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust under `validity-effect:no-alarm`.
#[path = "mission/validity_withhold_no_alarm.rs"]
mod no_alarm;

/// The mission's Rust under `validity-effect:withhold` and
/// `withheld-input:absent`.
#[path = "mission/validity_withhold_absent.rs"]
mod absent;

/// The mission's Rust under `validity-effect:withhold` and
/// `withheld-input:skip`.
#[path = "mission/validity_withhold_skip.rs"]
mod skip;

/// The mission's Rust under `validity-effect:withhold-calibration` and
/// `withheld-input:absent`.
#[path = "mission/validity_withhold_calibration.rs"]
mod calibration;

use support::top;
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{AlarmLevel, Alarms, Derived, Packet};
use tcsxtce_parse::dynxtce::{self, Algorithm, Datum, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings every use of the mission gives for the other points it
/// meets, which these tests don't look at.
const BASE: &str = "calibrated-rounding:half-up,\
                    context-alarms:first-active,custom-alarm-level:hook-level,\
                    trigger-update:every-sample";

/// The packets tried: M, X, Y, Z and W, a byte each. In the first M is
/// 0, so X's ValidityCondition doesn't hold; in the second M is 1, so it
/// does.
const PACKETS: [[u8; 5]; 2] = [[0, 1, 9, 7, 3], [1, 1, 9, 7, 3]];

/// What every reading gives the second packet, whose X is valid: X and Z
/// valid, Y critical in X's context, W calibrated by ten, Sum X + 1 and
/// Saw, from [`seen`], X times 100.
const VALID: &str = "x=true z=true y=critical w=30 sum=2 saw=100";

/// Each reading tried, with what it gives the first packet, whose X is
/// invalid, as [`row`] writes it.
const READINGS: [(&str, &str); 4] = [
    // X is used as though valid, by everything but its own alarm.
    (
        "validity-effect:no-alarm",
        "x=false z=true y=critical w=30 sum=2 saw=100",
    ),
    // X is absent to Z's ValidityCondition, so Z's validity is unknown;
    // to Y's alarm context, so Y takes its default alarm; and to the
    // algorithms, so Sum has no value and Seen is given no x. W's context
    // calibrator still sees it.
    (
        "validity-effect:withhold,withheld-input:absent",
        "x=false z=none y=warning w=30 sum=absent saw=-1",
    ),
    // As above, but the algorithms that read X don't run.
    (
        "validity-effect:withhold,withheld-input:skip",
        "x=false z=none y=warning w=30 sum=absent saw=absent",
    ),
    // As the first withhold, and W's context calibrator doesn't see X
    // either, so W takes its default calibrator.
    (
        "validity-effect:withhold-calibration,withheld-input:absent",
        "x=false z=none y=warning w=3 sum=absent saw=-1",
    ),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/validity-withhold.xtce"))
        .unwrap()
}

/// Gives the options of some readings, after [`BASE`].
///
/// # Arguments
///
/// * `flags` - The readings, as `--resolve-open` gives them.
///
/// # Returns
///
/// The options, with this version's defaults for the rest.
fn options(flags: &'static str) -> Options {
    Options {
        resolve: vec![BASE, flags],
        current: true,
        ..Options::default()
    }
}

/// Takes a part out of a document: the text from the first `from`
/// through the next `to` after it.
///
/// # Arguments
///
/// * `text` - The document.
/// * `from` - Where the part starts.
/// * `to`   - What ends it.
///
/// # Returns
///
/// The document without the part.
fn cut(text: &str, from: &str, to: &str) -> String {
    let a = text.find(from).unwrap_or_else(|| panic!("no {from}"));
    let b = a + text[a..].find(to).unwrap_or_else(|| panic!("no {to}"));
    format!("{}{}", &text[..a], &text[b + to.len()..])
}

/// Writes what one packet gives in the form the tests compare.
///
/// # Arguments
///
/// * `x`   - X's validity: `true`, `false` or `none`.
/// * `z`   - Z's validity, likewise.
/// * `y`   - Y's alarm level, lower case.
/// * `w`   - W's value.
/// * `sum` - Sum's value, or `None` when it has none.
/// * `saw` - Saw's value, or `None` when it has none.
///
/// # Returns
///
/// The text.
fn row(
    x: Option<bool>,
    z: Option<bool>,
    y: &str,
    w: f64,
    sum: Option<f64>,
    saw: Option<f64>,
) -> String {
    let v = |b: Option<bool>| b.map_or("none".to_string(), |b| b.to_string());
    let d = |o: Option<f64>| o.map_or("absent".to_string(), |f| format!("{f}"));
    format!(
        "x={} z={} y={y} w={w} sum={} saw={}",
        v(x),
        v(z),
        d(sum),
        d(saw)
    )
}

/// Seen's function: X times 100, or -1 when it isn't given X.
///
/// # Arguments
///
/// * `x` - X, or `None` when it is absent.
///
/// # Returns
///
/// Saw.
fn seen(x: Option<f64>) -> f64 {
    x.map_or(-1.0, |x| x * 100.0)
}

/// Gives a derived value as a number.
///
/// # Arguments
///
/// * `d` - The value.
///
/// # Returns
///
/// The number, or `None` when it is absent.
fn number(d: Derived<'_>) -> Option<f64> {
    match d {
        Derived::Absent => None,
        Derived::Float(f) => Some(f),
        other => panic!("{other:?} is not a float"),
    }
}

/// Gives X as Seen's function is given it where X is always there.
///
/// # Arguments
///
/// * `x` - X.
///
/// # Returns
///
/// X as a number.
fn given(x: u8) -> Option<f64> {
    Some(f64::from(x))
}

/// Gives X as Seen's function is given it where X may be absent.
///
/// # Arguments
///
/// * `x` - X, or `None` when it is absent.
///
/// # Returns
///
/// X as a number, or `None`.
fn maybe(x: Option<u8>) -> Option<f64> {
    x.map(f64::from)
}

/// Gives what each packet in [`PACKETS`] decodes to in one of the
/// generated Rust modules, as [`row`] writes it, with the function,
/// [`given`] or [`maybe`], that turns the module's input X into a number.
macro_rules! rows {
    ($m:ident, $x:ident) => {{
        /// Seen's function, as the module's hook takes it.
        ///
        /// # Arguments
        ///
        /// * `i`   - Its inputs.
        /// * `out` - Where Saw goes.
        ///
        /// # Returns
        ///
        /// True: it always gives Saw.
        fn hook(i: &$m::hooks::SeenInputs, out: &mut [f64]) -> bool {
            out[0] = seen($x(i.x));
            true
        }
        let _ = $m::hooks::SEEN.set(hook);
        PACKETS
            .iter()
            .map(|data| {
                let p = $m::P::decode(data).unwrap();
                let v = p.validity().unwrap();
                let mut a = Alarms::<{ $m::P::ALARMS }>::new();
                p.alarms(&mut a).unwrap();
                let level: Option<AlarmLevel> = a.as_slice()[0].level;
                let o = p.algorithms().unwrap();
                let o = o.as_slice();
                row(
                    v.as_slice()[0].valid,
                    v.as_slice()[1].valid,
                    &format!("{:?}", level.unwrap()).to_lowercase(),
                    p.w_,
                    number(o[0].value),
                    number(o[1].value),
                )
            })
            .collect::<Vec<String>>()
    }};
}

/// Says what one reading should give each packet in [`PACKETS`].
///
/// # Arguments
///
/// * `first` - What it gives the first, whose X is invalid.
///
/// # Returns
///
/// The rows.
fn want(first: &str) -> Vec<String> {
    vec![first.to_string(), VALID.to_string()]
}

#[test]
fn the_generated_rust_gives_each_reading() {
    assert_eq!(rows!(no_alarm, given), want(READINGS[0].1), "no-alarm");
    assert_eq!(
        rows!(absent, maybe),
        want(READINGS[1].1),
        "withhold, absent"
    );
    assert_eq!(rows!(skip, given), want(READINGS[2].1), "withhold, skip");
    assert_eq!(
        rows!(calibration, maybe),
        want(READINGS[3].1),
        "calibration"
    );
}

#[test]
fn the_run_time_codec_gives_each_reading() {
    for (flags, first) in READINGS {
        let r = Resolutions::parse([BASE, flags]).unwrap();
        let mut m = dynxtce::Mission::read_from_with(
            [("validity-withhold.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        m.set_algorithm(
            "Seen",
            Algorithm::outputs(|i, out| {
                let x = match i.named("x") {
                    Some(Datum::Int(x)) => Some(x as f64),
                    None => None,
                    Some(d) => panic!("{d:?} is not X"),
                };
                out[0] = seen(x);
                true
            }),
        )
        .unwrap();
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let w = m.parameter(m.top(), "/Sat/W").unwrap();
        let got: Vec<String> = PACKETS
            .iter()
            .map(|data| {
                let mut scratch = m.scratch();
                m.unpack(p, data, &mut scratch).unwrap();
                let mut valid = Vec::new();
                m.validity(&scratch, |_, v| valid.push(v)).unwrap();
                let mut level = None;
                m.alarms(&scratch, |_, _, l| level = l).unwrap();
                let mut out = Vec::new();
                m.derived(&scratch, |_, d| out.push(number(d))).unwrap();
                let mut store = m.store();
                store.commit(&scratch).unwrap();
                let Some(Datum::Float(wv)) = store.get(w) else {
                    panic!("W is no float")
                };
                row(
                    valid[0],
                    valid[1],
                    &format!("{:?}", level.unwrap()).to_lowercase(),
                    wv,
                    out[0],
                    out[1],
                )
            })
            .collect();
        assert_eq!(got, want(first), "{flags}");
    }
}

#[test]
fn the_generated_python_gives_each_reading() {
    let script = format!(
        r#"import sat
sat.HOOKS["seen"] = lambda x: [-1.0 if x is None else x * 100.0]
def v(b):
    return "none" if b is None else str(b).lower()
def d(o):
    return "absent" if o is None else "%g" % o
for data in {PACKETS:?}:
    p = sat.P.decode(bytes(data))
    (_, x), (_, z) = p.validity()
    ((_, y),) = p.alarms()
    (_, s), (_, w) = p.algorithms()
    print("x=%s z=%s y=%s w=%g sum=%s saw=%s"
          % (v(x), v(z), y, p.w_, d(s), d(w)))
"#
    );
    for (flags, first) in READINGS {
        let m = compile_with(&[&doc()], &options(flags));
        let code = python::emit(&m, "validity-withhold.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want(first), "{flags}");
    }
}

#[test]
fn the_generated_c_gives_each_reading() {
    let main = r#"
static bool seen(const sat_seen_inputs *in, double *out)
{
	out[0] = HAS_X ? in->x * 100.0 : -1.0;
	return true;
}

static const char *valid(int v)
{
	return v == XTCE_PK_ABSENT ? "none" : v ? "true" : "false";
}

static void number(char *buf, const xtce_pk_output *o)
{
	if (o->present)
		snprintf(buf, 16, "%g", o->value);
	else
		snprintf(buf, 16, "absent");
}

int main(void)
{
	static const char *const levels[] = {
		"normal", "watch", "warning", "distress", "critical", "severe"
	};
	static const uint8_t packets[2][5] = {
		{0, 1, 9, 7, 3}, {1, 1, 9, 7, 3}
	};
	int i;

	sat_hook_seen = seen;
	for (i = 0; i < 2; i++) {
		sat_P p;
		xtce_pk_validity v[2];
		xtce_pk_alarm a[1];
		xtce_pk_output o[2];
		char sum[16], saw[16];
		size_t nv = 0, na = 0, no = 0;

		if (sat_P_decode(&p, packets[i], 5, NULL) != 0
		    || sat_P_validity(&p, v, &nv, NULL) != 0 || nv != 2
		    || sat_P_alarms(&p, a, &na, NULL) != 0 || na != 1
		    || sat_P_algorithms(&p, o, &no, NULL) != 0 || no != 2)
			return 1;
		number(sum, &o[0]);
		number(saw, &o[1]);
		printf("x=%s z=%s y=%s w=%g sum=%s saw=%s\n", valid(v[0].valid),
		       valid(v[1].valid), levels[a[0].level], p.w_, sum, saw);
	}
	return 0;
}
"#;
    for (flags, first) in READINGS {
        let m = compile_with(&[&doc()], &options(flags));
        let code = c::emit(&m, "validity-withhold.xtce", None).unwrap();
        // X is optional to Seen only where it is given as absent.
        let has = if flags.contains("absent") {
            "in->has_x"
        } else {
            "1"
        };
        let main = format!("#define HAS_X {has}\n{main}");
        let Some(out) = support::run_c(&code, &main) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want(first), "{flags}");
    }
}

/// Reads the mission under some readings, expecting a refusal.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The readings, after [`BASE`].
///
/// # Returns
///
/// The refusal, as the command line writes it.
fn refusal(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &options(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("compiled under {flags}, but should be refused"),
    }
}

#[test]
fn the_default_refuses_a_condition_naming_all_it_feeds() {
    let got = refusal(&doc(), "");
    assert!(
        got.contains(
            "a ValidityCondition on parameter X, which feeds the algorithm \
             giving Sum, the algorithm giving Saw, the alarm context of Y, \
             the ValidityCondition of Z and the context calibrator of W"
        ),
        "{got}"
    );
    assert!(got.contains("validity-effect:reject rejects it"), "{got}");
    assert!(got.contains("(undefined 119)"), "{got}");
    // Z feeds nothing, so its condition is not refused.
    assert!(!got.contains("parameter Z"), "{got}");
}

#[test]
fn the_default_refuses_each_kind_of_feed_alone() {
    // The places X's value goes, each left alone in the mission by taking
    // the others out, are each refused under validity-effect:reject.
    let parts = [
        (
            "<ContextAlarmList>",
            "</ContextAlarmList>",
            "the alarm context of Y",
        ),
        (
            "<ParameterProperties>\n      <ValidityCondition><Comparison \
             parameterRef=\"X\"",
            "</ParameterProperties>",
            "the ValidityCondition of Z",
        ),
        (
            "<ContextCalibratorList>",
            "</ContextCalibratorList>",
            "the context calibrator of W",
        ),
        (
            "<AlgorithmSet>",
            "</AlgorithmSet>",
            "the algorithm giving Sum and the algorithm giving Saw",
        ),
    ];
    for (i, (_, _, feed)) in parts.iter().enumerate() {
        let mut text = doc();
        for (j, (from, to, _)) in parts.iter().enumerate() {
            if i != j {
                text = cut(&text, from, to);
            }
        }
        let got = refusal(&text, "");
        assert!(
            got.contains(&format!("parameter X, which feeds {feed}")),
            "{feed}: {got}"
        );
        assert!(got.contains("validity-effect:reject"), "{got}");
    }
}

#[test]
fn withheld_input_reject_refuses_an_algorithm_given_a_withheld_value() {
    for flags in [
        "validity-effect:withhold",
        "validity-effect:withhold-calibration",
    ] {
        let got = refusal(&doc(), flags);
        for out in ["Sum", "Saw"] {
            assert!(
                got.contains(&format!("the algorithm giving {out}")),
                "{flags}: {got}"
            );
        }
        assert!(got.contains("withheld-input:reject rejects it"), "{got}");
        assert!(got.contains("parameter X"), "{got}");
    }
}

#[test]
fn no_alarm_and_mark_only_need_no_withheld_input_reading() {
    // withheld-input matters only under the withhold readings.
    for flags in ["validity-effect:no-alarm", "validity-effect:mark-only"] {
        try_compile_with(&[&doc()], &options(flags))
            .unwrap_or_else(|e| panic!("{flags}: {e}"));
    }
}

/// Builds a document of one telemetry container, P, holding M, X and
/// whatever more `entries` adds, where X is valid only while M is 1.
///
/// # Arguments
///
/// * `types`   - More of the ParameterTypeSet's content, after U8.
/// * `params`  - More of the ParameterSet's content, after M and X.
/// * `entries` - More of P's EntryList, after M and X.
/// * `extra`   - What follows the ContainerSet, such as an AlgorithmSet.
///
/// # Returns
///
/// The document.
fn sat(types: &str, params: &str, entries: &str, extra: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
  name="Sat"><TelemetryMetaData><ParameterTypeSet>
  <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  {types}</ParameterTypeSet><ParameterSet>
  <Parameter name="M" parameterTypeRef="U8"/>
  <Parameter name="X" parameterTypeRef="U8"><ParameterProperties>
    <ValidityCondition><Comparison parameterRef="M" value="1"/>
    </ValidityCondition></ParameterProperties></Parameter>
  {params}</ParameterSet><ContainerSet><SequenceContainer name="P">
  <EntryList><ParameterRefEntry parameterRef="M"/>
  <ParameterRefEntry parameterRef="X"/>{entries}</EntryList>
  </SequenceContainer></ContainerSet>{extra}
</TelemetryMetaData></SpaceSystem>"#
    )
}

/// The withhold readings, each with a withheld-input reading.
const WITHHOLD: [&str; 2] = [
    "validity-effect:withhold,withheld-input:absent",
    "validity-effect:withhold-calibration,withheld-input:absent",
];

/// Checks that a document is refused under both withhold readings and
/// read under no-alarm and mark-only, which the refusal offers.
///
/// # Arguments
///
/// * `text` - The document.
/// * `says` - What each refusal must say.
/// * `more` - The context of `--resolve-open no-value-yet` whose reject
///            refuses it, with a reading it doesn't implement yet, as
///            `tag:not-evaluated`.
fn withhold_refuses(text: &str, says: &str, more: &'static str) {
    let tag = more.split(':').next().unwrap_or(more);
    for flags in WITHHOLD {
        let got = refusal(text, flags);
        assert!(got.contains(says), "{flags}: {got}");
        assert!(got.contains("(undefined 119)"), "{flags}: {got}");
        assert!(got.contains("(undefined 129)"), "{flags}: {got}");
        assert!(
            got.contains(&format!("--resolve-open {tag}:reject")),
            "{flags}: {got}"
        );
        // The issue's other readings aren't built yet: --resolve-open
        // itself refuses them, before any document is read.
        match Resolutions::parse([BASE, flags, more]) {
            Err(e) => assert!(
                e.to_string().contains("is not implemented"),
                "{more}: {e}"
            ),
            Ok(_) => panic!("{more}: taken"),
        }
        assert!(
            got.contains("--resolve-open validity-effect:no-alarm"),
            "{flags}: {got}"
        );
    }
    for flags in ["validity-effect:no-alarm", "validity-effect:mark-only"] {
        try_compile_with(&[text], &options(flags))
            .unwrap_or_else(|e| panic!("{flags}: {e}"));
    }
}

#[test]
fn withhold_refuses_a_value_feeding_alarm_conditions() {
    // Y's alarm is a warning while X is 1, by AlarmConditions, which the
    // withhold readings don't read yet.
    let text = sat(
        r#"<IntegerParameterType name="YType" signed="false">
          <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
          <AlarmConditions><WarningAlarm><Comparison parameterRef="X"
          value="1"/></WarningAlarm></AlarmConditions></DefaultAlarm>
          </IntegerParameterType>"#,
        r#"<Parameter name="Y" parameterTypeRef="YType"/>"#,
        r#"<ParameterRefEntry parameterRef="Y"/>"#,
        "",
    );
    withhold_refuses(
        &text,
        "parameter X, which has a ValidityCondition, \
         feeds the AlarmConditions of Y",
        "no-value-yet-alarm:not-evaluated",
    );
}

#[test]
fn withhold_refuses_a_value_feeding_a_custom_alarm() {
    // Y's alarm is the CustomAlarm Level, given X.
    let text = sat(
        r#"<IntegerParameterType name="YType" signed="false">
          <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
          <CustomAlarm><InputAlgorithm name="Level"><InputSet>
          <InputParameterInstanceRef parameterRef="X" inputName="x"/>
          </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>
          </IntegerParameterType>"#,
        r#"<Parameter name="Y" parameterTypeRef="YType"/>"#,
        r#"<ParameterRefEntry parameterRef="Y"/>"#,
        "",
    );
    withhold_refuses(
        &text,
        "feeds the CustomAlarm of Y",
        "no-value-yet-alarm:not-evaluated",
    );
}

#[test]
fn withhold_refuses_a_custom_criterion_given_a_withheld_value() {
    // Z is valid when the custom criterion Check, given X, says so.
    let text = sat(
        "",
        r#"<Parameter name="Z" parameterTypeRef="U8"><ParameterProperties>
          <ValidityCondition><CustomAlgorithm name="Check"><InputSet>
          <InputParameterInstanceRef parameterRef="X" inputName="x"/>
          </InputSet></CustomAlgorithm></ValidityCondition>
          </ParameterProperties></Parameter>"#,
        r#"<ParameterRefEntry parameterRef="Z"/>"#,
        "",
    );
    withhold_refuses(
        &text,
        "a custom criterion in a ValidityCondition is \
         given parameter X, which has a ValidityCondition",
        "no-value-yet-criterion:not-evaluated",
    );
}

#[test]
fn withhold_calibration_refuses_a_condition_read_after_the_value() {
    // W is calibrated by ten while X is 1, but X's validity depends on V,
    // decoded after W: withhold-calibration can't tell, when W is
    // decoded, whether X is withheld. withhold, which leaves context
    // calibrators alone, reads it.
    let text = format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214"
  name="Sat"><TelemetryMetaData><ParameterTypeSet>
  <IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
  {WTYPE}</ParameterTypeSet><ParameterSet>
  <Parameter name="V" parameterTypeRef="U8"/>
  <Parameter name="X" parameterTypeRef="U8"><ParameterProperties>
    <ValidityCondition><Comparison parameterRef="V" value="1"/>
    </ValidityCondition></ParameterProperties></Parameter>
  <Parameter name="W" parameterTypeRef="WType"/>
  </ParameterSet><ContainerSet><SequenceContainer name="P">
  <EntryList><ParameterRefEntry parameterRef="X"/>
  <ParameterRefEntry parameterRef="W"/>
  <ParameterRefEntry parameterRef="V"/></EntryList>
  </SequenceContainer></ContainerSet>
</TelemetryMetaData></SpaceSystem>"#
    );
    let got = refusal(
        &text,
        "validity-effect:withhold-calibration,withheld-input:absent",
    );
    assert!(
        got.contains(
            "a context calibrator's match reads parameter X, whose \
             ValidityCondition can't be evaluated when the value is \
             calibrated"
        ),
        "{got}"
    );
    assert!(
        got.contains("--resolve-open validity-effect:withhold,"),
        "{got}"
    );
    try_compile_with(
        &[&text],
        &options("validity-effect:withhold,withheld-input:absent"),
    )
    .unwrap_or_else(|e| panic!("withhold: {e}"));
}

/// W's type: its raw value times ten while X is 1, else its raw value.
const WTYPE: &str = r#"<FloatParameterType name="WType" sizeInBits="64">
  <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
  <PolynomialCalibrator><Term coefficient="1" exponent="1"/>
  </PolynomialCalibrator></DefaultCalibrator><ContextCalibratorList>
  <ContextCalibrator><ContextMatch><Comparison parameterRef="X" value="1"/>
  </ContextMatch><Calibrator><PolynomialCalibrator>
  <Term coefficient="10" exponent="1"/></PolynomialCalibrator></Calibrator>
  </ContextCalibrator></ContextCalibratorList></IntegerDataEncoding>
  </FloatParameterType>"#;

#[test]
fn withhold_refuses_conditions_that_read_one_another_in_a_loop() {
    // X is valid while Z is 1 and Z while X is 1: whether either is
    // withheld depends on the other's, a loop, refused as fatal under the
    // withhold readings, which follow it. no-alarm doesn't.
    let text = sat(
        "",
        r#"<Parameter name="Z" parameterTypeRef="U8"><ParameterProperties>
          <ValidityCondition><Comparison parameterRef="X" value="1"/>
          </ValidityCondition></ParameterProperties></Parameter>"#,
        r#"<ParameterRefEntry parameterRef="Z"/>"#,
        "",
    )
    .replace(
        r#"<Comparison parameterRef="M" value="1"/>"#,
        r#"<Comparison parameterRef="Z" value="1"/>"#,
    );
    for flags in WITHHOLD {
        match try_compile_with(&[&text], &options(flags)) {
            Err(e @ Error::Cycle(..)) => {
                let m = e.to_string();
                assert!(m.contains('X') && m.contains('Z'), "{flags}: {m}");
            }
            Err(e) => panic!("{flags}: {}, not Cycle: {e}", e.class()),
            Ok(_) => panic!("{flags}: the loop was read"),
        }
    }
    try_compile_with(&[&text], &options("validity-effect:no-alarm"))
        .unwrap_or_else(|e| panic!("no-alarm: {e}"));
}

#[test]
fn the_run_time_codec_refuses_as_the_generators_do() {
    // The run-time codec reads the mission through the same compiler:
    // its default refuses X's condition, naming the option.
    let r = Resolutions::parse([BASE]).unwrap();
    let got = match dynxtce::Mission::read_from_with(
        [("validity-withhold.xtce", doc().as_bytes())],
        &r,
    ) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("the default should refuse the mission"),
    };
    assert!(got.contains("validity-effect:reject"), "{got}");
    assert!(
        got.contains("which feeds the algorithm giving Sum"),
        "{got}"
    );
}

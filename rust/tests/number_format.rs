//! Tests of showing a value as text as its type's ToString's NumberFormat
//! asks, and of the `--resolve-open` readings `number-format-rounding`
//! and `number-format-negative` (incomplete 11): what reading a document
//! refuses, and the text the run-time codec, the generated Rust and the
//! generated Python give, on `tests/mission/number-format.xtce` and on
//! documents made here. cpp/tests/number_format_test.c runs the
//! generated C. The Makefile generates the Rust; the Python is generated
//! here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `number-format-rounding:half-even`.
#[path = "mission/number_format.rs"]
mod nf;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::{self as pk, PacketError};
use tcsxtce_parse::dynxtce::{self, Datum, FormatError, Resolutions};
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the Makefile generates the mission's code with.
const HALF_EVEN: &str =
    "number-format-rounding:half-even,calibrated-rounding:half-even";

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/number-format.xtce"))
        .unwrap()
}

/// Makes a document with one parameter, `P`, of a type, in a container.
///
/// # Arguments
///
/// * `ty` - The type's element, named `T`.
///
/// # Returns
///
/// The document's text.
fn with_type(ty: &str) -> String {
    format!(
        r#"<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="D">
  <TelemetryMetaData>
    <ParameterTypeSet>{ty}</ParameterTypeSet>
    <ParameterSet><Parameter name="P" parameterTypeRef="T"/></ParameterSet>
    <ContainerSet>
      <SequenceContainer name="C">
        <EntryList><ParameterRefEntry parameterRef="P"/></EntryList>
      </SequenceContainer>
    </ContainerSet>
  </TelemetryMetaData>
</SpaceSystem>"#
    )
}

/// Makes an integer type with a NumberFormat.
///
/// # Arguments
///
/// * `signed` - Whether it is signed.
/// * `attrs`  - The NumberFormat's attributes.
///
/// # Returns
///
/// The type's element.
fn int_type(signed: bool, attrs: &str) -> String {
    format!(
        r#"<IntegerParameterType name="T" signed="{signed}">
        <IntegerDataEncoding sizeInBits="8"
            encoding="{}"/>
        <ToString><NumberFormat {attrs}/></ToString>
      </IntegerParameterType>"#,
        if signed { "twosComplement" } else { "unsigned" }
    )
}

/// Makes a float type with a NumberFormat, in a float encoding.
///
/// # Arguments
///
/// * `attrs` - The NumberFormat's attributes.
///
/// # Returns
///
/// The type's element.
fn float_type(attrs: &str) -> String {
    format!(
        r#"<FloatParameterType name="T" sizeInBits="64">
        <FloatDataEncoding sizeInBits="64"/>
        <ToString><NumberFormat {attrs}/></ToString>
      </FloatParameterType>"#
    )
}

/// Reads a document, expecting it refused.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The readings, as `issue:resolution` separated by commas.
///
/// # Returns
///
/// The refusal's message.
fn refused(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &Options::current(flags)) {
        Err(e) => e.render(Spelling::CommandLine),
        Ok(_) => panic!("{flags}: compiled {text}"),
    }
}

/// Reads a document, expecting it accepted.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The readings, as `issue:resolution` separated by commas.
fn accepted(text: &str, flags: &'static str) {
    if let Err(e) = try_compile_with(&[text], &Options::current(flags)) {
        panic!("{flags}: {}", e.render(Spelling::CommandLine));
    }
}

/// Reads the mission into the run-time codec with readings.
///
/// # Arguments
///
/// * `flags` - The readings, as `issue:resolution` separated by commas.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str) -> dynxtce::Mission {
    let r = Resolutions::parse(flags.split(',')).unwrap();
    dynxtce::Mission::read_from_with(
        [("number-format.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Shows a value of a parameter type with the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `ty`    - The parameter type's path.
/// * `value` - The value.
///
/// # Returns
///
/// The text, or `error` and the error's message.
fn shown(m: &dynxtce::Mission, ty: &str, value: Datum<'_>) -> String {
    let t = m.parameter_type(m.top(), ty).unwrap();
    let mut out = [0u8; 32];
    match t.format(value, &mut out) {
        Ok(n) => std::str::from_utf8(&out[..n]).unwrap().to_string(),
        Err(e) => format!("error {e}"),
    }
}

#[test]
fn the_default_refuses_a_fraction_cut_off_naming_the_readings() {
    let got = refused(&doc(), "calibrated-rounding:half-even");
    assert!(got.contains("/Nf/Volts"), "{got}");
    assert!(got.contains("maximumFractionDigits of 0"), "{got}");
    assert!(got.contains("number-format-rounding"), "{got}");
    for r in ["half-even", "half-up", "truncate"] {
        assert!(got.contains(r), "{got}");
    }
    // A float type in an integer encoding without a calibrator has only
    // whole values, so nothing is cut, and nothing refused.
    let whole = r#"<FloatParameterType name="T" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="8"/>
        <ToString><NumberFormat maximumFractionDigits="0"/></ToString>
      </FloatParameterType>"#;
    accepted(
        &with_type(whole),
        "number-format-rounding:reject,calibrated-rounding:half-even",
    );
}

#[test]
fn the_default_refuses_a_negative_value_in_another_base() {
    let hex = int_type(true, r#"numberBase="Hexadecimal""#);
    let got = refused(&with_type(&hex), "number-format-negative:reject");
    assert!(got.contains("number-format-negative"), "{got}");
    assert!(got.contains("sign-magnitude"), "{got}");
    assert!(got.contains("twos-complement"), "{got}");
    // An unsigned type has no negative value: what refuses it is the
    // radix indicator, which has no reading yet.
    let hex = int_type(false, r#"numberBase="Octal""#);
    let got = refused(&with_type(&hex), "number-format-negative:reject");
    assert!(!got.contains("number-format-negative"), "{got}");
    assert!(got.contains("not implemented (incomplete 11)"), "{got}");
    // Under a reading, the signed type reaches the same point.
    let hex = int_type(true, r#"numberBase="Binary""#);
    for flags in [
        "number-format-negative:sign-magnitude",
        "number-format-negative:twos-complement",
    ] {
        let got = refused(&with_type(&hex), flags);
        assert!(got.contains("not implemented (incomplete 11)"), "{got}");
    }
}

#[test]
fn a_fraction_in_another_base_is_refused() {
    let t = float_type(r#"numberBase="Hexadecimal" maximumFractionDigits="2""#);
    let flags = "number-format-rounding:half-even,\
                 number-format-negative:sign-magnitude";
    let got = refused(&with_type(&t), flags);
    assert!(got.contains("doesn't support in such a base"), "{got}");
}

#[test]
fn points_with_no_reading_are_refused_as_not_implemented() {
    let even = "number-format-rounding:half-even";
    for (ty, why) in [
        (
            int_type(false, r#"showThousandsGrouping="true""#),
            "showThousandsGrouping",
        ),
        (float_type(r#"notation="scientific""#), "notation"),
        (
            int_type(
                false,
                r#"minimumIntegerDigits="4" maximumIntegerDigits="3""#,
            ),
            "above the maximum",
        ),
        (float_type(""), "no maximumFractionDigits"),
        (
            float_type(r#"maximumFractionDigits="2""#),
            "digits after the integer part",
        ),
        (
            int_type(false, r#"minimumFractionDigits="1""#),
            "digits after the integer part",
        ),
        (
            int_type(false, r#"positivePrefix="+""#),
            "positivePrefix or positiveSuffix",
        ),
        (
            int_type(false, r#"minimumIntegerDigits="0""#),
            "minimumIntegerDigits of 0",
        ),
        (
            int_type(false, r#"maximumIntegerDigits="2""#),
            "maximumIntegerDigits",
        ),
    ] {
        let got = refused(&with_type(&ty), even);
        assert!(got.contains(why), "{why}: {got}");
        assert!(got.contains("not implemented (incomplete 11)"), "{got}");
    }
    // Three digits hold every unsigned 8-bit value.
    accepted(
        &with_type(&int_type(false, r#"maximumIntegerDigits="3""#)),
        even,
    );
}

#[test]
fn a_derived_type_takes_its_base_types_format_unless_it_has_one() {
    let base = r#"<IntegerParameterType name="B" signed="false">
        <IntegerDataEncoding sizeInBits="8"/>
        <ToString><NumberFormat minimumIntegerDigits="3"/></ToString>
      </IntegerParameterType>"#;
    for (derived, want) in [
        (r#"<IntegerParameterType name="T" baseType="B"/>"#, 3),
        (
            r#"<IntegerParameterType name="T" baseType="B">
        <ToString><NumberFormat minimumIntegerDigits="2"/></ToString>
      </IntegerParameterType>"#,
            2,
        ),
    ] {
        let text = with_type(&format!("{base}{derived}"));
        let m = compile_with(
            &[&text],
            &Options::current("number-format-rounding:reject"),
        );
        let got: Vec<u64> = m
            .formats
            .iter()
            .map(|vt| vt.format.as_ref().unwrap().minimum_integer_digits)
            .collect();
        assert_eq!(got, [want], "{derived}");
    }
}

#[test]
fn a_negative_count_of_digits_is_invalid() {
    let t = int_type(false, r#"minimumIntegerDigits="-1""#);
    let got = refused(&with_type(&t), "number-format-rounding:reject");
    assert!(got.contains("minimumIntegerDigits is -1"), "{got}");
    assert!(got.contains("make it 0 or more"), "{got}");
}

#[test]
fn the_run_time_codec_shows_values_as_each_reading_rounds() {
    for (flags, want) in [
        ("half-even", ["2", "4", "-2", "2"]),
        ("half-up", ["3", "4", "-2", "2"]),
        ("truncate", ["2", "3", "-2", "2"]),
    ] {
        let m = runtime(&format!(
            "number-format-rounding:{flags},calibrated-rounding:half-even"
        ));
        let got: Vec<String> = [2.5, 3.5, -2.5, 2.25]
            .into_iter()
            .map(|x| shown(&m, "/Nf/Volts", Datum::Float(x)))
            .collect();
        assert_eq!(got, want, "{flags}");
    }
}

#[test]
fn the_run_time_codec_shows_each_type() {
    let m = runtime(HALF_EVEN);
    assert_eq!(shown(&m, "/Nf/Count", Datum::UInt(42)), "00042");
    assert_eq!(shown(&m, "/Nf/Count", Datum::Int(123456)), "123456");
    assert_eq!(shown(&m, "/Nf/Temp", Datum::Int(-5)), "(5)");
    assert_eq!(shown(&m, "/Nf/Temp", Datum::Int(7)), "7");
    assert_eq!(shown(&m, "/Nf/Temp", Datum::Int(0)), "0");
    assert_eq!(shown(&m, "/Nf/Gain", Datum::Int(12)), "+12");
    assert_eq!(shown(&m, "/Nf/Volts", Datum::Float(0.25)), "0");
    let cmd = m.meta_command(m.top(), "/Nf/Set").unwrap();
    let level = m.slot_type(m.argument(cmd, "Arg").unwrap());
    let mut out = [0u8; 8];
    let n = level.format(Datum::Int(12), &mut out).unwrap();
    assert_eq!(&out[..n], b"012");
    // More digits than maximumIntegerDigits: refused where it is shown.
    let e = level.format(Datum::Int(1000), &mut out).unwrap_err();
    let FormatError::Packet(p) = &e else {
        panic!("{e:?}")
    };
    assert_eq!(p.kind(), "Unformattable");
    // Too small a buffer.
    let e = level.format(Datum::Int(12), &mut out[..2]).unwrap_err();
    assert_eq!(
        e,
        FormatError::Packet(PacketError::NoSpace { field: "a slot" })
    );
}

#[test]
fn the_run_time_codec_refuses_what_it_cannot_show() {
    let m = runtime(HALF_EVEN);
    let got = shown(&m, "/Nf/Plain", Datum::Int(1));
    assert!(got.contains("has no ToString"), "{got}");
    let got = shown(&m, "/Nf/Count", Datum::Bool(true));
    assert!(got.contains("neither"), "{got}");
    for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, -0.25] {
        let got = shown(&m, "/Nf/Volts", Datum::Float(x));
        assert!(got.contains("can't be shown as text"), "{x}: {got}");
    }
    assert!(m
        .parameter_type(m.top(), "/Nf/Plain")
        .unwrap()
        .number_format()
        .is_none());
}

#[test]
fn the_run_time_codec_refuses_the_mission_by_default() {
    let r = Resolutions::parse(["calibrated-rounding:half-even"]).unwrap();
    let got = match dynxtce::Mission::read_from_with(
        [("number-format.xtce", doc().as_bytes())],
        &r,
    ) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("read"),
    };
    assert!(got.contains("number-format-rounding"), "{got}");
}

#[test]
fn the_generated_rust_shows_values() {
    let mut out = [0u8; 32];
    let show = |r: pk::Result<usize>, out: &[u8]| -> String {
        match r {
            Ok(n) => std::str::from_utf8(&out[..n]).unwrap().to_string(),
            Err(e) => format!("error {}", e.kind()),
        }
    };
    let r = pk::format_uint(&nf::COUNT_FORMAT, 42, "N", &mut out);
    assert_eq!(show(r, &out), "00042");
    let r = pk::format_int(&nf::TEMP_FORMAT, -5, "T", &mut out);
    assert_eq!(show(r, &out), "(5)");
    let r = pk::format_float(&nf::VOLTS_FORMAT, 2.5, "V", &mut out);
    assert_eq!(show(r, &out), "2");
    let r = pk::format_float(&nf::VOLTS_FORMAT, 3.5, "V", &mut out);
    assert_eq!(show(r, &out), "4");
    let r = pk::format_int(&nf::GAIN_FORMAT, 12, "G", &mut out);
    assert_eq!(show(r, &out), "+12");
    let r = pk::format_int(&nf::LEVEL_FORMAT, 12, "Arg", &mut out);
    assert_eq!(show(r, &out), "012");
    let r = pk::format_float(&nf::VOLTS_FORMAT, f64::NAN, "V", &mut out);
    assert_eq!(show(r, &out), "error Unformattable");
    assert_eq!(nf::VOLTS_FORMAT.rounding, pk::FractionRounding::HalfEven);
    assert_eq!(nf::COUNT_FORMAT.size_in_bits, 16);
}

#[test]
fn the_generated_python_shows_values() {
    let script = r#"import sat
pk = sat.pk
def attempt(f):
    try:
        return f()
    except pk.PacketError as e:
        return "error " + e.kind
print(sat.COUNT_FORMAT.format(42))
print(sat.TEMP_FORMAT.format(-5))
print(sat.VOLTS_FORMAT.format(2.5))
print(sat.VOLTS_FORMAT.format(3.5))
print(sat.GAIN_FORMAT.format(12))
print(sat.LEVEL_FORMAT.format(12))
print(attempt(lambda: sat.LEVEL_FORMAT.format(1000, "Arg")))
print("VOLTS_FORMAT" in sat.__all__)
"#;
    let m = compile_with(&[&doc()], &Options::current(HALF_EVEN));
    let code = python::emit(&m, "number-format.xtce").unwrap();
    let Some(out) = support::run_python(&code, script) else {
        return;
    };
    let want = [
        "00042",
        "(5)",
        "2",
        "4",
        "+12",
        "012",
        "error Unformattable",
        "True",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

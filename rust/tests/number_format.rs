//! Tests of showing a value as text as its type's ToString's NumberFormat
//! asks, and of the `--resolve-open` settings of NumberFormat (incomplete
//! 11 and the issues after it): what reading a document refuses, and the
//! text the run-time codec, the generated Rust and the generated Python
//! give, on `tests/mission/number-format.xtce` and on documents made
//! here. cpp/tests/number_format_test.c runs the
//! generated C. The Makefile generates the Rust; the Python is generated
//! here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`READINGS`].
#[path = "mission/number_format.rs"]
mod nf;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::{self as pk, PacketError};
use tcsxtce_parse::dynxtce::{self, Datum, FormatError, Resolutions};
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The readings the Makefile generates the mission's code with: one of
/// each setting of NumberFormat.
const READINGS: &str =
    "number-format-rounding:half-even,calibrated-rounding:half-even,\
     number-format-symbols:period-comma-lower,\
     number-format-exponent:e-notation,number-format-unbounded:shortest,\
     number-format-zero:by-sign,number-format-overflow:value-error,\
     number-format-no-integer:bare-fraction,\
     number-format-negative:twos-complement,\
     number-format-twos-affixes:digits-only,\
     number-format-twos-size:type-size";

/// The mission's first two readings alone, which the types it had first
/// need.
const HALF_EVEN: &str =
    "number-format-rounding:half-even,calibrated-rounding:half-even";

/// Gives [`READINGS`] with one setting's reading replaced.
///
/// # Arguments
///
/// * `tag`     - The setting.
/// * `reading` - Its reading.
///
/// # Returns
///
/// The readings, kept for the rest of the test run as the helpers want.
fn but(tag: &str, reading: &str) -> &'static str {
    let mut out: Vec<String> = READINGS
        .split(',')
        .filter(|f| f.split(':').next() != Some(tag))
        .map(String::from)
        .collect();
    out.push(format!("{tag}:{reading}"));
    Box::leak(out.join(",").into_boxed_str())
}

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
    let got =
        refused(&with_type(&hex), but("number-format-negative", "reject"));
    assert!(got.contains("number-format-negative"), "{got}");
    assert!(got.contains("sign-magnitude"), "{got}");
    assert!(got.contains("twos-complement"), "{got}");
    // An unsigned type has no negative value: what refuses it is the mark
    // of its base, under number-format-symbols:reject.
    let oct = int_type(false, r#"numberBase="Octal""#);
    let got = refused(&with_type(&oct), "number-format-negative:reject");
    assert!(!got.contains("number-format-negative"), "{got}");
    assert!(got.contains("number-format-symbols"), "{got}");
    accepted(&with_type(&oct), but("number-format-negative", "reject"));
    for reading in ["sign-magnitude", "twos-complement"] {
        accepted(&with_type(&hex), but("number-format-negative", reading));
    }
}

#[test]
fn a_fraction_in_another_base_is_refused() {
    let t = float_type(r#"numberBase="Hexadecimal" maximumFractionDigits="2""#);
    let got = refused(&with_type(&t), READINGS);
    assert!(got.contains("doesn't support in such a base"), "{got}");
}

/// A signed integer type in hexadecimal whose value is calibrated, for
/// `number-format-twos-size`.
const CAL_HEX: &str = r#"<IntegerParameterType name="T" signed="true"
          sizeInBits="16">
        <IntegerDataEncoding sizeInBits="8" encoding="twosComplement">
          <DefaultCalibrator>
            <PolynomialCalibrator>
              <Term coefficient="0" exponent="0"/>
              <Term coefficient="2" exponent="1"/>
            </PolynomialCalibrator>
          </DefaultCalibrator>
        </IntegerDataEncoding>
        <ToString><NumberFormat numberBase="Hexadecimal"/></ToString>
      </IntegerParameterType>"#;

#[test]
fn each_setting_refuses_by_default_what_relies_on_it() {
    // Each type is read under every reading but its setting's reject,
    // which refuses it, naming the setting and the reading that relaxes
    // it.
    for (ty, tag, reading, why) in [
        (
            int_type(
                false,
                r#"showThousandsGrouping="true" minimumIntegerDigits="4""#,
            ),
            "number-format-symbols",
            "period-comma-lower",
            "grouping character",
        ),
        (
            float_type(r#"maximumFractionDigits="2""#),
            "number-format-symbols",
            "period-comma-lower",
            "digits after the integer part",
        ),
        (
            int_type(false, r#"minimumFractionDigits="1""#),
            "number-format-symbols",
            "period-comma-lower",
            "digits after the integer part",
        ),
        (
            int_type(false, r#"numberBase="Octal""#),
            "number-format-symbols",
            "period-comma-lower",
            "upper or lower case",
        ),
        (
            float_type(r#"notation="scientific""#),
            "number-format-exponent",
            "e-notation",
            "scientific or engineering",
        ),
        (
            int_type(false, r#"notation="engineering""#),
            "number-format-exponent",
            "e-notation",
            "scientific or engineering",
        ),
        (
            float_type(""),
            "number-format-unbounded",
            "shortest",
            "no maximumFractionDigits",
        ),
        (
            int_type(false, r#"positivePrefix="+""#),
            "number-format-zero",
            "by-sign",
            "positivePrefix or positiveSuffix",
        ),
        (
            int_type(false, r#"maximumIntegerDigits="2""#),
            "number-format-overflow",
            "value-error",
            "maximumIntegerDigits",
        ),
        (
            int_type(false, r#"maximumIntegerDigits="2""#),
            "number-format-overflow",
            "all-digits",
            "maximumIntegerDigits",
        ),
        (
            int_type(false, r#"minimumIntegerDigits="0""#),
            "number-format-no-integer",
            "bare-fraction",
            "minimumIntegerDigits of 0",
        ),
        (
            int_type(true, r#"numberBase="Hexadecimal""#),
            "number-format-twos-affixes",
            "digits-only",
            "prefix or suffix",
        ),
        (
            int_type(
                true,
                r#"numberBase="Hexadecimal" negativePrefix=""
                   positivePrefix="+""#,
            ),
            "number-format-twos-affixes",
            "digits-only",
            "prefix or suffix",
        ),
        (
            CAL_HEX.to_string(),
            "number-format-twos-size",
            "type-size",
            "no size to take",
        ),
    ] {
        let text = with_type(&ty);
        let got = refused(&text, but(tag, "reject"));
        assert!(got.contains(tag), "{tag}: {got}");
        assert!(got.contains(reading), "{tag}: {got}");
        assert!(got.contains(why), "{tag}: {why}: {got}");
        accepted(&text, but(tag, reading));
    }
    // Three digits hold every unsigned 8-bit value, so nothing is cut.
    accepted(
        &with_type(&int_type(false, r#"maximumIntegerDigits="3""#)),
        "number-format-overflow:reject",
    );
    // An unsigned type shows no two's complement, so its positive prefix
    // needs no reading.
    accepted(
        &with_type(&int_type(
            false,
            r#"numberBase="Hexadecimal" positivePrefix="+""#,
        )),
        but("number-format-twos-affixes", "reject"),
    );
    // Nor are three grouped.
    accepted(
        &with_type(&int_type(false, r#"showThousandsGrouping="true""#)),
        "number-format-symbols:reject",
    );
    // A whole float type's fraction digits are none under any reading.
    let whole = r#"<FloatParameterType name="T" sizeInBits="64">
        <IntegerDataEncoding sizeInBits="8"/>
        <ToString><NumberFormat/></ToString>
      </FloatParameterType>"#;
    accepted(
        &with_type(whole),
        "number-format-unbounded:reject,calibrated-rounding:half-even",
    );
}

#[test]
fn a_twos_complement_needs_a_written_size() {
    // Under type-size a calibrated type without a sizeInBits of its own
    // gives no size, and isn't given its schema default: refused, naming
    // the type.
    let unsized_ = CAL_HEX.replace(r#"sizeInBits="16">"#, ">");
    let got = refused(&with_type(&unsized_), READINGS);
    assert!(got.contains("give the type a sizeInBits"), "{got}");
    assert!(got.contains("/D/T"), "{got}");
    let float = r#"<FloatParameterType name="T">
        <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
        <ToString><NumberFormat numberBase="Hexadecimal"/></ToString>
      </FloatParameterType>"#;
    let got = refused(&with_type(float), READINGS);
    assert!(got.contains("give the type a sizeInBits"), "{got}");
}

#[test]
fn a_minimum_above_the_maximum_is_invalid_under_every_reading() {
    for attrs in [
        r#"minimumIntegerDigits="4" maximumIntegerDigits="3""#,
        r#"minimumFractionDigits="3" maximumFractionDigits="2""#,
    ] {
        let t = with_type(&int_type(false, attrs));
        match try_compile_with(&[&t], &Options::current(READINGS)) {
            Err(e @ tcsxtce_parse::model::Error::Invalid(_)) => {
                let m = e.render(Spelling::CommandLine);
                assert!(m.contains("above the matching maximum"), "{m}");
            }
            other => panic!("{attrs}: {other:?}"),
        }
    }
}

#[test]
fn what_has_no_reading_yet_is_refused() {
    for (ty, why) in [
        (
            float_type(r#"notation="scientific" minimumIntegerDigits="0""#),
            "no reading of yet",
        ),
        (
            float_type(r#"notation="engineering" maximumFractionDigits="2""#),
            "no reading of yet",
        ),
        (
            int_type(
                false,
                r#"notation="scientific" numberBase="Octal"
                   maximumFractionDigits="0""#,
            ),
            "normal notation",
        ),
    ] {
        let got = refused(&with_type(&ty), READINGS);
        assert!(got.contains(why), "{why}: {got}");
    }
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
    // The check against the schema refuses it, first.
    assert!(
        got.contains("minimumIntegerDigits of <NumberFormat> is -1"),
        "{got}"
    );
    assert!(got.contains("write 0 or more"), "{got}");
}

#[test]
fn the_run_time_codec_shows_values_as_each_reading_rounds() {
    for (flags, want) in [
        ("half-even", ["2", "4", "-2", "2"]),
        ("half-up", ["3", "4", "-2", "2"]),
        ("truncate", ["2", "3", "-2", "2"]),
    ] {
        let m = runtime(but("number-format-rounding", flags));
        let got: Vec<String> = [2.5, 3.5, -2.5, 2.25]
            .into_iter()
            .map(|x| shown(&m, "/Nf/Volts", Datum::Float(x)))
            .collect();
        assert_eq!(got, want, "{flags}");
    }
}

#[test]
fn the_run_time_codec_shows_each_type() {
    let m = runtime(READINGS);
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
    let m = runtime(READINGS);
    let got = shown(&m, "/Nf/Plain", Datum::Int(1));
    assert!(got.contains("has no ToString"), "{got}");
    let got = shown(&m, "/Nf/Count", Datum::Bool(true));
    assert!(got.contains("neither"), "{got}");
    assert!(m
        .parameter_type(m.top(), "/Nf/Plain")
        .unwrap()
        .number_format()
        .is_none());
    // Under the readings of incomplete 11 alone, NaN, the infinities and
    // negative zero are refused where they are shown.
    let r = Resolutions::parse(HALF_EVEN.split(',')).unwrap();
    let text = with_type(&float_type(r#"maximumFractionDigits="0""#));
    let only =
        dynxtce::Mission::read_from_with([("d.xtce", text.as_bytes())], &r)
            .unwrap();
    for (x, setting) in [
        (f64::NAN, "number-format-symbols"),
        (f64::INFINITY, "number-format-symbols"),
        (f64::NEG_INFINITY, "number-format-symbols"),
        (-0.0, "number-format-zero"),
        (-0.25, "number-format-zero"),
    ] {
        let got = shown(&only, "/D/T", Datum::Float(x));
        assert!(got.contains("can't be shown as text"), "{x}: {got}");
        assert!(got.contains(setting), "{x}: {got}");
    }
}

#[test]
fn the_run_time_codec_shows_each_reading() {
    let m = runtime(READINGS);
    for (ty, value, want) in [
        ("Big", Datum::UInt(1234567), "1,234,567"),
        ("Ratio", Datum::Float(2.5), "2.5"),
        ("Ratio", Datum::Float(1.0), "1.0"),
        ("Ratio", Datum::Float(2.0625), "2.062"),
        ("Sci", Datum::Float(12300.0), "1.23E4"),
        ("Sci", Datum::Float(0.1), "1E-1"),
        ("Eng", Datum::UInt(12345), "12.345E3"),
        ("Exact", Datum::Float(0.1), "0.1"),
        ("Exact", Datum::Float(f64::NAN), "NaN"),
        ("Exact", Datum::Float(f64::NEG_INFINITY), "-INF"),
        ("Hex", Datum::UInt(48879), "beef"),
        ("Twos", Datum::Int(-1), "ff"),
        ("Twos", Datum::Int(100), "64"),
        ("CalHex", Datum::Int(-1), "ffff"),
        ("Zeroed", Datum::Int(0), "+0"),
        ("Zeroed", Datum::Int(5), "+5"),
        ("Zeroed", Datum::Int(-5), "-5"),
        ("Short", Datum::UInt(99), "99"),
        ("Frac", Datum::Float(0.5), ".5"),
        ("Frac", Datum::Float(0.0), "0"),
        ("Frac", Datum::Float(-0.0), "-0"),
        ("Volts", Datum::Float(-0.25), "-0"),
        ("Volts", Datum::Float(f64::INFINITY), "INF"),
        ("Single", Datum::Float(f64::from(0.1f32)), "0.1"),
        ("Padded", Datum::UInt(42), "00,042"),
        ("SciGroup", Datum::Float(12345678.0), "1,234.5678E4"),
        ("Framed", Datum::Float(f64::NAN), "NaN"),
        ("Framed", Datum::Float(f64::NEG_INFINITY), "-INF"),
        ("Framed", Datum::Float(-2.5), "(2.5)"),
        ("TwosPlus", Datum::Int(5), "+5"),
        ("TwosPlus", Datum::Int(-1), "ff"),
        ("HexPlus", Datum::UInt(5), "+5"),
    ] {
        let got = shown(&m, &format!("/Nf/{ty}"), value);
        assert_eq!(got, want, "{ty}");
    }
    let got = shown(&m, "/Nf/Short", Datum::UInt(123));
    assert!(got.contains("number-format-overflow"), "{got}");
    assert!(got.contains("all-digits"), "{got}");
    let all = runtime(but("number-format-overflow", "all-digits"));
    assert_eq!(shown(&all, "/Nf/Short", Datum::UInt(123)), "123");
}

#[test]
fn the_run_time_codec_refuses_by_default_what_each_reading_reads() {
    for tag in [
        "number-format-symbols",
        "number-format-exponent",
        "number-format-unbounded",
        "number-format-zero",
        "number-format-overflow",
        "number-format-no-integer",
        "number-format-twos-affixes",
        "number-format-twos-size",
    ] {
        let r = Resolutions::parse(but(tag, "reject").split(',')).unwrap();
        let got = match dynxtce::Mission::read_from_with(
            [("number-format.xtce", doc().as_bytes())],
            &r,
        ) {
            Err(e) => e.to_string(),
            Ok(_) => panic!("{tag}: read"),
        };
        assert!(got.contains(tag), "{tag}: {got}");
    }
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
    assert_eq!(show(r, &out), "NaN");
    assert_eq!(nf::VOLTS_FORMAT.rounding, pk::FractionRounding::HalfEven);
    assert_eq!(nf::COUNT_FORMAT.size_in_bits, 16);
    let r = pk::format_uint(&nf::BIG_FORMAT, 1234567, "B", &mut out);
    assert_eq!(show(r, &out), "1,234,567");
    let r = pk::format_float(&nf::RATIO_FORMAT, 1.0, "R", &mut out);
    assert_eq!(show(r, &out), "1.0");
    let r = pk::format_float(&nf::SCI_FORMAT, 12300.0, "S", &mut out);
    assert_eq!(show(r, &out), "1.23E4");
    let r = pk::format_uint(&nf::ENG_FORMAT, 12345, "E", &mut out);
    assert_eq!(show(r, &out), "12.345E3");
    let r = pk::format_float(&nf::EXACT_FORMAT, 0.1, "X", &mut out);
    assert_eq!(show(r, &out), "0.1");
    let r = pk::format_float(&nf::EXACT_FORMAT, f64::NAN, "X", &mut out);
    assert_eq!(show(r, &out), "NaN");
    let r = pk::format_uint(&nf::HEX_FORMAT, 48879, "H", &mut out);
    assert_eq!(show(r, &out), "beef");
    let r = pk::format_int(&nf::TWOS_FORMAT, -1, "T", &mut out);
    assert_eq!(show(r, &out), "ff");
    let r = pk::format_int(&nf::CAL_HEX_FORMAT, -1, "C", &mut out);
    assert_eq!(show(r, &out), "ffff");
    let r = pk::format_int(&nf::ZEROED_FORMAT, 0, "Z", &mut out);
    assert_eq!(show(r, &out), "+0");
    let r = pk::format_uint(&nf::SHORT_FORMAT, 123, "S", &mut out);
    assert_eq!(show(r, &out), "error Unformattable");
    let r = pk::format_float(&nf::FRAC_FORMAT, 0.5, "F", &mut out);
    assert_eq!(show(r, &out), ".5");
    assert_eq!(nf::CAL_HEX_FORMAT.size_in_bits, 16);
    assert_eq!(nf::SHORT_FORMAT.overflow, pk::IntegerOverflow::ValueError);
    let r = pk::format_float(&nf::SINGLE_FORMAT, 0.1f32.into(), "S", &mut out);
    assert_eq!(show(r, &out), "0.1");
    assert_eq!(nf::SINGLE_FORMAT.float_bits, 32);
    assert_eq!(nf::EXACT_FORMAT.float_bits, 64);
    let r = pk::format_uint(&nf::PADDED_FORMAT, 42, "P", &mut out);
    assert_eq!(show(r, &out), "00,042");
    let r = pk::format_float(&nf::SCI_GROUP_FORMAT, 12345678.0, "S", &mut out);
    assert_eq!(show(r, &out), "1,234.5678E4");
    let r = pk::format_float(&nf::FRAMED_FORMAT, f64::NAN, "F", &mut out);
    assert_eq!(show(r, &out), "NaN");
    let r = pk::format_int(&nf::TWOS_PLUS_FORMAT, 5, "T", &mut out);
    assert_eq!(show(r, &out), "+5");
    let r = pk::format_int(&nf::TWOS_PLUS_FORMAT, -1, "T", &mut out);
    assert_eq!(show(r, &out), "ff");
    let r = pk::format_uint(&nf::HEX_PLUS_FORMAT, 5, "H", &mut out);
    assert_eq!(show(r, &out), "+5");
    assert_eq!(nf::HEX_PLUS_FORMAT.negative, pk::NegativeBase::Reject);
    // Each refuses under its setting's reject.
    let strict = pk::NumberFormat {
        twos_affixes: pk::TwosAffixes::Reject,
        ..nf::TWOS_PLUS_FORMAT
    };
    let r = pk::format_int(&strict, 5, "T", &mut out);
    assert_eq!(show(r, &out), "error Unformattable");
    let strict = pk::NumberFormat {
        symbols: pk::Symbols::Reject,
        ..nf::PADDED_FORMAT
    };
    let r = pk::format_uint(&strict, 42, "P", &mut out);
    assert_eq!(show(r, &out), "error Unformattable");
    let strict = pk::NumberFormat {
        unbounded: pk::UnboundedFraction::Reject,
        ..nf::SINGLE_FORMAT
    };
    let r = pk::format_float(&strict, 0.1f32.into(), "S", &mut out);
    assert_eq!(show(r, &out), "error Unformattable");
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
print(sat.BIG_FORMAT.format(1234567))
print(sat.RATIO_FORMAT.format(1.0))
print(sat.SCI_FORMAT.format(12300.0))
print(sat.ENG_FORMAT.format(12345))
print(sat.EXACT_FORMAT.format(0.1))
print(sat.EXACT_FORMAT.format(float("nan")))
print(sat.HEX_FORMAT.format(48879))
print(sat.TWOS_FORMAT.format(-1))
print(sat.CAL_HEX_FORMAT.format(-1))
print(sat.ZEROED_FORMAT.format(0))
print(attempt(lambda: sat.SHORT_FORMAT.format(123)))
print(sat.FRAC_FORMAT.format(0.5))
print(sat.SINGLE_FORMAT.format(0.10000000149011612))
print(sat.PADDED_FORMAT.format(42))
print(sat.SCI_GROUP_FORMAT.format(12345678.0))
print(sat.FRAMED_FORMAT.format(float("nan")))
print(sat.TWOS_PLUS_FORMAT.format(5))
print(sat.TWOS_PLUS_FORMAT.format(-1))
print(sat.HEX_PLUS_FORMAT.format(5))
"#;
    let m = compile_with(&[&doc()], &Options::current(READINGS));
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
        "1,234,567",
        "1.0",
        "1.23E4",
        "12.345E3",
        "0.1",
        "NaN",
        "beef",
        "ff",
        "ffff",
        "+0",
        "error Unformattable",
        ".5",
        "0.1",
        "00,042",
        "1,234.5678E4",
        "NaN",
        "+5",
        "ff",
        "+5",
    ];
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

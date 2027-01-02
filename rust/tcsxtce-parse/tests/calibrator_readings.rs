//! Checks the readings of points XTCE leaves open about calibrators that
//! `--resolve-open` chooses: a MathOperationCalibrator's
//! ThisParameterOperand (`calibrated-self`), a spline's order
//! (`spline-order`): each default refusal, and each other reading's
//! effect on the run-time codec; and the points once chosen so and now
//! settled: which way a command's calibrator runs (contradictory 57) and
//! which value a calibrated type's ValidRange applies to (contradictory
//! 35).

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{
    numbered, Datum, Mission, RunError, SetError, Time,
};
use tcsxtce_parse::resolve::Resolutions;
use xtce::{
    assert_rejects, command, decoded, mission, resolved, runtime, typed,
    TCSXTCE_0,
};

/// A mission whose parameter X is a float held as an 8-bit unsigned
/// integer, with a calibrator.
///
/// # Arguments
///
/// * `cal` - The DefaultCalibrator's content.
///
/// # Returns
///
/// The document.
fn calibrated(cal: &str) -> String {
    typed(
        &format!(
            r#"<FloatParameterType name="F" sizeInBits="64">
                 <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                   {cal}
                 </DefaultCalibrator></IntegerDataEncoding>
               </FloatParameterType>"#
        ),
        "F",
    )
}

/// The raw value of X, the parameter [`calibrated`] calibrates, as the
/// schema names the value a MathOperationCalibrator calibrates (XTCE 1.3
/// schema, MathOperationCalibratorType, line 2866).
const RAW_X: &str = concat!(
    r#"<ParameterInstanceRefOperand parameterRef="X""#,
    r#" useCalibratedValue="false"/>"#
);

/// A MathOperationCalibrator that multiplies an operand by 2.
///
/// # Arguments
///
/// * `operand` - The operand, as XML.
///
/// # Returns
///
/// The calibrator.
fn doubling(operand: &str) -> String {
    format!(
        "<MathOperationCalibrator>{operand}<ValueOperand>2</ValueOperand>\
         <Operator>*</Operator></MathOperationCalibrator>"
    )
}

#[test]
fn this_in_a_calibrator_follows_calibrated_self() {
    // Ambiguous 5: "the calibrator's value only", never the raw value,
    // which the schema names with a ParameterInstanceRefOperand; which
    // calibrated value is ambiguous 23's point, calibrated-self.
    let text = calibrated(&doubling("<ThisParameterOperand/>"));
    let fine = calibrated(&doubling("<ValueOperand>3</ValueOperand>"));
    assert_rejects(&text, &fine, "calibrated-self:reject");
    let got = resolved(&text, "calibrated-self:reject").unwrap_err();
    for part in [
        "(ambiguous 5 and 23)",
        "its other resolutions, circular, previous-value",
        "<ParameterInstanceRefOperand parameterRef=\"NAME\" \
         useCalibratedValue=\"false\"/>",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    // The raw reading, tcs-xtce 0's, is gone as a reading: it is
    // --match-implementation calibrator-this:yamcs's, a departure.
    assert!(resolved(&text, "all:tcsxtce-0").is_err());
    let gone =
        tcsxtce_parse::resolve::Resolutions::parse(["calibrator-this:raw"])
            .unwrap_err()
            .to_string();
    assert!(
        gone.contains("calibrator-this is a departure from XTCE"),
        "{gone}"
    );
}

#[test]
fn this_in_a_calibrator_is_a_loop_under_circular() {
    // circular: the operand is the value the calibrator computes, which
    // would depend on itself.
    let text = calibrated(&doubling("<ThisParameterOperand/>"));
    let got = resolved(&text, "calibrated-self:circular").unwrap_err();
    for part in [
        "a loop: a MathOperationCalibrator uses a ThisParameterOperand",
        "calibrated-self:circular",
        "(ambiguous 23)",
        "useCalibratedValue=\"false\"",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    // A calibrator without the operand is read under it as under the
    // others.
    let fine = calibrated(&doubling("<ValueOperand>3</ValueOperand>"));
    let m = runtime(&fine, "calibrated-self:circular");
    assert_eq!(decoded(&m, &[21]), Ok("Float(6.0)".into()));
}

#[test]
fn the_raw_value_a_calibrator_calibrates_is_named_by_its_parameter() {
    // What calibrator-this:raw read, a document writes as the schema
    // says (line 2866): the raw value of the parameter calibrated.
    let raw = r#"<ParameterInstanceRefOperand parameterRef="X"
                   useCalibratedValue="false"/>"#;
    let m = runtime(&calibrated(&doubling(raw)), "calibrated-self:reject");
    assert_eq!(decoded(&m, &[21]), Ok("Float(42.0)".into()));
}

/// A SplineCalibrator through (0, 0), (2, 4) and (4, 16).
///
/// # Arguments
///
/// * `order`  - The spline's order.
/// * `orders` - Each point's own order attribute, or "" for none.
///
/// # Returns
///
/// The calibrator.
fn spline(order: u32, orders: [&str; 3]) -> String {
    let points: String = [(0, 0), (2, 4), (4, 16)]
        .iter()
        .zip(orders)
        .map(|((r, c), o)| {
            let o = if o.is_empty() {
                String::new()
            } else {
                format!(r#" order="{o}""#)
            };
            format!(r#"<SplinePoint raw="{r}" calibrated="{c}"{o}/>"#)
        })
        .collect();
    format!(r#"<SplineCalibrator order="{order}">{points}"#)
        + "</SplineCalibrator>"
}

#[test]
fn a_spline_of_order_above_1_follows_spline_order() {
    // Ambiguous 6: a quadratic "fit" or "spline", which readings draw
    // differently between the points.
    let text = calibrated(&spline(2, ["", "", ""]));
    let linear = calibrated(&spline(1, ["", "", ""]));
    assert_rejects(&text, &linear, "spline-order:reject");
    let got = resolved(&text, "spline-order:reject").unwrap_err();
    assert!(got.contains("of order 2"), "{got}");
    assert!(got.contains("(ambiguous 6)"), "{got}");
    // local: the polynomial through the segment's first point and those
    // after it, here the three points, x squared.
    let m = runtime(&text, "spline-order:per-segment");
    assert_eq!(decoded(&m, &[1]), Ok("Float(1.0)".into()));
    assert_eq!(decoded(&m, &[3]), Ok("Float(9.0)".into()));
}

#[test]
fn points_whose_orders_are_0_and_1_cover_the_segment_after_them() {
    // Ambiguous 6: a point's order covers the segment from it to the next
    // point, as the schema says of order 0 (XTCE 1.3 schema, line 5597),
    // so points whose orders differ among 0 and 1 are read so under
    // spline-order:reject, the default, too; the last point's order
    // covers no segment.
    let steps = calibrated(&spline(1, ["0", "", ""]));
    let last = calibrated(&spline(1, ["", "", "0"]));
    for reading in ["spline-order:reject", "spline-order:per-segment"] {
        let m = runtime(&steps, reading);
        assert_eq!(decoded(&m, &[1]), Ok("Float(0.0)".into()), "{reading}");
        assert_eq!(decoded(&m, &[3]), Ok("Float(10.0)".into()), "{reading}");
        let m = runtime(&last, reading);
        assert_eq!(decoded(&m, &[3]), Ok("Float(10.0)".into()), "{reading}");
    }
    // An order above 1 among them is still refused by default.
    let mixed = calibrated(&spline(1, ["2", "0", ""]));
    let got = resolved(&mixed, "spline-order:reject").unwrap_err();
    assert!(got.contains("of order 2"), "{got}");
}

/// A PolynomialCalibrator.
///
/// # Arguments
///
/// * `terms` - Each term's (coefficient, exponent).
///
/// # Returns
///
/// The calibrator.
fn poly(terms: &[(f64, u32)]) -> String {
    let t: String = terms
        .iter()
        .map(|(c, e)| format!(r#"<Term coefficient="{c}" exponent="{e}"/>"#))
        .collect();
    format!("<PolynomialCalibrator>{t}</PolynomialCalibrator>")
}

/// A mission with a meta-command C whose one argument, A, is held as an
/// 8-bit unsigned integer, with a calibrator.
///
/// # Arguments
///
/// * `kind` - A's type's kind: `Float`, `Integer` or `RelativeTime`.
/// * `cal`  - The DefaultCalibrator's content.
///
/// # Returns
///
/// The document.
fn commanded(kind: &str, cal: &str) -> String {
    commanded_in(kind, "IntegerDataEncoding sizeInBits=\"8\"", cal)
}

/// A mission with a meta-command C whose one argument, A, has a data
/// encoding with a calibrator.
///
/// # Arguments
///
/// * `kind`     - A's type's kind: `Float`, `Integer` or `RelativeTime`.
/// * `encoding` - The encoding's element name and attributes, such as
///                `FloatDataEncoding sizeInBits="32"`.
/// * `cal`      - The DefaultCalibrator's content.
///
/// # Returns
///
/// The document.
fn commanded_in(kind: &str, encoding: &str, cal: &str) -> String {
    let element = encoding.split(' ').next().unwrap();
    let enc = format!(
        r#"<{encoding}><DefaultCalibrator>{cal}
           </DefaultCalibrator></{element}>"#
    );
    let enc = if kind == "RelativeTime" {
        format!("<Encoding>{enc}</Encoding>")
    } else {
        enc
    };
    let c = command(
        "C",
        r#"<Argument name="A" argumentTypeRef="AT"/>"#,
        r#"<ArgumentRefEntry argumentRef="A"/>"#,
    );
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><{kind}ArgumentType name="AT">{enc}
               </{kind}ArgumentType></ArgumentTypeSet>
               <MetaCommandSet>{c}</MetaCommandSet>"#
        ),
    )
}

/// Encodes meta-command C with A set to a value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `a` - A's value.
///
/// # Returns
///
/// The command's bytes.
///
/// # Errors
///
/// Why encoding failed, as text.
fn sent(m: &Mission, a: Datum<'_>) -> Result<Vec<u8>, String> {
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut store = m.store();
    store.set(m.argument(c, "A").unwrap(), a).unwrap();
    let mut out = Buffer::with_capacity(8);
    m.pack(c, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Decodes meta-command C and gives A's value.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The command's bytes.
///
/// # Returns
///
/// A's value as Debug text.
///
/// # Errors
///
/// Why decoding failed, as text.
fn received(m: &Mission, data: &[u8]) -> Result<String, String> {
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    m.unpack(c, data, &mut scratch).map_err(|e| e.to_string())?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    Ok(format!(
        "{:?}",
        store.get(m.argument(c, "A").unwrap()).unwrap()
    ))
}

/// Reads a document with the run-time codec, copying Yamcs's reading of
/// a command's calibrator (`--match-implementation
/// command-calibrator:yamcs`).
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value, or nothing for none.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Why the document was refused, as text.
fn yamcs(text: &str, flags: &str) -> Result<Mission, String> {
    let given = Some(flags).filter(|f| !f.is_empty());
    let mut resolve =
        Resolutions::parse([TCSXTCE_0].into_iter().chain(given)).unwrap();
    resolve
        .match_implementations(["command-calibrator:yamcs"])
        .unwrap();
    Mission::read_from_with(numbered([text.as_bytes()]), &resolve)
        .map_err(|e| e.to_string())
}

/// The readings of the other open points that meta-command C, with a
/// calibrated float argument type held as an integer, reaches: how its
/// raw value is rounded (undefined 14), a value outside its ValidRange
/// (contradictory 34) and an argument sent with no value (undefined 37),
/// for the tests that read it with this version's defaults otherwise.
const OTHER_POINTS: [&str; 3] = [
    "calibrated-rounding:half-up",
    "valid-range:runtime-error",
    "argument-no-value:zero",
];

#[test]
fn a_calibrated_argument_is_inverted_to_encode() {
    // Contradictory 57: every normative text maps a calibrator from the
    // raw value to the engineering value, so encoding inverts it: 1 + 2 *
    // raw is 7 for raw 3, with no option.
    let text = commanded("Float", &poly(&[(1.0, 0), (2.0, 1)]));
    let m = runtime(&text, "");
    assert_eq!(sent(&m, Datum::Float(7.0)), Ok(vec![3]));
    assert_eq!(received(&m, &[3]), Ok("Float(7.0)".into()));
    // The defaults but for the other points A's type reaches.
    let m = Mission::read_from_with(
        numbered([text.as_bytes()]),
        &Resolutions::parse(OTHER_POINTS).unwrap(),
    )
    .unwrap();
    assert_eq!(sent(&m, Datum::Float(7.0)), Ok(vec![3]));
    let e = Resolutions::parse(["command-calibrator:direct"]).unwrap_err();
    assert!(
        e.to_string()
            .contains("command-calibrator is a departure from XTCE"),
        "{e}"
    );
    // Yamcs evaluates it on the engineering value: raw is 1 + 2 * 7.
    let m = yamcs(&text, "").unwrap();
    assert_eq!(sent(&m, Datum::Float(7.0)), Ok(vec![15]));
    assert_eq!(received(&m, &[15]), Ok("Float(7.0)".into()));
}

/// A mission with a meta-command C that sends parameter P, a float held
/// as an 8-bit unsigned integer, 1 + 2 times its raw value.
///
/// # Arguments
///
/// * `in_commands` - Whether P's type is in CommandMetaData, rather than
///                   TelemetryMetaData.
///
/// # Returns
///
/// The document.
fn command_parameter(in_commands: bool) -> String {
    let types = format!(
        r#"<ParameterTypeSet><FloatParameterType name="PT">
             <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>{}
             </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>
           </ParameterTypeSet>"#,
        poly(&[(1.0, 0), (2.0, 1)])
    );
    let c = command("C", "", r#"<ParameterRefEntry parameterRef="P"/>"#);
    let set = r#"<ParameterSet><Parameter name="P" parameterTypeRef="PT"/>
                 </ParameterSet>"#;
    let commands = format!("<MetaCommandSet>{c}</MetaCommandSet>");
    if in_commands {
        mission("", &format!("{types}{set}{commands}"))
    } else {
        mission(&format!("{types}{set}"), &commands)
    }
}

/// Encodes meta-command C with its parameter P set to a value.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `p` - P's value.
///
/// # Returns
///
/// The command's bytes.
///
/// # Errors
///
/// Why encoding failed, as text.
fn sent_parameter(m: &Mission, p: f64) -> Result<Vec<u8>, String> {
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut store = m.store();
    store
        .set(m.entry(c, "P").unwrap(), Datum::Float(p))
        .unwrap();
    let mut out = Buffer::with_capacity(8);
    m.pack(c, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

#[test]
fn a_command_parameter_types_calibrator_is_inverted_to_encode() {
    // A CommandMetaData parameter type's calibrator is inverted to encode
    // too, under --match-implementation command-calibrator:yamcs as well,
    // as Yamcs's reading was checked for argument types only.
    let text = command_parameter(true);
    let m = runtime(&text, "");
    assert_eq!(sent_parameter(&m, 7.0), Ok(vec![3]));
    let m = yamcs(&text, "").unwrap();
    assert_eq!(sent_parameter(&m, 7.0), Ok(vec![3]));
    // A TelemetryMetaData parameter type's is read by calibrator-inverse
    // instead (undefined 158): refused under reject, and inverted under
    // invert.
    let telemetry = command_parameter(false);
    let m = runtime(&telemetry, "calibrator-inverse:reject");
    let got = sent_parameter(&m, 7.0).unwrap_err();
    assert!(got.contains("calibrator-inverse:invert"), "{got}");
    let m = runtime(&telemetry, "calibrator-inverse:invert");
    assert_eq!(sent_parameter(&m, 7.0), Ok(vec![3]));
}

#[test]
fn a_calibrated_integer_argument_held_as_a_float_is_inverted_to_encode() {
    // Undefined 65, read as an integer argument in an integer encoding
    // is: its calibrator follows contradictory 57, not undefined 158.
    let float = r#"FloatDataEncoding sizeInBits="32""#;
    let linear = poly(&[(1.0, 0), (2.0, 1)]);
    let text = commanded_in("Integer", float, &linear);
    let one = 1f32.to_be_bytes().to_vec();
    let seven = 7f32.to_be_bytes().to_vec();
    // 1 + 2 * raw is 3 for raw 1.0.
    let m = runtime(&text, "");
    assert_eq!(sent(&m, Datum::Int(3)), Ok(one.clone()));
    assert_eq!(received(&m, &one), Ok("Int(3)".into()));
    // Yamcs: raw is 1 + 2 * 3.
    let m = yamcs(&text, "").unwrap();
    assert_eq!(sent(&m, Datum::Int(3)), Ok(seven.clone()));
    assert_eq!(received(&m, &seven), Ok("Int(3)".into()));
}

#[test]
fn yamcs_s_calibrator_need_not_invert_to_encode() {
    // Yamcs evaluates the curve to encode, so a square encodes, and
    // decoding, which inverts it, fails.
    let square = commanded("Float", &poly(&[(1.0, 2)]));
    let m = yamcs(&square, "").unwrap();
    assert_eq!(sent(&m, Datum::Float(3.0)), Ok(vec![9]));
    let got = received(&m, &[9]).unwrap_err();
    assert!(got.contains("invert"), "{got}");
    let m = runtime(&square, "");
    let got = sent(&m, Datum::Float(3.0)).unwrap_err();
    assert!(got.contains("invert"), "{got}");
    assert_eq!(received(&m, &[9]), Ok("Float(81.0)".into()));
}

#[test]
fn a_calibrator_that_is_its_own_inverse_is_read_either_way() {
    // 10 - x is its own inverse: on an integer, both readings give the
    // same bits.
    let int = commanded("Integer", &poly(&[(10.0, 0), (-1.0, 1)]));
    for m in [runtime(&int, ""), yamcs(&int, "").unwrap()] {
        assert_eq!(sent(&m, Datum::Int(3)), Ok(vec![7]));
        assert_eq!(received(&m, &[7]), Ok("Int(3)".into()));
    }
}

#[test]
fn a_calibrated_time_argument_is_not_read_as_yamcs_reads_it() {
    // tcs-xtce can't apply a time's scale to a curve read backwards.
    let text = commanded("RelativeTime", &poly(&[(1.0, 0), (2.0, 1)]));
    assert_eq!(resolved(&text, ""), Ok(()));
    let got = yamcs(&text, "").map(|_| ()).unwrap_err();
    assert!(got.contains("leave that option out"), "{got}");
}

/// A mission with a meta-command C whose one argument, A, is a float held
/// as an 8-bit unsigned integer, ten times its raw value, valid from 1 to
/// 5.
///
/// # Arguments
///
/// * `cal` - Whether A's type has the calibrator; without it, A is its
///           raw value.
///
/// # Returns
///
/// The document.
fn ranged(cal: bool) -> String {
    let cal = if cal {
        format!(
            "<DefaultCalibrator>{}</DefaultCalibrator>",
            poly(&[(10.0, 1)])
        )
    } else {
        String::new()
    };
    let c = command(
        "C",
        r#"<Argument name="A" argumentTypeRef="AT"/>"#,
        r#"<ArgumentRefEntry argumentRef="A"/>"#,
    );
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><FloatArgumentType name="AT">
               <IntegerDataEncoding sizeInBits="8">{cal}
               </IntegerDataEncoding><ValidRangeSet><ValidRange
               minInclusive="1" maxInclusive="5"/></ValidRangeSet>
               </FloatArgumentType></ArgumentTypeSet>
               <MetaCommandSet>{c}</MetaCommandSet>"#
        ),
    )
}

/// Gives what encoding or decoding gave as text, "outside" for a value
/// outside the range.
///
/// # Arguments
///
/// * `r` - What it gave.
///
/// # Returns
///
/// The text.
fn out<T: std::fmt::Debug>(r: Result<T, String>) -> String {
    match r {
        Ok(v) => format!("{v:?}"),
        Err(e) if e.contains("outside") => "outside".into(),
        Err(e) => e,
    }
}

#[test]
fn a_calibrated_valid_range_applies_to_the_calibrated_value() {
    // Contradictory 35: validRangeAppliesToCalibrated, true by default,
    // applies the range to the calibrated value: 3 is inside, and 30, raw
    // 3, outside. The default options read it so too, with no option.
    for m in [
        runtime(&ranged(true), ""),
        // The defaults but for the other points AT reaches.
        Mission::read_from_with(
            numbered([ranged(true).as_bytes()]),
            &Resolutions::parse(OTHER_POINTS).unwrap(),
        )
        .unwrap(),
    ] {
        assert_eq!(out(sent(&m, Datum::Float(3.0))), "[0]");
        assert_eq!(out(received(&m, &[3])), "outside");
    }
    let marked = ranged(true).replace(
        "<ValidRangeSet>",
        r#"<ValidRangeSet validRangeAppliesToCalibrated="true">"#,
    );
    let m = runtime(&marked, "");
    assert_eq!(out(sent(&m, Datum::Float(3.0))), "[0]");
    let e = Resolutions::parse(["valid-range-domain:raw"]).unwrap_err();
    assert!(
        e.to_string().contains("no issue 'valid-range-domain'"),
        "{e}"
    );
}

#[test]
fn a_raw_valid_range_applies_to_the_raw_value() {
    // validRangeAppliesToCalibrated="false": 30 is raw 3, inside; 70 is
    // raw 7, outside; 54 is raw 5.4, which the encoding rounds to 5,
    // inside. tcs-xtce 0 left such a range unchecked.
    let text = ranged(true).replace(
        "<ValidRangeSet>",
        r#"<ValidRangeSet validRangeAppliesToCalibrated="false">"#,
    );
    let m = runtime(&text, "");
    assert_eq!(out(sent(&m, Datum::Float(30.0))), "[3]");
    assert_eq!(out(sent(&m, Datum::Float(54.0))), "[5]");
    assert_eq!(out(sent(&m, Datum::Float(70.0))), "outside");
    assert_eq!(out(received(&m, &[3])), "\"Float(30.0)\"");
    assert_eq!(out(received(&m, &[7])), "outside");
    // Without a calibrator the raw value is the calibrated one, and the
    // range is checked as soon as the value is set.
    let plain = ranged(false).replace(
        "<ValidRangeSet>",
        r#"<ValidRangeSet validRangeAppliesToCalibrated="false">"#,
    );
    let m = runtime(&plain, "");
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut store = m.store();
    assert_eq!(
        store.set(m.argument(c, "A").unwrap(), Datum::Float(7.0)),
        Err(SetError::OutOfRange)
    );
}

/// A MathOperationCalibrator giving the raw value modulo a constant.
///
/// # Arguments
///
/// * `divisor` - The constant.
///
/// # Returns
///
/// The calibrator.
fn modulo(divisor: &str) -> String {
    format!(
        "<MathOperationCalibrator>{RAW_X}<ValueOperand>\
         {divisor}</ValueOperand><Operator>%</Operator>\
         </MathOperationCalibrator>"
    )
}

/// A MathOperationCalibrator applying a bitwise operator to the raw value
/// and a constant.
///
/// # Arguments
///
/// * `op`    - The operator, escaped for XML.
/// * `value` - The constant.
///
/// # Returns
///
/// The calibrator.
fn bitwise(op: &str, value: &str) -> String {
    format!(
        "<MathOperationCalibrator>{RAW_X}<ValueOperand>\
         {value}</ValueOperand><Operator>{op}</Operator>\
         </MathOperationCalibrator>"
    )
}

#[test]
fn bitwise_signed_rejects_operands_that_may_be_negative() {
    // Undefined 47: X's raw value is unsigned, so at least zero; a
    // negative constant may not be used with a bitwise operator.
    let reject = "bitwise-signed:reject";
    for op in ["&lt;&lt;", "&gt;&gt;", "&amp;", "|", "xor"] {
        assert_rejects(
            &calibrated(&bitwise(op, "-1")),
            &calibrated(&bitwise(op, "1")),
            reject,
        );
    }
    // ~ of a raw value at least zero is allowed; of a negative one not.
    let not = format!(
        "<MathOperationCalibrator>{RAW_X}\
         <Operator>~</Operator></MathOperationCalibrator>"
    );
    let flags = "bitwise-signed:reject,complement:bitwise";
    assert_eq!(resolved(&calibrated(&not), flags), Ok(()));
    let neg = "<MathOperationCalibrator><ValueOperand>-1</ValueOperand>\
               <Operator>~</Operator></MathOperationCalibrator>";
    assert!(resolved(&calibrated(neg), flags).is_err());
    // &, |, xor and >> of operands at least zero are at least zero, so a
    // bitwise operator after one is allowed; << may make one negative.
    let chained = |first: &str| {
        format!(
            "<MathOperationCalibrator>{RAW_X}\
             <ValueOperand>3</ValueOperand><Operator>{first}</Operator>\
             <ValueOperand>1</ValueOperand><Operator>&amp;</Operator>\
             </MathOperationCalibrator>"
        )
    };
    for op in ["&amp;", "|", "xor", "&gt;&gt;"] {
        assert_eq!(resolved(&calibrated(&chained(op)), reject), Ok(()));
    }
    assert!(resolved(&calibrated(&chained("&lt;&lt;")), reject).is_err());
    // A parameter's value may be of either sign; so may a signed raw
    // value.
    let param = "<MathOperationCalibrator><ParameterInstanceRefOperand \
                 parameterRef=\"X\"/><ValueOperand>3</ValueOperand>\
                 <Operator>&amp;</Operator></MathOperationCalibrator>";
    let got = resolved(&calibrated(param), reject).unwrap_err();
    assert!(got.contains("may be of either sign"), "{got}");
    let signed = typed(
        &format!(
            r#"<FloatParameterType name="F"><IntegerDataEncoding
               sizeInBits="8" encoding="twosComplement"><DefaultCalibrator>
               {}</DefaultCalibrator></IntegerDataEncoding>
               </FloatParameterType>"#,
            bitwise("&amp;", "3")
        ),
        "F",
    );
    assert!(resolved(&signed, reject).is_err());
    assert_eq!(resolved(&signed, "bitwise-signed:twos-complement"), Ok(()));
}

/// A mission whose packet P holds U, an 8-bit unsigned integer whose
/// calibrator subtracts 100, so that its value may be negative and its raw
/// value may not; S, an 8-bit two's complement integer; D, an 8-bit
/// packedBCD integer; and Y, whose MathOperationCalibrator is `operand`
/// `&` 3. With `algorithm`, a MathAlgorithm, which U triggers, computes
/// A, whose encoding is unsigned, as `algorithm` `&` 3.
///
/// # Arguments
///
/// * `operand`   - The calibrator's operand's XML.
/// * `algorithm` - The MathAlgorithm's operand's XML; `None` for no
///                 MathAlgorithm and no A.
///
/// # Returns
///
/// The document.
fn bitwise_operands(operand: &str, algorithm: Option<&str>) -> String {
    let (a, alg) = match algorithm {
        Some(x) => (
            r#"<Parameter name="A" parameterTypeRef="I"/>"#.to_string(),
            format!(
                r#"<AlgorithmSet><MathAlgorithm name="M">
                   <MathOperation outputParameterRef="A">{x}
                   <ValueOperand>3</ValueOperand><Operator>&amp;</Operator>
                   <TriggerSet><OnParameterUpdateTrigger parameterRef="U"/>
                   </TriggerSet></MathOperation></MathAlgorithm>
                   </AlgorithmSet>"#
            ),
        ),
        None => (String::new(), String::new()),
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <FloatParameterType name="U"><IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><PolynomialCalibrator>
              <Term coefficient="-100" exponent="0"/>
              <Term coefficient="1" exponent="1"/>
            </PolynomialCalibrator></DefaultCalibrator>
          </IntegerDataEncoding></FloatParameterType>
          <IntegerParameterType name="S" signed="true"><IntegerDataEncoding
            sizeInBits="8" encoding="twosComplement"/>
          </IntegerParameterType>
          <IntegerParameterType name="D" signed="false"><IntegerDataEncoding
            sizeInBits="8" encoding="packedBCD"/>
          </IntegerParameterType>
          <IntegerParameterType name="I" signed="false"><IntegerDataEncoding
            sizeInBits="8"/>
          </IntegerParameterType>
          <FloatParameterType name="F"><IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><MathOperationCalibrator>{operand}
              <ValueOperand>3</ValueOperand><Operator>&amp;</Operator>
            </MathOperationCalibrator></DefaultCalibrator>
          </IntegerDataEncoding></FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="U" parameterTypeRef="U"/>
          <Parameter name="S" parameterTypeRef="S"/>
          <Parameter name="D" parameterTypeRef="D"/>
          {a}
          <Parameter name="Y" parameterTypeRef="F"/>
        </ParameterSet>
        <ContainerSet><SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="U"/>
          <ParameterRefEntry parameterRef="S"/>
          <ParameterRefEntry parameterRef="D"/>
          <ParameterRefEntry parameterRef="Y"/>
        </EntryList></SequenceContainer></ContainerSet>
        {alg}"#
        ),
        "",
    )
}

/// A ParameterInstanceRefOperand naming a parameter.
///
/// # Arguments
///
/// * `name` - The parameter's name.
/// * `raw`  - Whether it reads the raw value (useCalibratedValue false).
///
/// # Returns
///
/// The operand's XML.
fn instance(name: &str, raw: bool) -> String {
    let calibrated = if raw {
        r#" useCalibratedValue="false""#
    } else {
        ""
    };
    format!(
        r#"<ParameterInstanceRefOperand parameterRef="{name}"{calibrated}/>"#
    )
}

#[test]
fn bitwise_signed_takes_an_unsigned_raw_value() {
    // Undefined 47: the raw value of a parameter whose encoding is
    // unsigned is at least zero, whatever its calibrated value is.
    let doc = bitwise_operands(&instance("U", true), None);
    assert_eq!(resolved(&doc, "bitwise-signed:reject"), Ok(()));
}

#[test]
fn bitwise_signed_takes_a_packed_bcd_raw_value() {
    // Undefined 47: BCD and packedBCD digits make no negative number.
    let doc = bitwise_operands(&instance("D", true), None);
    let flags = "bitwise-signed:reject,bcd-size:nibbles";
    assert_eq!(resolved(&doc, flags), Ok(()));
}

#[test]
fn bitwise_signed_refuses_a_signed_raw_value() {
    // Undefined 47: a two's complement raw value may be negative.
    let doc = bitwise_operands(&instance("S", true), None);
    let got = resolved(&doc, "bitwise-signed:reject").unwrap_err();
    assert!(got.contains("(undefined 47)"), "{got}");
}

#[test]
fn bitwise_signed_refuses_a_calibrated_value() {
    // Undefined 47: U's calibrated value, its raw value less 100, may be
    // negative though its encoding is unsigned.
    let doc = bitwise_operands(&instance("U", false), None);
    let got = resolved(&doc, "bitwise-signed:reject").unwrap_err();
    assert!(got.contains("(undefined 47)"), "{got}");
}

#[test]
fn bitwise_signed_refuses_an_algorithm_output() {
    // Undefined 47: an algorithm, not decoding, gives A its value, so its
    // unsigned encoding says nothing of the value's sign.
    let one = "<ValueOperand>1</ValueOperand>";
    let doc = bitwise_operands(&instance("A", true), Some(one));
    let flags = "bitwise-signed:reject,algorithm-output:typed";
    let got = resolved(&doc, flags).unwrap_err();
    assert!(got.contains("(undefined 47)"), "{got}");
}

#[test]
fn bitwise_signed_takes_an_unsigned_raw_value_in_an_algorithm() {
    // Undefined 47: a MathAlgorithm's operands are known as a
    // calibrator's are.
    let one = "<ValueOperand>1</ValueOperand>";
    let doc = bitwise_operands(one, Some(&instance("U", true)));
    let flags = "bitwise-signed:reject,algorithm-output:typed";
    assert_eq!(resolved(&doc, flags), Ok(()));
}

#[test]
fn bitwise_signed_refuses_a_calibrated_value_in_an_algorithm() {
    // Undefined 47: U's calibrated value may be negative.
    let one = "<ValueOperand>1</ValueOperand>";
    let doc = bitwise_operands(one, Some(&instance("U", false)));
    let flags = "bitwise-signed:reject,algorithm-output:typed";
    let got = resolved(&doc, flags).unwrap_err();
    assert!(got.contains("(undefined 47)"), "{got}");
}

#[test]
fn modulo_sign_knows_an_unsigned_raw_value() {
    // Contradictory 30: U's raw value and 3 are both at least zero, so
    // floored and truncated % agree; U's calibrated value may be negative.
    let modulo = |operand: &str| {
        bitwise_operands(operand, None)
            .replace("<Operator>&amp;</Operator>", "<Operator>%</Operator>")
    };
    let reject = "modulo-sign:reject";
    assert_eq!(resolved(&modulo(&instance("U", true)), reject), Ok(()));
    let got = resolved(&modulo(&instance("U", false)), reject).unwrap_err();
    assert!(got.contains("(contradictory 30)"), "{got}");
}

#[test]
fn modulo_sign_rejects_operands_that_may_differ_in_sign() {
    // Contradictory 30: floored and truncated agree where the operands
    // are of one sign. X's raw value is unsigned, so at least zero.
    let reject = "modulo-sign:reject";
    assert_rejects(
        &calibrated(&modulo("-3")),
        &calibrated(&modulo("3")),
        reject,
    );
    // abs keeps a sign known; a parameter's value may be of either sign.
    let abs = format!(
        "<MathOperationCalibrator>{RAW_X}\
         <ValueOperand>-3</ValueOperand><Operator>abs</Operator>\
         <Operator>%</Operator></MathOperationCalibrator>"
    );
    assert_eq!(resolved(&calibrated(&abs), reject), Ok(()));
    let param = "<MathOperationCalibrator><ParameterInstanceRefOperand \
                 parameterRef=\"X\"/><ValueOperand>3</ValueOperand>\
                 <Operator>%</Operator></MathOperationCalibrator>";
    let got = resolved(&calibrated(param), reject).unwrap_err();
    assert!(got.contains("may be of either sign"), "{got}");
    // A signed raw value may be negative.
    let signed = typed(
        &format!(
            r#"<FloatParameterType name="F"><IntegerDataEncoding
               sizeInBits="8" encoding="twosComplement"><DefaultCalibrator>
               {}</DefaultCalibrator></IntegerDataEncoding>
               </FloatParameterType>"#,
            modulo("3")
        ),
        "F",
    );
    assert!(resolved(&signed, reject).is_err());
    // The run-time codec: raw 7 % -3 is -2 floored, 1 truncated, 1
    // Euclidean.
    let text = calibrated(&modulo("-3"));
    for (flags, want) in [
        ("modulo-sign:floored", "Float(-2.0)"),
        ("modulo-sign:truncated", "Float(1.0)"),
        ("modulo-sign:euclidean", "Float(1.0)"),
    ] {
        let m = runtime(&text, flags);
        assert_eq!(decoded(&m, &[7]), Ok(want.into()), "{flags}");
    }
}

/// A MathOperationCalibrator giving the raw value's negation modulo a
/// constant, the raw value being unsigned, so that the dividend is at
/// most zero.
///
/// # Arguments
///
/// * `divisor` - The constant.
///
/// # Returns
///
/// The calibrator.
fn negated_modulo(divisor: &str) -> String {
    format!(
        "<MathOperationCalibrator><ValueOperand>0</ValueOperand>\
         {RAW_X}<Operator>-</Operator><ValueOperand>\
         {divisor}</ValueOperand><Operator>%</Operator>\
         </MathOperationCalibrator>"
    )
}

#[test]
fn modulo_sign_rejects_two_negative_operands() {
    // Contradictory 30: with a dividend and a divisor both at most zero,
    // floored and truncated agree but Euclidean doesn't, so reject
    // refuses them; a positive divisor is refused as before.
    let reject = "modulo-sign:reject";
    let got = resolved(&calibrated(&negated_modulo("-3")), reject).unwrap_err();
    assert!(got.contains("(contradictory 30)"), "{got}");
    assert!(got.contains("Euclidean"), "{got}");
    assert!(resolved(&calibrated(&negated_modulo("3")), reject).is_err());
    // Two negative constants are refused too.
    let constants = "<MathOperationCalibrator><ValueOperand>-7\
                     </ValueOperand><ValueOperand>-3</ValueOperand>\
                     <Operator>%</Operator></MathOperationCalibrator>";
    assert!(resolved(&calibrated(constants), reject).is_err());
    // A zero dividend gives zero under every reading.
    let zero = "<MathOperationCalibrator><ValueOperand>0</ValueOperand>\
                <ValueOperand>-3</ValueOperand><Operator>%</Operator>\
                </MathOperationCalibrator>";
    assert_eq!(resolved(&calibrated(zero), reject), Ok(()));
    // The run-time codec: -7 % -3 is -1 floored and truncated, and 2
    // Euclidean.
    let text = calibrated(&negated_modulo("-3"));
    for (flags, want) in [
        ("modulo-sign:floored", "Float(-1.0)"),
        ("modulo-sign:truncated", "Float(-1.0)"),
        ("modulo-sign:euclidean", "Float(2.0)"),
    ] {
        let m = runtime(&text, flags);
        assert_eq!(decoded(&m, &[7]), Ok(want.into()), "{flags}");
    }
}

/// A mission whose parameter X counts under `--resolve-open
/// calibrated-self:previous-value`: its MathOperationCalibrator adds 1 to
/// an operand naming X's previous calibrated value (ambiguous 23).
///
/// # Arguments
///
/// * `initial` - The attribute giving F, X's type, an initialValue, or
///               "" for none.
/// * `operand` - The operand, as XML.
///
/// # Returns
///
/// The document.
fn counting(initial: &str, operand: &str) -> String {
    typed(
        &format!(
            r#"<FloatParameterType name="F" sizeInBits="64"{initial}>
                 <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                   <MathOperationCalibrator>{operand}
                     <ValueOperand>1</ValueOperand><Operator>+</Operator>
                   </MathOperationCalibrator>
                 </DefaultCalibrator></IntegerDataEncoding>
               </FloatParameterType>"#
        ),
        "F",
    )
}

/// Reads a document into the run-time codec.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` values.
///
/// # Returns
///
/// The mission, or why it was refused, as text.
fn previous_runtime(text: &str, flags: &[&str]) -> Result<Mission, String> {
    let r = Resolutions::parse(flags.iter().copied()).unwrap();
    Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .map_err(|e| e.to_string())
}

/// Decodes three packets of container P, each with the current value
/// table, committing each that decodes.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// X's value from each, or the kind of error that stopped it.
fn counted(m: &Mission) -> Vec<Result<f64, &'static str>> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), "/Sat/X").unwrap();
    let cvt = m.cvt().unwrap();
    let mut out = Vec::new();
    for raw in [0u8, 9, 200] {
        let mut s = m.scratch();
        let got = m.unpack_with(p, &[raw], &cvt.read().unwrap(), &mut s);
        if let Err(e) = got {
            out.push(Err(match e {
                RunError::Packet(p) => p.error.kind(),
                e => panic!("{e}"),
            }));
            continue;
        }
        cvt.commit(&s, Time(0)).unwrap();
        let mut store = m.store();
        store.commit(&s).unwrap();
        match store.get(x) {
            Some(Datum::Float(v)) => out.push(Ok(v)),
            v => panic!("X: a float, not {v:?}"),
        }
    }
    out
}

/// The readings the counting missions are read with.
const PREVIOUS: [&str; 2] = [
    "calibrated-self:previous-value",
    "calibrated-rounding:half-up",
];

#[test]
fn previous_value_reads_the_value_calibrated_for_the_previous_instance() {
    // Each value is the previous one plus 1, from F's initialValue, 10;
    // the raw value isn't read. The ParameterInstanceRefOperand naming
    // X's own calibrated value reads it too.
    for operand in [
        "<ThisParameterOperand/>",
        r#"<ParameterInstanceRefOperand parameterRef="X"/>"#,
    ] {
        let text = counting(r#" initialValue="10""#, operand);
        let m = previous_runtime(&text, &PREVIOUS)
            .unwrap_or_else(|e| panic!("{operand}: {e}"));
        assert_eq!(counted(&m), [Ok(11.0), Ok(12.0), Ok(13.0)], "{operand}");
    }
}

#[test]
fn previous_value_without_an_initial_value_follows_its_point() {
    // With no initialValue the first instance has no previous value:
    // no-value-yet-calibrator's reject, the default, refuses the document
    // (undefined 129), naming the fix.
    let text = counting("", "<ThisParameterOperand/>");
    let got = previous_runtime(&text, &PREVIOUS).unwrap_err();
    assert!(got.contains("no-value-yet-calibrator:reject"), "{got}");
    assert!(got.contains("initialValue"), "{got}");
    // packet-error fails the packet, which commits nothing, so the next
    // fails too.
    let mut flags = PREVIOUS.to_vec();
    flags.push("no-value-yet-calibrator:packet-error");
    let m = previous_runtime(&text, &flags).unwrap();
    assert_eq!(counted(&m), [Err("NoValueYet"); 3]);
}

#[test]
fn previous_value_needs_the_table() {
    // The functions that take no table refuse P, naming those that do.
    let text = counting(r#" initialValue="10""#, "<ThisParameterOperand/>");
    let m = previous_runtime(&text, &PREVIOUS).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut s = m.scratch();
    let e = m.unpack(p, &[0], &mut s).unwrap_err();
    assert!(m.describe(&e).contains("unpack_with"), "{}", m.describe(&e));
}

#[test]
fn previous_value_of_a_parameter_held_twice_is_refused() {
    // Which copy is the previous instance depends on instance-zero, which
    // isn't built for it yet: refused in every codec, as not supported.
    let text = counting(r#" initialValue="10""#, "<ThisParameterOperand/>")
        .replace(
            r#"<ParameterRefEntry parameterRef="X"/>"#,
            r#"<ParameterRefEntry parameterRef="X"/>
               <ParameterRefEntry parameterRef="X"/>"#,
        );
    let got = previous_runtime(&text, &PREVIOUS).unwrap_err();
    assert!(got.contains("more than once"), "{got}");
}

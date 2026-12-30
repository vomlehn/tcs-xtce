//! Tests of a packet whose value of a parameter whose ParameterProperties
//! give dataSource constant differs from its current value, its
//! initialValue (undefined 176, `--resolve-open constant-changed`), on
//! `tests/mission/constant-changed.xtce` and documents made here: by
//! default, decoding fails with Changed, naming the parameter, the
//! packet's value and the initialValue, for each kind of value, in the
//! run-time codec and in the generated Rust, C and Python; under
//! `update`, the packet's value is delivered, as tcs-xtce 0 did; under
//! `--match-implementation constant-changed:yamcs`, it is delivered too,
//! as Yamcs delivers it. An aggregate initialValue that gives only some
//! members has each member it gives checked; a float initialValue is
//! compared rounded to its encoding, IEEE 754 or MILSTD_1750A; -0.0 and
//! NaN are compared by their texts. A constant with no initialValue is
//! rejected under `constant-no-initial:reject`, the default, and left
//! unchecked under `unchecked`. An initialValue that leaves a member of
//! an array's element without a value, a float initialValue outside what
//! its encoding holds, and a calibrated float's that its 32-bit encoding
//! can't hold exactly are refused as not supported yet under the default,
//! and read under the others. The Makefile generates the Rust; the C and
//! the Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with the default, `runtime-error`.
#[path = "mission/constant_changed.rs"]
mod kc;

use support::{run_c, run_python, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{Packet, PacketError, FOUND_MAX};
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{command, compile_with, mission, try_compile_with, Options};

/// The point's tag.
const TAG: &str = "constant-changed";

/// The readings the mission's types need: a fixed-size string's padding
/// kept (contradictory 73), a boolean's value read as an xs:boolean
/// (ambiguous 22), a value no label lists refused at run time (undefined
/// 13), and an entry left out giving no value (undefined 37); the reading
/// that leaves KN, a constant with no initialValue, unchecked (undefined
/// 176); and the ones that take KH's, KO's and KZ's calibrators back to
/// their raw values (undefined 158), rounding half up (undefined 14).
const OTHERS: &str = "string-fixed-padding:keep-padding,boolean-value:boolean,\
                      unlisted-enum:runtime-error,absent-initial:absent,\
                      constant-no-initial:unchecked,calibrator-inverse:invert,\
                      calibrated-rounding:half-up";

/// The reading that delivers the packet's value.
const UPDATE: &str = "constant-changed:update";

/// The value of `--match-implementation` that reads the point as Yamcs
/// does.
const YAMCS: &str = "constant-changed:yamcs";

/// Each container of the mission, a packet of it holding its constant's
/// initialValue, a packet holding another value, the constant or member
/// that differs, the canonical text of the other value and that of the
/// initialValue. Partial's packets differ in Lo, which isn't checked, as
/// well; Nested's in A.Hi, which isn't checked either. Flt32 and Mil32
/// hold 0.1 rounded to their encodings, then the next value up. Cal32 and
/// CalMil hold the raw value of 0.1 through the calibrator 1 + 2x, -0.45,
/// rounded to their encodings, then the next value up, which calibrate to
/// the values given. CalInt holds 3, the raw value of 7 through a spline
/// of slope 2.5, which calibrates to 7.5, held as 8, then 2, which
/// calibrates to 5.
const CASES: [(&str, &str, &str, &str, &str, &str); 16] = [
    ("Int", "0105", "0107", "KI", "7", "5"),
    (
        "Flt",
        "013ff8000000000000",
        "014004000000000000",
        "KF",
        "2.5",
        "1.5",
    ),
    ("Str", "01616263", "01616264", "KS", "\"abd\"", "\"abc\""),
    ("Bool", "0101", "0100", "KB", "false", "true"),
    ("Enum", "0101", "0100", "KE", "OFF", "ON"),
    ("Bin", "010102", "010103", "KX", "0x0103", "0x0102"),
    (
        "Agg",
        "010102",
        "010103",
        "KA",
        "{lo=1, hi=3}",
        "{lo=1, hi=2}",
    ),
    ("Arr", "010102", "010103", "KR", "[1, 3]", "[1, 2]"),
    ("Cond", "0109", "0108", "KC", "8", "9"),
    ("Partial", "010702", "010803", "KP.Hi", "3", "2"),
    ("Nested", "01010904", "01020804", "KQ.A.Lo", "2", "1"),
    (
        "Flt32",
        "013dcccccd",
        "013dccccce",
        "KG",
        "0.10000000894069672",
        "0.10000000149011612",
    ),
    (
        "Mil32",
        "01666666fd",
        "01666667fd",
        "KM",
        "0.10000000894069672",
        "0.09999999403953552",
    ),
    (
        "Cal32",
        "01bee66666",
        "01bee66667",
        "KH",
        "0.09999996423721313",
        "0.10000002384185791",
    ),
    (
        "CalMil",
        "018ccccdff",
        "018cccceff",
        "KO",
        "0.10000014305114746",
        "0.10000002384185791",
    ),
    ("CalInt", "0103", "0102", "KZ", "5", "8"),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/constant-changed.xtce"))
        .unwrap()
}

/// Reads a document into the run-time codec.
///
/// # Arguments
///
/// * `text`     - The document.
/// * `flags`    - The readings, as `issue:resolution` separated by commas.
/// * `matching` - The departures copied, as `--match-implementation`
///                gives them; empty for none.
///
/// # Returns
///
/// The mission.
fn runtime_of(text: &str, flags: &str, matching: &str) -> dynxtce::Mission {
    // An empty item is refused, as --resolve-open refuses one.
    let mut r =
        Resolutions::parse(flags.split(',').filter(|f| !f.is_empty())).unwrap();
    if !matching.is_empty() {
        r.match_implementations([matching]).unwrap();
    }
    dynxtce::Mission::read_from_with([("kc.xtce", text.as_bytes())], &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Reads the mission into the run-time codec.
///
/// # Arguments
///
/// * `flags`    - The readings beside [`OTHERS`], each `issue:resolution`
///                and a comma before it; empty for none.
/// * `matching` - The departures copied, as `--match-implementation`
///                gives them; empty for none.
///
/// # Returns
///
/// The mission.
fn runtime(flags: &str, matching: &str) -> dynxtce::Mission {
    runtime_of(&doc(), &format!("{OTHERS}{flags}"), matching)
}

/// Unpacks a container in the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `name`  - The container's path.
/// * `bytes` - The packet, as hex.
///
/// # Returns
///
/// `ok`, or `error`, the kind of the error and its message.
fn unpack(m: &dynxtce::Mission, name: &str, bytes: &str) -> String {
    let p = m.container(m.top(), name).unwrap();
    let mut scratch = m.scratch();
    match m.unpack(p, &unhex(bytes), &mut scratch) {
        Ok(_) => "ok".into(),
        Err(e @ dynxtce::RunError::Packet(_)) => {
            let dynxtce::RunError::Packet(p) = &e else {
                unreachable!("a Packet error")
            };
            format!("error {}: {}", p.kind(), m.describe(&e))
        }
        Err(e) => panic!("{name}: {e}"),
    }
}

/// Unpacks a container in the run-time codec and gives a value it holds.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `name`  - The container's path.
/// * `bytes` - The packet, as hex.
/// * `param` - The parameter's path.
///
/// # Returns
///
/// The parameter's value, as its Datum's Debug writes it.
fn value(m: &dynxtce::Mission, name: &str, bytes: &str, param: &str) -> String {
    let p = m.container(m.top(), name).unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &unhex(bytes), &mut scratch)
        .unwrap_or_else(|e| panic!("{name}: {}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let x = m.parameter(m.top(), param).unwrap();
    format!("{:?}", store.get(x))
}

/// Reads a document, which must be refused as unsupported.
///
/// # Arguments
///
/// * `text` - The document.
/// * `opts` - How to read it.
///
/// # Returns
///
/// Why, as the command line words it.
///
/// # Panics
///
/// If it is read, or refused otherwise than as unsupported.
fn refused(text: &str, opts: &Options) -> String {
    match try_compile_with(&[text], opts) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("read, but should be refused"),
    }
}

/// The options of Yamcs's reading.
///
/// # Returns
///
/// This version's defaults, with [`YAMCS`].
fn yamcs() -> Options {
    Options {
        matching: vec![YAMCS],
        current: true,
        ..Options::default()
    }
}

/// A document of one parameter `K` of type `ty`, whose ParameterProperties
/// give dataSource constant, which container `P` holds alone.
///
/// # Arguments
///
/// * `types`   - The ParameterTypeSet's content.
/// * `ty`      - K's type.
/// * `initial` - K's initialValue attribute, `initialValue="..."`, or
///               nothing for none.
///
/// # Returns
///
/// The document.
fn one(types: &str, ty: &str, initial: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>{types}</ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="K" parameterTypeRef="{ty}" {initial}>
                   <ParameterProperties dataSource="constant"/>
                 </Parameter>
               </ParameterSet>
               <ContainerSet><SequenceContainer name="P"><EntryList>
                 <ParameterRefEntry parameterRef="K"/>
               </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// An unsigned 8-bit integer type, `U8`.
const U8: &str = r#"<IntegerParameterType name="U8" signed="false">
    <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#;

#[test]
fn each_kind_of_value_decodes_when_it_is_its_initial_value() {
    let m = runtime("", "");
    for (name, same, _, _, _, _) in CASES {
        let got = unpack(&m, &format!("/Kc/{name}"), same);
        assert_eq!(got, "ok", "{name}");
    }
    // Cond leaves KC out where T isn't 1: nothing to compare.
    assert_eq!(unpack(&m, "/Kc/Cond", "00"), "ok");
    let long = format!("01{}", "61".repeat(64));
    assert_eq!(unpack(&m, "/Kc/Long", &long), "ok");
}

#[test]
fn the_default_fails_on_each_kind_of_value_that_differs() {
    let m = runtime("", "");
    for (name, _, other, param, found, expected) in CASES {
        let got = unpack(&m, &format!("/Kc/{name}"), other);
        for part in [
            "error Changed: ".to_string(),
            format!("the packet holds {found} for {param}, but"),
            format!("{param} is held constant: its parameter's"),
            format!(
                "its current value, from the parameter's initialValue, is \
                 {expected}:"
            ),
            "(undefined 176)".into(),
            // The run-time codec names settings in the library's terms.
            format!("[\"{TAG}:runtime-error\"]) refuses"),
            format!("[\"{UPDATE}\"]) to take"),
        ] {
            assert!(got.contains(&part), "{name}: {part}: {got}");
        }
    }
}

#[test]
fn a_long_value_is_cut_in_the_message() {
    let m = runtime("", "");
    let got = unpack(&m, "/Kc/Long", &format!("01{}", "62".repeat(64)));
    // The quote and 59 b's, the error's FOUND_MAX bytes, then the cut.
    let cut = format!("\"{}...", "b".repeat(FOUND_MAX - 1));
    assert!(
        got.contains(&format!("the packet holds {cut} for KL")),
        "{got}"
    );
    let whole = format!("\"{}\"", "a".repeat(64));
    assert!(got.contains(&format!("is {whole}:")), "{got}");
}

#[test]
fn a_telemetered_parameter_with_an_initial_value_is_no_part_of_it() {
    let m = runtime("", "");
    assert_eq!(unpack(&m, "/Kc/Tele", "0107"), "ok");
    assert_eq!(value(&m, "/Kc/Tele", "0107", "/Kc/TI"), "Some(Int(7))");
}

#[test]
fn update_delivers_the_packets_value() {
    for flags in [",constant-changed:update", ",constant-changed:tcsxtce-0"] {
        let m = runtime(flags, "");
        for (name, _, other, _, _, _) in CASES {
            let got = unpack(&m, &format!("/Kc/{name}"), other);
            assert_eq!(got, "ok", "{flags}: {name}");
        }
        assert_eq!(
            value(&m, "/Kc/Int", "0107", "/Kc/KI"),
            "Some(Int(7))",
            "{flags}"
        );
    }
    // tcs-xtce 0 never read dataSource, and delivered the packet's value.
    let m = runtime_of(&doc(), "all:tcsxtce-0", "");
    assert_eq!(value(&m, "/Kc/Int", "0107", "/Kc/KI"), "Some(Int(7))");
}

#[test]
fn yamcs_delivers_the_packets_value() {
    let m = runtime("", YAMCS);
    for (name, _, other, _, _, _) in CASES {
        assert_eq!(unpack(&m, &format!("/Kc/{name}"), other), "ok", "{name}");
    }
    assert_eq!(value(&m, "/Kc/Int", "0107", "/Kc/KI"), "Some(Int(7))");
}

#[test]
fn the_point_and_yamcs_cannot_both_be_given() {
    let mut r = Resolutions::parse([UPDATE]).unwrap();
    let e = r.match_implementations([YAMCS]).unwrap_err();
    assert!(e.to_string().contains("too: give it to one of them"), "{e}");
    let mut r = Resolutions::default();
    r.match_implementations([YAMCS]).unwrap();
    assert_eq!(r.departs(TAG), Some("keep-first"));
    assert_eq!(Resolutions::default().get(TAG), "runtime-error");
}

#[test]
fn a_constant_in_a_command_is_checked_when_it_is_decoded() {
    let tm = format!(
        r#"<ParameterTypeSet>{U8}</ParameterTypeSet>
           <ParameterSet><Parameter name="K" parameterTypeRef="U8"
             initialValue="5"><ParameterProperties dataSource="constant"/>
           </Parameter></ParameterSet>"#
    );
    let tc = format!(
        "<MetaCommandSet>{}</MetaCommandSet>",
        command("C", "", r#"<ParameterRefEntry parameterRef="K"/>"#)
    );
    let m = runtime_of(&mission(&tm, &tc), "absent-initial:absent", "");
    let cmd = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    assert!(m.unpack(cmd, &[5], &mut scratch).is_ok());
    let e = m.unpack(cmd, &[6], &mut scratch).unwrap_err();
    let got = m.describe(&e);
    assert!(got.contains("the packet holds 6 for K,"), "{got}");
    assert!(got.contains("(undefined 176)"), "{got}");
}

#[test]
fn a_constant_in_segments_is_checked_once_it_is_whole() {
    let types = r#"<IntegerParameterType name="U16" signed="false">
        <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>"#;
    let text = mission(
        &format!(
            r#"<ParameterTypeSet>{types}</ParameterTypeSet>
               <ParameterSet><Parameter name="K" parameterTypeRef="U16"
                 initialValue="258">
                 <ParameterProperties dataSource="constant"/>
               </Parameter></ParameterSet>
               <ContainerSet><SequenceContainer name="P"><EntryList>
                 <ParameterSegmentRefEntry parameterRef="K"
                   sizeInBits="8"/>
                 <ParameterSegmentRefEntry parameterRef="K"
                   sizeInBits="8"/>
               </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    );
    let m = runtime_of(&text, "segment-order:msb-first", "");
    assert_eq!(unpack(&m, "/Sat/P", "0102"), "ok");
    let got = unpack(&m, "/Sat/P", "0103");
    assert!(got.starts_with("error Changed: "), "{got}");
    assert!(got.contains("the packet holds 259 for K,"), "{got}");
}

#[test]
fn a_constant_with_no_initial_value_is_rejected_by_default() {
    let text = one(U8, "U8", "");
    let got = refused(&text, &Options::current(""));
    for part in [
        "container /Sat/P: entry 1, a ParameterRefEntry of K places \
         parameter /Sat/K, whose ParameterProperties give \
         dataSource=\"constant\", and which has no initialValue",
        "--resolve-open constant-changed:runtime-error a packet's value",
        "(undefined 176)",
        "--resolve-open constant-no-initial:reject",
        "give constant-no-initial its other resolution, unchecked",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    compile_with(&[&text], &Options::current(UPDATE));
    compile_with(&[&text], &yamcs());
    compile_with(&[&text], &Options::current("constant-no-initial:unchecked"));
    let m = runtime_of(&text, "constant-no-initial:tcsxtce-0", "");
    assert_eq!(unpack(&m, "/Sat/P", "07"), "ok");
}

#[test]
fn unchecked_delivers_each_packets_value_of_a_constant_with_none() {
    let m = runtime("", "");
    for x in ["07", "09"] {
        assert_eq!(
            value(&m, "/Kc/NoInit", &format!("01{x}"), "/Kc/KN"),
            format!("Some(Int({}))", u8::from_str_radix(x, 16).unwrap())
        );
    }
    assert!(kc::NoInit::decode(&unhex("0107")).is_ok());
    assert!(kc::NoInit::decode(&unhex("0109")).is_ok());
}

#[test]
fn only_the_members_an_initial_value_gives_are_checked() {
    let m = runtime("", "");
    // KP's Lo and KQ's A.Hi aren't checked, whatever they hold.
    assert_eq!(unpack(&m, "/Kc/Partial", "01ff02"), "ok");
    assert_eq!(unpack(&m, "/Kc/Nested", "0101ff04"), "ok");
    // KQ's B is checked as well as its A.Lo.
    let got = unpack(&m, "/Kc/Nested", "01010905");
    assert!(got.contains("the packet holds 5 for KQ.B, but"), "{got}");
    assert!(got.contains("initialValue, is 4:"), "{got}");
    let e = kc::Nested::decode(&unhex("01010905")).unwrap_err();
    assert_eq!(e.names(), ("KQ.B", "4"));
    assert_eq!(e.found(), "5");
}

#[test]
fn an_initial_value_without_a_member_of_an_element_is_refused() {
    let types = format!(
        r#"{U8}<AggregateParameterType name="LoHi"><MemberList>
             <Member name="Lo" typeRef="U8"/>
             <Member name="Hi" typeRef="U8"/>
           </MemberList></AggregateParameterType>
           <ArrayParameterType name="Two" arrayTypeRef="LoHi">
             <DimensionList><Dimension>
               <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
               <EndingIndex><FixedValue>1</FixedValue></EndingIndex>
             </Dimension></DimensionList>
           </ArrayParameterType>"#
    );
    let text = one(
        &types,
        "Two",
        r#"initialValue='[{"Lo": 1}, {"Lo": 2, "Hi": 3}]'"#,
    );
    let got = refused(&text, &Options::current(""));
    for part in [
        "whose initialValue gives member K[0].Hi no value, inside an \
         array's element, where tcs-xtce doesn't yet check the members \
         given one by one",
        "(undefined 176)",
        "--resolve-open constant-changed:update",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    compile_with(&[&text], &Options::current(UPDATE));
}

/// A 32-bit IEEE 754 float type, `F32`.
const F32: &str = r#"<FloatParameterType name="F32" sizeInBits="32">
    <FloatDataEncoding sizeInBits="32"/></FloatParameterType>"#;

/// A 64-bit IEEE 754 float type, `F64`.
const F64: &str = r#"<FloatParameterType name="F64" sizeInBits="64">
    <FloatDataEncoding sizeInBits="64"/></FloatParameterType>"#;

#[test]
fn a_float_initial_value_outside_its_encoding_is_refused() {
    let text = one(F32, "F32", r#"initialValue="1e300""#);
    let got = refused(&text, &Options::current(""));
    for part in [
        "whose initialValue gives K 1000000000000000000000000000000000000",
        "outside what its IEEE754 encoding of 32 bits holds, so no packet \
         can hold it",
        "(undefined 176)",
        "--resolve-open constant-changed:update",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    compile_with(&[&text], &Options::current(UPDATE));
}

/// The reading that takes a telemetry type's calibrator back to the raw
/// value (undefined 158).
const INVERT: &str = "calibrator-inverse:invert";

/// [`INVERT`], with the reading that rounds a raw value half up
/// (undefined 14), which a float in an integer encoding needs.
const INVERT_UP: &str = "calibrator-inverse:invert,calibrated-rounding:half-up";

/// [`UPDATE`], with the reading that rounds a raw value half up.
const UPDATE_UP: &str = "constant-changed:update,calibrated-rounding:half-up";

/// The reading that rounds a raw value half up, alone.
const ROUND_UP: &str = "calibrated-rounding:half-up";

/// A float type `C` calibrated by `calibrator`, in `encoding`, a
/// FloatDataEncoding or IntegerDataEncoding element's name and
/// attributes.
///
/// # Arguments
///
/// * `encoding`   - The encoding's element name and attributes, such as
///                  `FloatDataEncoding sizeInBits="32"`.
/// * `calibrator` - The DefaultCalibrator's content.
///
/// # Returns
///
/// The type.
fn calibrated(encoding: &str, calibrator: &str) -> String {
    let element = encoding.split(' ').next().unwrap();
    format!(
        r#"<FloatParameterType name="C" sizeInBits="64">
             <{encoding}>
               <DefaultCalibrator>{calibrator}</DefaultCalibrator>
             </{element}></FloatParameterType>"#
    )
}

/// The calibrator 1 + 2x.
const LINE: &str = r#"<PolynomialCalibrator>
    <Term coefficient="1" exponent="0"/>
    <Term coefficient="2" exponent="1"/></PolynomialCalibrator>"#;

/// A spline through (0, 0) and (10, 25), which doesn't extrapolate.
const SPLINE: &str = r#"<SplineCalibrator order="1">
    <SplinePoint raw="0" calibrated="0"/>
    <SplinePoint raw="10" calibrated="25"/></SplineCalibrator>"#;

#[test]
fn a_calibrated_float_is_refused_by_default() {
    // The float of a calibrated type, whatever its encoding, even one an
    // IEEE 754 encoding of 64 bits holds exactly (undefined 158).
    for enc in [
        r#"FloatDataEncoding sizeInBits="32""#,
        r#"FloatDataEncoding sizeInBits="64""#,
        r#"FloatDataEncoding sizeInBits="32" encoding="MILSTD_1750A""#,
        r#"IntegerDataEncoding sizeInBits="8""#,
    ] {
        let text = one(&calibrated(enc, LINE), "C", r#"initialValue="0.5""#);
        let got = refused(&text, &Options::current(ROUND_UP));
        for part in [
            "whose initialValue gives K, of a calibrated type, 0.5: the \
             value a packet holds for it is found only by taking 0.5 back \
             through the calibrator",
            "(undefined 158)",
            "--resolve-open calibrator-inverse:reject, the default, \
             refuses to",
            "give --resolve-open calibrator-inverse:invert to take it back",
            "or --resolve-open constant-changed:update to take each \
             packet's value without comparing it",
        ] {
            assert!(got.contains(part), "{enc}: {part}: {got}");
        }
        // update compares nothing, and so takes nothing back.
        compile_with(&[&text], &Options::current(UPDATE_UP));
        compile_with(&[&text], &Options::current(INVERT_UP));
    }
}

#[test]
fn invert_compares_a_float_in_an_integer_encoding_as_a_packet_holds_it() {
    // 7 is 2.8 raw, held as 3, which calibrates to 7.5.
    let ty = calibrated(r#"IntegerDataEncoding sizeInBits="8""#, SPLINE);
    let text = one(&ty, "C", r#"initialValue="7""#);
    let m = runtime_of(&text, INVERT_UP, "");
    assert_eq!(unpack(&m, "/Sat/P", "03"), "ok");
    let got = unpack(&m, "/Sat/P", "02");
    assert!(got.starts_with("error Changed: "), "{got}");
    assert!(got.contains("the packet holds 5.0 for K,"), "{got}");
    assert!(got.contains("initialValue, is 7.5:"), "{got}");
    // calibrated-rounding:toward-zero holds 2.8 as 2, which calibrates to
    // 5 (undefined 14).
    let m = runtime_of(&text, INVERT_DOWN, "");
    assert_eq!(unpack(&m, "/Sat/P", "02"), "ok");
}

/// [`INVERT`], with the reading that rounds a raw value toward zero
/// (undefined 14).
const INVERT_DOWN: &str =
    "calibrator-inverse:invert,calibrated-rounding:toward-zero";

#[test]
fn invert_compares_a_calibrated_member_as_a_packet_holds_it() {
    let types = format!(
        r#"{U8}{}<AggregateParameterType name="LoC"><MemberList>
             <Member name="Lo" typeRef="U8"/>
             <Member name="C" typeRef="C"/>
           </MemberList></AggregateParameterType>"#,
        calibrated(r#"FloatDataEncoding sizeInBits="32""#, LINE)
    );
    let text = one(&types, "LoC", r#"initialValue='{"Lo": 1, "C": 0.1}'"#);
    let got = refused(&text, &Options::current(""));
    assert!(got.contains("whose initialValue gives K.C, of a"), "{got}");
    let m = runtime_of(&text, INVERT, "");
    assert_eq!(unpack(&m, "/Sat/P", "01bee66666"), "ok");
    let got = unpack(&m, "/Sat/P", "01bee66667");
    assert!(got.starts_with("error Changed: "), "{got}");
    assert!(got.contains("c=0.10000002384185791"), "{got}");
}

#[test]
fn invert_refuses_a_polynomial_it_cannot_take_back() {
    let square = r#"<PolynomialCalibrator>
        <Term coefficient="1" exponent="2"/></PolynomialCalibrator>"#;
    let ty = calibrated(r#"FloatDataEncoding sizeInBits="32""#, square);
    let text = one(&ty, "C", r#"initialValue="4""#);
    let libm = "calibrator-inverse:invert,calibration-precision:libm";
    let got = refused(&text, &Options::current(libm));
    for part in [
        "whose initialValue gives K, of a calibrated type, 4, its type's \
         PolynomialCalibrator, of a degree other than 1 or of slope 0, \
         which tcs-xtce can't take back to a raw value",
        "--resolve-open constant-changed:update",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
}

#[test]
fn invert_refuses_a_spline_it_cannot_take_back() {
    let peak = r#"<SplineCalibrator order="1">
        <SplinePoint raw="0" calibrated="0"/>
        <SplinePoint raw="5" calibrated="10"/>
        <SplinePoint raw="10" calibrated="0"/></SplineCalibrator>"#;
    let ty = calibrated(r#"FloatDataEncoding sizeInBits="32""#, peak);
    let text = one(&ty, "C", r#"initialValue="4""#);
    let got = refused(&text, &Options::current(INVERT));
    assert!(
        got.contains(
            "its type's SplineCalibrator, of an order other than 1, or \
             whose calibrated values don't steadily rise or fall, which \
             tcs-xtce can't take back"
        ),
        "{got}"
    );
}

#[test]
fn invert_refuses_a_value_outside_a_splines_calibrated_values() {
    let ty = calibrated(r#"FloatDataEncoding sizeInBits="32""#, SPLINE);
    let text = one(&ty, "C", r#"initialValue="30""#);
    let got = refused(&text, &Options::current(INVERT));
    assert!(
        got.contains(
            "whose initialValue gives K, of a calibrated type, 30, outside \
             the calibrated values of its type's SplineCalibrator"
        ),
        "{got}"
    );
}

#[test]
fn invert_refuses_a_raw_value_outside_its_encoding() {
    // 1000 is 499.5 raw, more than 8 unsigned bits hold.
    let ty = calibrated(r#"IntegerDataEncoding sizeInBits="8""#, LINE);
    let text = one(&ty, "C", r#"initialValue="1000""#);
    let got = refused(&text, &Options::current(INVERT_UP));
    assert!(
        got.contains(
            "whose initialValue gives K, of a calibrated type, 1000, whose \
             raw value lies outside what its unsigned integer encoding of \
             8 bits holds, so no packet can hold it"
        ),
        "{got}"
    );
}

/// An unsigned integer type `CI`, of 8 bits, in an 8-bit integer
/// encoding calibrated by `calibrator`.
///
/// # Arguments
///
/// * `calibrator` - The DefaultCalibrator's content.
///
/// # Returns
///
/// The type.
fn calibrated_int(calibrator: &str) -> String {
    format!(
        r#"<IntegerParameterType name="CI" signed="false" sizeInBits="8">
             <IntegerDataEncoding sizeInBits="8">
               <DefaultCalibrator>{calibrator}</DefaultCalibrator>
             </IntegerDataEncoding></IntegerParameterType>"#
    )
}

#[test]
fn a_calibrated_integer_is_refused_by_default() {
    let text = one(&calibrated_int(LINE), "CI", r#"initialValue="7""#);
    let got = refused(&text, &Options::current(ROUND_UP));
    for part in [
        "whose initialValue gives K, of a calibrated type, 7: the value a \
         packet holds for it is found only by taking 7 back",
        "--resolve-open calibrator-inverse:reject, the default",
        "give --resolve-open calibrator-inverse:invert to take it back",
        "or --resolve-open constant-changed:update to take each",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    compile_with(&[&text], &Options::current(UPDATE_UP));
    compile_with(&[&text], &Options::current(INVERT_UP));
}

#[test]
fn invert_compares_a_calibrated_integer_as_a_packet_holds_it() {
    // 7 is 2.8 raw, held as 3, which calibrates to 7.5, held as 8 half up
    // and as 7 toward zero (undefined 14).
    let text = one(&calibrated_int(SPLINE), "CI", r#"initialValue="7""#);
    let m = runtime_of(&text, INVERT_UP, "");
    assert_eq!(unpack(&m, "/Sat/P", "03"), "ok");
    let got = unpack(&m, "/Sat/P", "02");
    assert!(got.contains("the packet holds 5 for K,"), "{got}");
    assert!(got.contains("initialValue, is 8:"), "{got}");
    // Toward zero 2.8 is held as 2, which calibrates to 5.
    let m = runtime_of(&text, INVERT_DOWN, "");
    assert_eq!(unpack(&m, "/Sat/P", "02"), "ok");
}

#[test]
fn invert_refuses_a_calibrated_integer_its_type_cannot_hold() {
    // 255 is 63.75 raw through 4x, held as 64, which calibrates to 256,
    // more than 8 unsigned bits hold.
    let four = r#"<PolynomialCalibrator>
        <Term coefficient="4" exponent="1"/></PolynomialCalibrator>"#;
    let text = one(&calibrated_int(four), "CI", r#"initialValue="255""#);
    let got = refused(&text, &Options::current(INVERT_UP));
    assert!(
        got.contains(
            "whose initialValue gives K, of a calibrated type, 255, whose \
             value calibrated again from the raw value the encoding holds, \
             rounded to an integer, lies outside what its type holds"
        ),
        "{got}"
    );
}

/// An unsigned 8-bit integer type `CF` held as a 32-bit IEEE 754 float,
/// calibrated by 1 + 2x (undefined 65).
const CAL_INT_FLOAT: &str = r#"<IntegerParameterType name="CF"
    signed="false" sizeInBits="8"><FloatDataEncoding sizeInBits="32">
    <DefaultCalibrator><PolynomialCalibrator>
    <Term coefficient="1" exponent="0"/><Term coefficient="2" exponent="1"/>
    </PolynomialCalibrator></DefaultCalibrator></FloatDataEncoding>
    </IntegerParameterType>"#;

#[test]
fn a_calibrated_integer_held_as_a_float_is_refused_by_default() {
    let text = one(CAL_INT_FLOAT, "CF", r#"initialValue="7""#);
    let got = refused(&text, &Options::current(ROUND_UP));
    assert!(
        got.contains(
            "whose initialValue gives K, of a calibrated type, 7: the value \
             a packet holds for it is found only by taking 7 back"
        ),
        "{got}"
    );
    compile_with(&[&text], &Options::current(INVERT_UP));
}

#[test]
fn invert_compares_a_calibrated_integer_held_as_a_float_as_held() {
    // 7 is 3.0 raw, which the float holds, and which calibrates to 7; a
    // raw 2.0 is 5.
    let text = one(CAL_INT_FLOAT, "CF", r#"initialValue="7""#);
    let m = runtime_of(&text, INVERT_UP, "");
    assert_eq!(unpack(&m, "/Sat/P", "40400000"), "ok");
    let got = unpack(&m, "/Sat/P", "40000000");
    assert!(got.contains("the packet holds 5 for K,"), "{got}");
    assert!(got.contains("initialValue, is 7:"), "{got}");
}

#[test]
fn invert_refuses_a_context_calibrator() {
    let text = mission(
        &format!(
            r#"<ParameterTypeSet>{U8}
                 <FloatParameterType name="Ctx" sizeInBits="64">
                   <FloatDataEncoding sizeInBits="32">
                     <DefaultCalibrator>{LINE}</DefaultCalibrator>
                     <ContextCalibratorList><ContextCalibrator>
                       <ContextMatch>
                         <Comparison parameterRef="F" value="1"/>
                       </ContextMatch>
                       <Calibrator>{LINE}</Calibrator>
                     </ContextCalibrator></ContextCalibratorList>
                   </FloatDataEncoding></FloatParameterType>
               </ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="F" parameterTypeRef="U8"/>
                 <Parameter name="K" parameterTypeRef="Ctx"
                   initialValue="0.5">
                   <ParameterProperties dataSource="constant"/>
                 </Parameter>
               </ParameterSet>
               <ContainerSet><SequenceContainer name="P"><EntryList>
                 <ParameterRefEntry parameterRef="F"/>
                 <ParameterRefEntry parameterRef="K"/>
               </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    );
    let got = refused(&text, &Options::current(INVERT));
    assert!(
        got.contains(
            "its type's ContextCalibratorList chooses the calibrator by \
             the packet's values"
        ),
        "{got}"
    );
    compile_with(&[&text], &Options::current(UPDATE));
}

#[test]
fn negative_zero_and_nan_are_compared_by_their_texts() {
    let zero = runtime_of(&one(F64, "F64", r#"initialValue="-0""#), "", "");
    assert_eq!(unpack(&zero, "/Sat/P", "8000000000000000"), "ok");
    let got = unpack(&zero, "/Sat/P", "0000000000000000");
    assert!(got.starts_with("error Changed: "), "{got}");
    assert!(got.contains("the packet holds 0.0 for K,"), "{got}");
    assert!(got.contains("initialValue, is -0.0:"), "{got}");
    let nan = runtime_of(&one(F64, "F64", r#"initialValue="NaN""#), "", "");
    // Another NaN, with another payload and sign, is the same.
    assert_eq!(unpack(&nan, "/Sat/P", "7ff8000000000000"), "ok");
    assert_eq!(unpack(&nan, "/Sat/P", "fff0000000000001"), "ok");
    let got = unpack(&nan, "/Sat/P", "0000000000000000");
    assert!(got.contains("the packet holds 0.0 for K,"), "{got}");
    assert!(got.contains("initialValue, is NaN:"), "{got}");
}

#[test]
fn the_generated_rust_fails_on_each_kind_of_value_that_differs() {
    /// Decodes a packet of each container, giving the error, if any.
    type Decode = fn(&[u8]) -> Option<PacketError>;
    let decoders: [(&str, Decode); 16] = [
        ("Int", |b| kc::Int::decode(b).err()),
        ("Flt", |b| kc::Flt::decode(b).err()),
        ("Str", |b| kc::Str::decode(b).err()),
        ("Bool", |b| kc::Bool::decode(b).err()),
        ("Enum", |b| kc::Enum::decode(b).err()),
        ("Bin", |b| kc::Bin::decode(b).err()),
        ("Agg", |b| kc::Agg::decode(b).err()),
        ("Arr", |b| kc::Arr::decode(b).err()),
        ("Cond", |b| kc::Cond::decode(b).err()),
        ("Partial", |b| kc::Partial::decode(b).err()),
        ("Nested", |b| kc::Nested::decode(b).err()),
        ("Flt32", |b| kc::Flt32::decode(b).err()),
        ("Mil32", |b| kc::Mil32::decode(b).err()),
        ("Cal32", |b| kc::Cal32::decode(b).err()),
        ("CalMil", |b| kc::CalMil::decode(b).err()),
        ("CalInt", |b| kc::CalInt::decode(b).err()),
    ];
    for ((name, same, other, param, found, expected), (n, decode)) in
        CASES.iter().zip(decoders)
    {
        assert_eq!(*name, n);
        assert_eq!(decode(&unhex(same)), None, "{name}");
        let e = decode(&unhex(other)).unwrap_or_else(|| panic!("{name}"));
        assert_eq!(e.kind(), "Changed", "{name}");
        assert_eq!(e.names(), (*param, *expected), "{name}");
        assert_eq!(e.found(), *found, "{name}");
        let text = e.to_string();
        assert!(text.contains("(undefined 176)"), "{text}");
    }
    assert!(kc::Cond::decode(&unhex("00")).is_ok());
    assert!(kc::Tele::decode(&unhex("0107")).is_ok());
    let e = kc::Long::decode(&unhex(&format!("01{}", "62".repeat(64))))
        .unwrap_err();
    assert_eq!(e.found(), format!("\"{}...", "b".repeat(FOUND_MAX - 1)));
}

/// The Python script that decodes a packet of each container, printing
/// `ok` or the error's kind and what it holds; `CASES` stands for the
/// list of each container's name and two packets, as [`CASES`] gives
/// them.
const SCRIPT: &str = r#"import sat
pk = sat.pk
cases = CASES
for name, same, other in cases:
    cls = getattr(sat, name)
    cls.decode(bytes.fromhex(same))
    try:
        cls.decode(bytes.fromhex(other))
        print(name, "ok")
    except pk.PacketError as e:
        print(name, e.kind, "|".join(e.what))
sat.Cond.decode(bytes.fromhex("00"))
sat.Tele.decode(bytes.fromhex("0107"))
sat.Partial.decode(bytes.fromhex("01ff02"))
sat.NoInit.decode(bytes.fromhex("0109"))
try:
    sat.Long.decode(bytes.fromhex("01" + "62" * 64))
except pk.PacketError as e:
    print("Long", e.what[2])
    print("176" in str(e))
"#;

#[test]
fn the_generated_python_fails_on_each_kind_of_value_that_differs() {
    let m = compile_with(&[&doc()], &Options::current(OTHERS));
    let code = python::emit(&m, "constant-changed.xtce").unwrap();
    let cases: Vec<String> = CASES
        .iter()
        .map(|(name, same, other, _, _, _)| {
            format!("(\"{name}\", \"{same}\", \"{other}\")")
        })
        .collect();
    let script = SCRIPT.replace("CASES", &format!("[{}]", cases.join(", ")));
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    let mut want: Vec<String> = CASES
        .iter()
        .map(|(name, _, _, param, found, expected)| {
            format!("{name} Changed {param}|{expected}|{found}")
        })
        .collect();
    want.push(format!("Long \"{}...", "b".repeat(FOUND_MAX - 1)));
    want.push("True".into());
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

/// The C program that decodes a packet of Int, Str and Cond, each holding
/// another value of its constant, printing the error's kind, field,
/// detail and found, then the message of the last; then packets of
/// Partial and Flt32 holding their initialValues, Lo of Partial's
/// unchecked, and of Partial, Nested and Flt32 holding other values; then
/// of Cal32 holding its initialValue's raw value and another.
const MAIN: &str = r#"
static void show(int rc, const xtce_pk_error* err)
{
	printf("%s %s|%s|%s\n", xtce_pk_error_kind(rc), err->field,
	       err->detail, (const char*)err->found);
}

int main(void)
{
	static const uint8_t same[] = {1, 5};
	static const uint8_t other[] = {1, 7};
	static const uint8_t str[] = {1, 'a', 'b', 'd'};
	static const uint8_t cond[] = {1, 8};
	static const uint8_t absent[] = {0};
	static const uint8_t lo[] = {1, 0xff, 2};
	static const uint8_t hi[] = {1, 1, 3};
	static const uint8_t b[] = {1, 1, 0xff, 5};
	static const uint8_t f[] = {1, 0x3d, 0xcc, 0xcc, 0xcd};
	static const uint8_t g[] = {1, 0x3d, 0xcc, 0xcc, 0xce};
	static const uint8_t h[] = {1, 0xbe, 0xe6, 0x66, 0x66};
	static const uint8_t k[] = {1, 0xbe, 0xe6, 0x66, 0x67};
	sat_Int i;
	sat_Str s;
	sat_Cond c;
	sat_Partial p;
	sat_Nested n;
	sat_Flt32 x;
	sat_Cal32 y;
	xtce_pk_error err;
	char msg[1024];
	printf("%s\n", xtce_pk_error_kind(sat_Int_decode(&i, same,
		sizeof same, &err)));
	show(sat_Int_decode(&i, other, sizeof other, &err), &err);
	show(sat_Str_decode(&s, str, sizeof str, &err), &err);
	printf("%s\n", xtce_pk_error_kind(sat_Cond_decode(&c, absent,
		sizeof absent, &err)));
	show(sat_Cond_decode(&c, cond, sizeof cond, &err), &err);
	xtce_pk_error_message(&err, msg, sizeof msg);
	printf("%s\n", msg);
	printf("%s\n", xtce_pk_error_kind(sat_Partial_decode(&p, lo,
		sizeof lo, &err)));
	show(sat_Partial_decode(&p, hi, sizeof hi, &err), &err);
	show(sat_Nested_decode(&n, b, sizeof b, &err), &err);
	printf("%s\n", xtce_pk_error_kind(sat_Flt32_decode(&x, f,
		sizeof f, &err)));
	show(sat_Flt32_decode(&x, g, sizeof g, &err), &err);
	printf("%s\n", xtce_pk_error_kind(sat_Cal32_decode(&y, h,
		sizeof h, &err)));
	show(sat_Cal32_decode(&y, k, sizeof k, &err), &err);
	return 0;
}
"#;

#[test]
fn the_generated_c_fails_on_a_value_that_differs() {
    let m = compile_with(&[&doc()], &Options::current(OTHERS));
    let code = c::emit(&m, "constant-changed.xtce", Some("sat_")).unwrap();
    let Some(out) = run_c(&code, MAIN) else {
        return;
    };
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines[..5],
        [
            "Ok",
            "Changed KI|5|7",
            "Changed KS|\"abc\"|\"abd\"",
            "Ok",
            "Changed KC|9|8",
        ]
    );
    assert!(lines[5].starts_with("the packet holds 8 for KC, but"));
    assert!(lines[5].contains("(undefined 176)"), "{}", lines[5]);
    assert_eq!(
        lines[6..],
        [
            "Ok",
            "Changed KP.Hi|2|3",
            "Changed KQ.B|4|5",
            "Ok",
            "Changed KG|0.10000000149011612|0.10000000894069672",
            "Ok",
            "Changed KH|0.10000002384185791|0.09999996423721313",
        ]
    );
}

/// A float type held in an unsigned 8-bit integer encoding, `FI`.
const FI: &str = r#"<FloatParameterType name="FI">
    <IntegerDataEncoding sizeInBits="8"/></FloatParameterType>"#;

#[test]
fn a_float_in_an_integer_encoding_is_compared_rounded_to_an_integer() {
    // 2.5 is held as 3 half away from zero and as 2 half to even, as
    // encoding rounds it (undefined 14); the packet's value is compared
    // with that (the user, 2026-12-26).
    for (round, same, other) in
        [("half-away", "03", "02"), ("half-even", "02", "03")]
    {
        let flags = format!("calibrated-rounding:{round}");
        let m = runtime_of(&one(FI, "FI", r#"initialValue="2.5""#), &flags, "");
        assert_eq!(unpack(&m, "/Sat/P", same), "ok", "{round}");
        let got = unpack(&m, "/Sat/P", other);
        assert!(got.starts_with("error Changed: "), "{round}: {got}");
    }
    // 300 no 8-bit unsigned encoding holds.
    let text = one(FI, "FI", r#"initialValue="300""#);
    let got =
        refused(&text, &Options::current("calibrated-rounding:half-away"));
    assert!(
        got.contains(
            "whose initialValue gives K 300, outside what its unsigned \
             integer encoding of 8 bits holds, so no packet can hold it"
        ),
        "{got}"
    );
}

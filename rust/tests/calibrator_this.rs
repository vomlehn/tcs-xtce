//! Tests of `--match-implementation calibrator-this:yamcs`, which reads a
//! MathOperationCalibrator's ThisParameterOperand as the raw value being
//! calibrated, as Yamcs 5.14.2 does: its MathOperationCalibratorFactory
//! (yamcs-core, around line 98) pushes the calibrator's input for
//! THIS_PARAMETER_OPERAND. XTCE's schema makes the operand a calibrated
//! value ("the calibrator's value only", XTCE 1.3 schema, line 2866), so
//! without the departure `--resolve-open calibrated-self` reads it, and
//! refuses it by default (ambiguous 5). The mission,
//! `tests/mission/calibrator-this.xtce`, has the operand in each kind of
//! place a calibrator is: a parameter's own type, a type two parameters
//! share, a ContextCalibrator, an aggregate's member, an array's element
//! and an argument's type. Each is refused without the departure and
//! calibrates the raw value with it, in the run-time codec and in the
//! code generated for Rust, C and Python alike. The Makefile generates
//! the Rust; the C and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`FLAGS`] and [`YAMCS`].
#[path = "mission/calibrator_this.rs"]
mod cthis;

use support::{assert_compiles, have_cc, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, numbered, Datum, Resolutions};
use xtce::{compile_with, try_compile_with, Options};

/// The readings the document is read with: a float held as an integer
/// needs one for rounding when it is encoded (undefined 14), and C's
/// argument, which has no initial value, one for being sent without a
/// value (undefined 37).
const FLAGS: &str = "calibrated-rounding:half-up,argument-no-value:zero";

/// The departure tested.
const YAMCS: &str = "calibrator-this:yamcs";

/// The packet decoded: M 1, X's raw 2, Y's 3, K's 4, G.Lo 5, G.Hi's raw
/// 6, and R's raw 7 and 8.
const PACKET: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

/// Reads `tests/mission/calibrator-this.xtce`.
///
/// # Returns
///
/// The XTCE document.
fn doc() -> String {
    let path = top().join("tests/mission/calibrator-this.xtce");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Reads a document into the run-time codec.
///
/// # Arguments
///
/// * `text`     - The document.
/// * `matching` - The departures copied, as `--match-implementation`
///                gives them.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// Why the document was refused, as text.
fn runtime_of(
    text: &str,
    matching: &[&str],
) -> Result<dynxtce::Mission, String> {
    let mut r = Resolutions::parse([FLAGS]).unwrap();
    r.match_implementations(matching.iter().copied()).unwrap();
    dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .map_err(|e| e.to_string())
}

/// Reads the mission into the run-time codec under the departure.
///
/// # Returns
///
/// The mission.
fn runtime() -> dynxtce::Mission {
    runtime_of(&doc(), &[YAMCS]).unwrap_or_else(|e| panic!("{e}"))
}

/// Decodes packet P with the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// Each of P's values, by name, as Debug text.
fn decoded(m: &dynxtce::Mission, data: &[u8]) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    ["M", "X", "Y", "K", "G.Lo", "G.Hi", "R[0]", "R[1]"]
        .iter()
        .map(|n| {
            let slot = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            format!("{n}={:?}", store.get(slot).unwrap())
        })
        .collect()
}

/// The options the generated code is made with.
///
/// # Returns
///
/// [`FLAGS`] and [`YAMCS`], with this version's defaults otherwise.
fn yamcs() -> Options {
    Options {
        matching: vec![YAMCS],
        ..Options::current(FLAGS)
    }
}

/// Gives a mission whose packet P holds Z, of a type whose calibrator
/// uses a ThisParameterOperand, in one kind of place.
///
/// # Arguments
///
/// * `types` - The types, among them Z's, ZT.
///
/// # Returns
///
/// The XTCE document.
fn one(types: &str) -> String {
    xtce::mission(
        &format!(
            r#"<ParameterTypeSet>
                 <IntegerParameterType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
                 <FloatParameterType name="Lin" sizeInBits="64">
                   <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                     <MathOperationCalibrator><ThisParameterOperand/>
                       <ValueOperand>4</ValueOperand><Operator>*</Operator>
                     </MathOperationCalibrator>
                   </DefaultCalibrator></IntegerDataEncoding>
                 </FloatParameterType>{types}</ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="M" parameterTypeRef="U8"/>
                 <Parameter name="Z" parameterTypeRef="ZT"/>
               </ParameterSet>
               <ContainerSet><SequenceContainer name="P"><EntryList>
                 <ParameterRefEntry parameterRef="M"/>
                 <ParameterRefEntry parameterRef="Z"/>
               </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

/// Each kind of place a calibrator is in telemetry: its name, a type ZT
/// for [`one`], and the slot of Z that the calibrator gives, with its
/// value from the packet 01 03.
const PLACES: [(&str, &str, &str, &str); 4] = [
    (
        "parameter type",
        r#"<FloatParameterType name="ZT" sizeInBits="64">
             <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
               <MathOperationCalibrator><ThisParameterOperand/>
                 <ValueOperand>4</ValueOperand><Operator>*</Operator>
               </MathOperationCalibrator>
             </DefaultCalibrator></IntegerDataEncoding>
           </FloatParameterType>"#,
        "Z",
        "Float(12.0)",
    ),
    (
        "context calibrator",
        r#"<FloatParameterType name="ZT" sizeInBits="64">
             <IntegerDataEncoding sizeInBits="8">
               <ContextCalibratorList><ContextCalibrator>
                 <ContextMatch><Comparison parameterRef="M" value="1"/>
                 </ContextMatch>
                 <Calibrator><MathOperationCalibrator>
                   <ThisParameterOperand/>
                   <ValueOperand>4</ValueOperand><Operator>*</Operator>
                 </MathOperationCalibrator></Calibrator>
               </ContextCalibrator></ContextCalibratorList>
             </IntegerDataEncoding>
           </FloatParameterType>"#,
        "Z",
        "Float(12.0)",
    ),
    (
        "aggregate member",
        r#"<AggregateParameterType name="ZT"><MemberList>
             <Member name="V" typeRef="Lin"/>
           </MemberList></AggregateParameterType>"#,
        "Z.V",
        "Float(12.0)",
    ),
    (
        "array element",
        r#"<ArrayParameterType name="ZT" arrayTypeRef="Lin">
             <DimensionList><Dimension>
               <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
               <EndingIndex><FixedValue>0</FixedValue></EndingIndex>
             </Dimension></DimensionList>
           </ArrayParameterType>"#,
        "Z[0]",
        "Float(12.0)",
    ),
];

#[test]
fn each_place_is_refused_without_the_departure() {
    // calibrated-self:reject, the default, refuses the operand wherever
    // the calibrator is, and names the departure that reads it as Yamcs
    // does.
    for (place, types, _, _) in PLACES {
        let e = runtime_of(&one(types), &[]).map(|_| ()).unwrap_err();
        for says in [
            "calibrated-self:reject",
            "calibrator-this:yamcs",
            "(ambiguous 5 and 23)",
        ] {
            assert!(e.contains(says), "{place}: {says}: {e}");
        }
    }
    // And so for the mission's argument type, which no parameter uses.
    let e = runtime_of(&doc(), &[]).map(|_| ()).unwrap_err();
    assert!(e.contains("type /Sat/ALin"), "{e}");
    // The advice says naming the raw value with a parameter reference fits
    // a type one parameter uses, not an argument's type, where only the
    // departure helps.
    assert!(e.contains("where the type belongs to one parameter"), "{e}");
    assert!(e.contains("for an argument's type"), "{e}");
    let opts = Options::current(FLAGS);
    let e = try_compile_with(&[&doc()], &opts).unwrap_err().to_string();
    assert!(e.contains("calibrated-self:reject"), "{e}");
}

#[test]
fn each_place_calibrates_the_raw_value_under_the_departure() {
    for (place, types, slot, want) in PLACES {
        let m = runtime_of(&one(types), &[YAMCS])
            .unwrap_or_else(|e| panic!("{place}: {e}"));
        let got = decoded_one(&m, slot);
        assert_eq!(got, want, "{place}");
    }
}

/// Decodes the packet 01 03 of a mission from [`one`] and gives a slot
/// of Z.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `slot` - Z, or a member or element of it, such as `Z.V`.
///
/// # Returns
///
/// The slot's value as Debug text.
fn decoded_one(m: &dynxtce::Mission, slot: &str) -> String {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &[1, 3], &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let slot = m.parameter(m.top(), &format!("/Sat/{slot}")).unwrap();
    format!("{:?}", store.get(slot).unwrap())
}

#[test]
fn the_departure_leaves_calibrated_self_to_other_operands() {
    // calibrated-self still reads a ParameterInstanceRefOperand naming
    // the calibrated value of the parameter calibrated, which the
    // departure doesn't cover.
    let own = r#"<FloatParameterType name="ZT" sizeInBits="64">
             <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
               <MathOperationCalibrator>
                 <ParameterInstanceRefOperand parameterRef="Z"/>
                 <ValueOperand>4</ValueOperand><Operator>*</Operator>
               </MathOperationCalibrator>
             </DefaultCalibrator></IntegerDataEncoding>
           </FloatParameterType>"#;
    let e = runtime_of(&one(own), &[YAMCS]).map(|_| ()).unwrap_err();
    assert!(e.contains("calibrated-self"), "{e}");
}

#[test]
fn the_run_time_codec_calibrates_the_raw_value() {
    let m = runtime();
    assert_eq!(
        decoded(&m, &PACKET),
        [
            "M=Int(1)",
            "X=Float(9.0)",
            "Y=Float(13.0)",
            "K=Float(40.0)",
            "G.Lo=Int(5)",
            "G.Hi=Float(25.0)",
            "R[0]=Float(29.0)",
            "R[1]=Float(33.0)",
        ]
    );
    // Where M isn't 1, K's default calibrator, 2 * raw, applies.
    let mut other = PACKET;
    other[0] = 0;
    assert_eq!(decoded(&m, &other)[3], "K=Float(8.0)");
}

#[test]
fn the_run_time_codec_calibrates_an_arguments_raw_value() {
    let m = runtime();
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    m.unpack(c, &[3], &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let a = m.argument(c, "A").unwrap();
    assert_eq!(format!("{:?}", store.get(a).unwrap()), "Float(13.0)");
    // A MathOperationCalibrator is never inverted to encode (undefined
    // 151); under command-calibrator:yamcs too, Yamcs's reading of a
    // command's calibrator, it is evaluated on the engineering value,
    // which the operand then is: 4 * 3 + 1.
    let m = runtime_of(&doc(), &[YAMCS, "command-calibrator:yamcs"]).unwrap();
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut store = m.store();
    store
        .set(m.argument(c, "A").unwrap(), Datum::Float(3.0))
        .unwrap();
    let mut out = Buffer::with_capacity(4);
    let got = m.pack(c, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.map_err(|e| m.describe(&e)), Ok(vec![13]));
}

#[test]
fn the_generated_rust_calibrates_the_raw_value() {
    let p = cthis::P::decode(&PACKET).unwrap();
    assert_eq!((p.m, p.x, p.y, p.k), (1, 9.0, 13.0, 40.0));
    assert_eq!((p.g.lo, p.g.hi), (5, 25.0));
    assert_eq!(p.r_, [29.0, 33.0]);
    let mut other = PACKET;
    other[0] = 0;
    assert_eq!(cthis::P::decode(&other).unwrap().k, 8.0);
    assert_eq!(cthis::C::decode(&[3]).unwrap().a, 13.0);
}

#[test]
fn the_generated_c_calibrates_the_raw_value() {
    let m = compile_with(&[&doc()], &yamcs());
    let code = c::emit(&m, "test.xtce", Some("sat_")).unwrap();
    let main = r#"
int main(void) {
	static const uint8_t packet[8] = {1, 2, 3, 4, 5, 6, 7, 8};
	static const uint8_t command[1] = {3};
	sat_P p;
	sat_C c;
	if (sat_P_decode(&p, packet, sizeof packet, NULL) != 0)
		return 1;
	printf("%u %g %g %g %u %g %g %g", p.m, p.x, p.y, p.k, p.g.lo,
		p.g.hi, p.r_.data[0], p.r_.data[1]);
	if (sat_C_decode(&c, command, sizeof command, NULL) != 0)
		return 1;
	printf(" %g\n", c.a);
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(got, "1 9 13 40 5 25 29 33 13\n");
    }
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_python_calibrates_the_raw_value() {
    let m = compile_with(&[&doc()], &yamcs());
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = "import sat\n\
                  p = sat.P.decode(bytes([1, 2, 3, 4, 5, 6, 7, 8]))\n\
                  print(p.m, p.x, p.y, p.k, p.g.lo, p.g.hi, p.r_,\n\
                        sat.C.decode(bytes([3])).a)\n";
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out.trim(), "1 9.0 13.0 40.0 5 25.0 [29.0, 33.0] 13.0");
    }
}

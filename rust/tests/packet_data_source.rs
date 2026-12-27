//! Tests of a container entry that places a parameter whose
//! ParameterProperties give dataSource derived, local or ground
//! (undefined 170, `--resolve-open packet-data-source`): refused by
//! default, in telemetry and in commands, by a ParameterRefEntry, an
//! ArrayParameterRefEntry, a ParameterSegmentRefEntry and the entries of
//! an included container; decoded and encoded as a telemetered parameter
//! is under `decode-as-telemetered`, which tcs-xtce 0 did; and, under
//! `--match-implementation packet-data-source:yamcs`, a ground parameter
//! read as telemetered, as Yamcs does, the others still refused. A
//! constant, which the Green Book calls an unchanging telemetered value,
//! a telemetered parameter and one with no dataSource are no part of it.
//! An IndirectParameterRefEntry's chosen parameter follows the point as
//! the packet is decoded or encoded, on
//! `tests/mission/indirect-data-source.xtce`: the document is read, and
//! choosing such a parameter fails under `reject`, in the run-time codec
//! and in the generated Rust, C and Python. The Makefile generates the
//! Rust; the C and the Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The indirect mission's Rust, generated with the default, `reject`.
#[path = "mission/indirect_data_source.rs"]
mod ids;

use support::{run_c, run_python, top, unhex};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, numbered, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{command, compile_with, mission, try_compile_with, Options};

/// The point's tag.
const TAG: &str = "packet-data-source";

/// The reading that decodes such a parameter as a telemetered one.
const AS_TELEMETERED: &str = "packet-data-source:decode-as-telemetered";

/// The value of `--match-implementation` that reads a ground parameter as
/// Yamcs does.
const YAMCS: &str = "packet-data-source:yamcs";

/// A document whose packet P holds what `entries` gives, of unsigned
/// bytes: A, with no ParameterProperties; T, telemetered; K, constant; D,
/// derived; L, local; G, ground; Arr, a derived array of two; and S, a
/// derived 16-bit integer.
///
/// # Arguments
///
/// * `entries` - P's EntryList content.
/// * `more`    - More containers, before P; nothing for none.
///
/// # Returns
///
/// The document.
fn doc_with(entries: &str, more: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
                 <IntegerParameterType name="U8" signed="false">
                   <IntegerDataEncoding sizeInBits="8"/>
                 </IntegerParameterType>
                 <IntegerParameterType name="U16" signed="false">
                   <IntegerDataEncoding sizeInBits="16"/>
                 </IntegerParameterType>
                 <ArrayParameterType name="Two" arrayTypeRef="U8">
                   <DimensionList><Dimension>
                     <StartingIndex><FixedValue>0</FixedValue></StartingIndex>
                     <EndingIndex><FixedValue>1</FixedValue></EndingIndex>
                   </Dimension></DimensionList>
                 </ArrayParameterType>
               </ParameterTypeSet>
               <ParameterSet>
                 <Parameter name="A" parameterTypeRef="U8"/>
                 {}{}{}{}{}{}{}
               </ParameterSet>
               <ContainerSet>{more}
                 <SequenceContainer name="P"><EntryList>{entries}
                 </EntryList></SequenceContainer>
               </ContainerSet>"#,
            sourced("T", "U8", "telemetered"),
            sourced("K", "U8", "constant"),
            sourced("D", "U8", "derived"),
            sourced("L", "U8", "local"),
            sourced("G", "U8", "ground"),
            sourced("Arr", "Two", "derived"),
            sourced("S", "U16", "derived"),
        ),
        "",
    )
}

/// A document as [`doc_with`] gives it, with no more containers.
///
/// # Arguments
///
/// * `entries` - P's EntryList content.
///
/// # Returns
///
/// The document.
fn doc(entries: &str) -> String {
    doc_with(entries, "")
}

/// A container that includes D, for [`doc_with`].
const INNER: &str = r#"<SequenceContainer name="Inner"><EntryList>
    <ParameterRefEntry parameterRef="D"/></EntryList></SequenceContainer>"#;

/// A Parameter with a dataSource.
///
/// # Arguments
///
/// * `name`   - Its name.
/// * `ty`     - Its type.
/// * `source` - Its dataSource.
///
/// # Returns
///
/// The Parameter's XML.
fn sourced(name: &str, ty: &str, source: &str) -> String {
    format!(
        r#"<Parameter name="{name}" parameterTypeRef="{ty}">
             <ParameterProperties dataSource="{source}"/></Parameter>"#
    )
}

/// A ParameterRefEntry.
///
/// # Arguments
///
/// * `name` - The parameter.
///
/// # Returns
///
/// The entry's XML.
fn entry(name: &str) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}"/>"#)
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

/// The options that read a ground parameter as Yamcs does.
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

/// Decodes a packet of P with the run-time codec.
///
/// # Arguments
///
/// * `text`     - The document.
/// * `flags`    - The `--resolve-open` value; empty for none.
/// * `matching` - The `--match-implementation` value; empty for none.
/// * `data`     - The packet.
/// * `names`    - The parameters to give, by name.
///
/// # Returns
///
/// Each parameter's value, as `name=value`, separated by spaces.
fn decoded(
    text: &str,
    flags: &str,
    matching: &str,
    data: &[u8],
    names: &[&str],
) -> String {
    let mut r = Resolutions::parse(xtce::given([flags])).unwrap();
    if !matching.is_empty() {
        r.match_implementations([matching]).unwrap();
    }
    let m = dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{e}"));
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch)
        .unwrap_or_else(|e| panic!("{}", m.describe(&e)));
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    names
        .iter()
        .map(|n| {
            let x = m.parameter(m.top(), &format!("/Sat/{n}")).unwrap();
            match store.get(x) {
                Some(dynxtce::Datum::Int(v)) => format!("{n}={v}"),
                Some(d) => format!("{n}={d:?}"),
                None => format!("{n}=-"),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn the_default_refuses_each_source_not_telemetered() {
    for (name, source, meaning) in [
        ("D", "derived", "one calculated, usually by an Algorithm"),
        ("L", "local", "one used purely by the software locally"),
        (
            "G",
            "ground",
            "one generated by an asset which is not the spacecraft",
        ),
    ] {
        let text = doc(&(entry("A") + &entry(name)));
        let got = refused(&text, &Options::current(""));
        for part in [
            &format!(
                "container /Sat/P: entry 2, a ParameterRefEntry of {name} \
                 places parameter /Sat/{name}, whose ParameterProperties \
                 give dataSource=\"{source}\""
            ),
            &format!("defines a {source} parameter as {meaning}"),
            "CCSDS 660.1-G-2, 4.3.2.2.5.9, pp. 4-37 and 4-38",
            "(undefined 170)",
            "--resolve-open packet-data-source:reject rejects it",
            "its other resolution, decode-as-telemetered",
            "packet-data-source:tcsxtce-0 or all:tcsxtce-0",
        ] {
            assert!(got.contains(part), "{part}: {got}");
        }
        // Only a ground parameter has Yamcs's reading.
        let yamcs_named =
            got.contains(&format!("--match-implementation {YAMCS}"));
        assert_eq!(yamcs_named, name == "G", "{got}");
    }
}

#[test]
fn a_telemetered_constant_or_unsourced_parameter_is_no_part_of_it() {
    // The Green Book calls a constant "an unchanging telemetered value"
    // (4.3.3.6), and a parameter with no dataSource is telemetered.
    // Whether a constant's value may change is undefined 176's, which
    // constant-changed:update leaves out of this.
    let text = doc(&(entry("A") + &entry("T") + &entry("K")));
    assert_eq!(
        decoded(
            &text,
            "constant-changed:update",
            "",
            &[1, 2, 3],
            &["A", "T", "K"]
        ),
        "A=1 T=2 K=3"
    );
}

#[test]
fn every_entry_that_places_one_is_refused() {
    let array = r#"<ArrayParameterRefEntry parameterRef="Arr"/>"#;
    let segments = r#"<ParameterSegmentRefEntry parameterRef="S"
        sizeInBits="8"/><ParameterSegmentRefEntry parameterRef="S"
        sizeInBits="8"/>"#;
    let included = r#"<ContainerRefEntry containerRef="Inner"/>"#;
    for (entries, want) in [
        (
            array,
            "container /Sat/P: entry 1, an ArrayParameterRefEntry of Arr",
        ),
        (
            segments,
            "container /Sat/P: entry 1, a ParameterSegmentRefEntry of S",
        ),
        (
            included,
            "container /Sat/Inner: entry 1, a ParameterRefEntry of D",
        ),
    ] {
        let inner = if entries == included { INNER } else { "" };
        let got = refused(&doc_with(entries, inner), &Options::current(""));
        assert!(got.contains(want), "{want}: {got}");
        assert!(got.contains("dataSource=\"derived\""), "{got}");
        assert!(got.contains("(undefined 170)"), "{got}");
    }
}

#[test]
fn a_command_container_entry_that_places_one_is_refused() {
    let tm = r#"<ParameterTypeSet><IntegerParameterType name="P8"
          signed="false"><IntegerDataEncoding sizeInBits="8"/>
        </IntegerParameterType></ParameterTypeSet>
        <ParameterSet><Parameter name="L" parameterTypeRef="P8">
          <ParameterProperties dataSource="local"/></Parameter>
        </ParameterSet>"#;
    let tc = format!(
        "<MetaCommandSet>{}</MetaCommandSet>",
        command("C", "", r#"<ParameterRefEntry parameterRef="L"/>"#)
    );
    let text = mission(tm, &tc);
    let got = refused(&text, &Options::current(""));
    for part in [
        "meta-command /Sat/C: entry 1, a ParameterRefEntry of L places \
         parameter /Sat/L, whose ParameterProperties give \
         dataSource=\"local\"",
        "(undefined 170)",
    ] {
        assert!(got.contains(part), "{part}: {got}");
    }
    compile_with(&[&text], &Options::current(AS_TELEMETERED));
}

#[test]
fn decode_as_telemetered_decodes_them_from_the_packet() {
    let text = doc(&(entry("A")
        + &entry("D")
        + &entry("L")
        + &entry("G")
        + r#"<ArrayParameterRefEntry parameterRef="Arr"/>"#));
    for flags in [AS_TELEMETERED, "packet-data-source:tcsxtce-0"] {
        assert_eq!(
            decoded(
                &text,
                flags,
                "",
                &[1, 2, 3, 4, 5, 6],
                &["A", "D", "L", "G"]
            ),
            "A=1 D=2 L=3 G=4",
            "{flags}"
        );
    }
    // tcs-xtce 0 never read dataSource.
    compile_with(&[&text], &Options::default());
    // The generated codecs read them alike.
    let m = compile_with(&[&text], &Options::current(AS_TELEMETERED));
    let code = python::emit(&m, "test.xtce").unwrap();
    let script = r#"import sat
p = sat.P.decode(bytes.fromhex("010203040506"))
print(p.a, p.d, p.l, p.g, list(p.arr))
"#;
    if let Some(out) = run_python(&code, script) {
        assert_eq!(out.trim(), "1 2 3 4 [5, 6]");
    }
}

#[test]
fn yamcs_reads_a_ground_parameter_as_telemetered() {
    let text = doc(&(entry("A") + &entry("G")));
    assert_eq!(decoded(&text, "", YAMCS, &[1, 2], &["A", "G"]), "A=1 G=2");
    // Derived and local parameters still follow --resolve-open.
    for name in ["D", "L"] {
        let got = refused(&doc(&(entry("A") + &entry(name))), &yamcs());
        assert!(got.contains("(undefined 170)"), "{got}");
        assert!(
            got.contains("--resolve-open packet-data-source:reject"),
            "{got}"
        );
    }
}

#[test]
fn the_point_and_yamcs_cannot_both_be_given() {
    let mut r = Resolutions::parse([AS_TELEMETERED]).unwrap();
    let e = r.match_implementations([YAMCS]).unwrap_err();
    assert!(e.to_string().contains("too: give it to one of them"), "{e}");
    let mut r = Resolutions::default();
    r.match_implementations([YAMCS]).unwrap();
    assert_eq!(r.departs(TAG), Some("ground-telemetered"));
}

/// The reading the indirect mission's selector, a string of one
/// character with no terminator, needs.
const PADDING: &str = "string-fixed-padding:keep-padding";

/// [`PADDING`] and [`AS_TELEMETERED`] together.
const PADDING_AS_TELEMETERED: &str = "string-fixed-padding:keep-padding,\
                                      packet-data-source:decode-as-telemetered";

/// Reads the indirect mission, `tests/mission/indirect-data-source.xtce`.
///
/// # Returns
///
/// The document's text.
fn indirect_doc() -> String {
    std::fs::read_to_string(
        top().join("tests/mission/indirect-data-source.xtce"),
    )
    .unwrap()
}

/// Reads the indirect mission into the run-time codec.
///
/// # Arguments
///
/// * `flags`    - More readings, as `issue:resolution` separated by
///                commas; empty for none.
/// * `matching` - The `--match-implementation` value; empty for none.
///
/// # Returns
///
/// The mission.
fn indirect_runtime(flags: &str, matching: &str) -> dynxtce::Mission {
    let all = if flags.is_empty() {
        PADDING.to_string()
    } else {
        format!("{PADDING},{flags}")
    };
    let mut r = Resolutions::parse(all.split(',')).unwrap();
    if !matching.is_empty() {
        r.match_implementations([matching]).unwrap();
    }
    let text = indirect_doc();
    dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Decodes a packet of the indirect mission's Pick in the run-time codec.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `bytes` - The packet, as hex.
///
/// # Returns
///
/// The value of each of T, D, L and G it holds, as `name=value`
/// separated by spaces; or `error`, the kind of the error and its
/// message.
fn pick(m: &dynxtce::Mission, bytes: &str) -> String {
    let p = m.container(m.top(), "/Ds/Pick").unwrap();
    let mut scratch = m.scratch();
    if let Err(e) = m.unpack(p, &unhex(bytes), &mut scratch) {
        let kind = match &e {
            dynxtce::RunError::Packet(p) => p.kind(),
            dynxtce::RunError::Requires { .. } => "Requires",
            e => panic!("{e}"),
        };
        return format!("error {kind}: {}", m.describe(&e));
    }
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Vec::new();
    for n in ["T", "D", "L", "G"] {
        let x = m.parameter(m.top(), &format!("/Ds/{n}")).unwrap();
        if let Some(dynxtce::Datum::Int(v)) = store.get(x) {
            out.push(format!("{n}={v}"));
        }
    }
    out.join(" ")
}

/// Encodes a packet of the indirect mission's Pick in the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The parameter N names, given the value 5.
///
/// # Returns
///
/// The bytes, as hex, or `error` and the kind of the error.
fn pick_encoded(m: &dynxtce::Mission, name: &str) -> String {
    let p = m.container(m.top(), "/Ds/Pick").unwrap();
    let mut store = m.store();
    let n = m.parameter(m.top(), "/Ds/N").unwrap();
    store.set(n, dynxtce::Datum::Str(name.into())).unwrap();
    let x = m.parameter(m.top(), &format!("/Ds/{name}")).unwrap();
    store.set(x, dynxtce::Datum::Int(5)).unwrap();
    let mut out = Buffer::with_capacity(4);
    match m.pack(p, &store, &mut out) {
        Ok(b) => b.iter().map(|x| format!("{x:02x}")).collect(),
        Err(dynxtce::RunError::Packet(e)) => format!("error {}", e.kind()),
        Err(dynxtce::RunError::Requires { .. }) => "error Requires".into(),
        Err(e) => panic!("{name}: {e}"),
    }
}

/// The parts the run-time error of choosing a parameter not telemetered
/// must name: the selector, the parameter, its dataSource, the point and
/// the flag that relaxes it.
///
/// # Arguments
///
/// * `name`   - The parameter.
/// * `source` - Its dataSource.
///
/// # Returns
///
/// The parts.
fn chosen_parts(name: &str, source: &str) -> Vec<String> {
    vec![
        format!(
            "/Ds/N chooses parameter /Ds/{name}, whose ParameterProperties \
             give dataSource=\"{source}\""
        ),
        "(undefined 170)".into(),
        "--resolve-open packet-data-source:reject refuses it".into(),
        "--resolve-open packet-data-source:decode-as-telemetered".into(),
    ]
}

#[test]
fn an_indirect_choice_not_telemetered_fails_when_chosen() {
    // The document is read under the default: which parameter is chosen is
    // known only as a packet is decoded or encoded.
    let m = indirect_runtime("", "");
    assert_eq!(pick(&m, "5407"), "T=7");
    assert_eq!(pick_encoded(&m, "T"), "5405");
    for (name, source, hex) in [
        ("D", "derived", "4405"),
        ("L", "local", "4c05"),
        ("G", "ground", "4705"),
    ] {
        let got = pick(&m, hex);
        assert!(got.starts_with("error Requires: "), "{got}");
        for part in chosen_parts(name, source) {
            assert!(got.contains(&part), "{part}: {got}");
        }
        // Only a ground parameter has Yamcs's reading.
        let yamcs_named =
            got.contains(&format!("--match-implementation {YAMCS}"));
        assert_eq!(yamcs_named, name == "G", "{got}");
        assert_eq!(pick_encoded(&m, name), "error Mismatch", "{name}");
    }
}

#[test]
fn decode_as_telemetered_reads_an_indirect_choice() {
    for flags in [AS_TELEMETERED, "packet-data-source:tcsxtce-0"] {
        let m = indirect_runtime(flags, "");
        assert_eq!(pick(&m, "4405"), "D=5", "{flags}");
        assert_eq!(pick(&m, "4c05"), "L=5", "{flags}");
        assert_eq!(pick(&m, "4705"), "G=5", "{flags}");
        assert_eq!(pick_encoded(&m, "D"), "4405", "{flags}");
    }
}

#[test]
fn yamcs_reads_a_ground_indirect_choice_as_telemetered() {
    let m = indirect_runtime("", YAMCS);
    assert_eq!(pick(&m, "4705"), "G=5");
    let got = pick(&m, "4405");
    for part in chosen_parts("D", "derived") {
        assert!(got.contains(&part), "{part}: {got}");
    }
}

#[test]
fn the_generated_rust_fails_on_an_indirect_choice_not_telemetered() {
    let p = ids::Pick::decode(&unhex("5407")).unwrap();
    assert_eq!(p.t, Some(7));
    for hex in ["4405", "4c05", "4705"] {
        let e = ids::Pick::decode(&unhex(hex)).unwrap_err();
        assert_eq!(e.kind(), "Mismatch", "{hex}");
        let (_, why) = e.names();
        assert!(why.contains("(undefined 170)"), "{why}");
        assert!(why.contains("decode-as-telemetered"), "{why}");
    }
    // D is no field under reject: naming it fails as it is encoded.
    let p = ids::Pick {
        n: "D".into(),
        n2: None,
        t: None,
    };
    assert_eq!(p.to_bytes().unwrap_err().kind(), "Mismatch");
}

#[test]
fn the_generated_python_follows_the_point_for_an_indirect_choice() {
    let script = r#"import sat
pk = sat.pk
def attempt(f):
    try:
        return f()
    except pk.PacketError as e:
        return "error " + e.kind
print(attempt(lambda: sat.Pick.decode(bytes.fromhex("5407")).t))
print(attempt(lambda: sat.Pick.decode(bytes.fromhex("4405")).d))
print(attempt(lambda: sat.Pick.decode(bytes.fromhex("4705")).g))
print(attempt(lambda: sat.Pick(n="D", **D).to_bytes().hex()))
"#;
    // D is a field only where it can be chosen.
    for (flags, d, want) in [
        (
            PADDING,
            "{}",
            ["7", "error Mismatch", "error Mismatch", "error Mismatch"],
        ),
        (
            PADDING_AS_TELEMETERED,
            "{\"d\": 5}",
            ["7", "5", "5", "4405"],
        ),
    ] {
        let m = compile_with(&[&indirect_doc()], &Options::current(flags));
        let code = python::emit(&m, "indirect-data-source.xtce").unwrap();
        let script = format!("D = {d}\n{script}");
        let Some(out) = run_python(&code, &script) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

#[test]
fn the_generated_c_follows_the_point_for_an_indirect_choice() {
    let main = r#"
static void decode(const char *hex)
{
	uint8_t buf[2];
	sat_Pick p;
	xtce_pk_error err;
	for (int i = 0; i < 2; i++) {
		unsigned v;
		sscanf(hex + 2 * i, "%2x", &v);
		buf[i] = (uint8_t)v;
	}
	printf("%s
", xtce_pk_error_kind(sat_Pick_decode(&p, buf,
		sizeof buf, &err)));
}

int main(void)
{
	decode("5407");
	decode("4405");
	decode("4c05");
	decode("4705");
	return 0;
}
"#;
    for (flags, want) in [
        (PADDING, ["Ok", "Mismatch", "Mismatch", "Mismatch"]),
        (PADDING_AS_TELEMETERED, ["Ok", "Ok", "Ok", "Ok"]),
    ] {
        let m = compile_with(&[&indirect_doc()], &Options::current(flags));
        let code =
            c::emit(&m, "indirect-data-source.xtce", Some("sat_")).unwrap();
        let Some(out) = run_c(&code, main) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

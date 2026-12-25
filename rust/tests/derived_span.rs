//! Tests of `--resolve-open derived-check-span` (undefined 159), what a
//! derived container's own ErrorDetectCorrect covers, and
//! `derived-transform-span` (undefined 160), which entries a derived
//! container's transform algorithms cover. Each refuses by default only
//! a container that inherits at least one declared entry (or, for 160,
//! an included abstract container whose derived containers are matched
//! after it); `whole-container` reads only a container a
//! ContainerRefEntry includes. Telemetry and commands are checked alike,
//! in the run-time codec and in the code generated for Python, C and
//! Rust.
//!
//! The transforms are made lopsided so that a round trip shows which
//! bytes they cover: Unx, decoding, inverts every byte, and Zx, encoding,
//! copies them as they are. A byte the transform covers comes back
//! inverted; one it doesn't comes back as it went in.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;
use support::{assert_compiles, have_cc, run_python};

use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::dynxtce::{self, numbered, Algorithm, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_default_rejects, mission, round_trip, try_compile_with, Options,
    TCSXTCE_0,
};

/// A BinaryEncoding of `bits` on the wire, transformed by Unx and Zx.
///
/// # Arguments
///
/// * `bits` - Its SizeInBits.
///
/// # Returns
///
/// The element.
fn xform(bits: u32) -> String {
    format!(
        r#"<BinaryEncoding><SizeInBits><FixedValue>{bits}</FixedValue>
        </SizeInBits><FromBinaryTransformAlgorithm name="Unx"/>
        <ToBinaryTransformAlgorithm name="Zx"/></BinaryEncoding>"#
    )
}

/// A BinaryEncoding whose sum8 of what it covers is S.
const SUM: &str = r#"<BinaryEncoding><ErrorDetectCorrect>
    <Checksum name="sum8" parameterRef="S"/></ErrorDetectCorrect>
    </BinaryEncoding>"#;

/// Telemetry of four one-byte parameters, H, A, B and S; Base, abstract,
/// of `base` (H, or nothing); D, abstract, of A and B, extending Base,
/// with the BinaryEncoding `be`; and `more`, the containers that use it.
///
/// # Arguments
///
/// * `base` - Base's entries.
/// * `be`   - D's BinaryEncoding.
/// * `more` - The other containers.
///
/// # Returns
///
/// The document.
fn tm(base: &str, be: &str, more: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
            signed="false"><IntegerDataEncoding sizeInBits="8"/>
            </IntegerParameterType></ParameterTypeSet><ParameterSet>
            <Parameter name="H" parameterTypeRef="U8"/>
            <Parameter name="A" parameterTypeRef="U8"/>
            <Parameter name="B" parameterTypeRef="U8"/>
            <Parameter name="S" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="Base" abstract="true">
            <EntryList>{base}</EntryList></SequenceContainer>
            <SequenceContainer name="D" abstract="true">{be}<EntryList>
            <ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/></EntryList>
            <BaseContainer containerRef="Base"/></SequenceContainer>
            {more}</ContainerSet>"#
        ),
        "",
    )
}

/// H, Base's entry.
const H: &str = r#"<ParameterRefEntry parameterRef="H"/>"#;

/// P, a packet that includes D once.
const P_ONCE: &str = r#"<SequenceContainer name="P"><EntryList>
    <ContainerRefEntry containerRef="D"/></EntryList></SequenceContainer>"#;

/// P, a packet that repeats D twice.
const P_TWICE: &str = r#"<SequenceContainer name="P"><EntryList>
    <ContainerRefEntry containerRef="D"><RepeatEntry><Count><FixedValue>2
    </FixedValue></Count></RepeatEntry></ContainerRefEntry></EntryList>
    </SequenceContainer>"#;

/// D with the BinaryEncoding `be` as a packet of its own: D is made
/// concrete and P left out.
///
/// # Arguments
///
/// * `base` - Base's entries.
/// * `be`   - D's BinaryEncoding.
///
/// # Returns
///
/// The document.
fn tm_top(base: &str, be: &str) -> String {
    tm(base, be, "").replace(
        r#"<SequenceContainer name="D" abstract="true">"#,
        r#"<SequenceContainer name="D">"#,
    )
}

/// The telemetry the commands of [`tc`] read: one-byte parameters H, A
/// and S.
const TC_PARAMS: &str = r#"<ParameterTypeSet><IntegerParameterType
    name="U8" signed="false"><IntegerDataEncoding sizeInBits="8"/>
    </IntegerParameterType></ParameterTypeSet><ParameterSet>
    <Parameter name="H" parameterTypeRef="U8"/>
    <Parameter name="A" parameterTypeRef="U8"/>
    <Parameter name="S" parameterTypeRef="U8"/></ParameterSet>"#;

/// Commands that send the parameters of [`TC_PARAMS`]: Y, of H; X, of A,
/// extending Y, with the BinaryEncoding `be`; and `mcs`, the
/// meta-commands.
///
/// # Arguments
///
/// * `be`  - X's BinaryEncoding.
/// * `mcs` - The meta-commands.
///
/// # Returns
///
/// The document.
fn tc(be: &str, mcs: &str) -> String {
    mission(
        TC_PARAMS,
        &format!(
            r#"<MetaCommandSet>{mcs}</MetaCommandSet>
            <CommandContainerSet><CommandContainer name="Y"><EntryList>
            <ParameterRefEntry parameterRef="H"/></EntryList>
            </CommandContainer><CommandContainer name="X">{be}<EntryList>
            <ParameterRefEntry parameterRef="A"/></EntryList>
            <BaseContainer containerRef="Y"/></CommandContainer>
            </CommandContainerSet>"#
        ),
    )
}

/// M, whose CommandContainer extends X: X is in M's inheritance.
const M_EXTENDS: &str = r#"<MetaCommand name="M">
    <CommandContainer name="MC"><EntryList/>
    <BaseContainer containerRef="X"/></CommandContainer></MetaCommand>"#;

/// M, whose CommandContainer includes X with a ContainerRefEntry.
const M_INCLUDES: &str = r#"<MetaCommand name="M">
    <CommandContainer name="MC"><EntryList>
    <ContainerRefEntry containerRef="X"/></EntryList></CommandContainer>
    </MetaCommand>"#;

/// The options of a test: tcs-xtce 0's readings, then `flags`.
///
/// # Arguments
///
/// * `flags` - A `--resolve-open` value, or "" for none.
///
/// # Returns
///
/// The options.
fn options(flags: &'static str) -> Options {
    Options {
        resolve: vec![flags],
        ..Options::default()
    }
}

/// Compiles a document, which must be refused as unsupported, and gives
/// why.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value, after tcs-xtce 0's readings.
///
/// # Returns
///
/// What the refusal says.
fn refused(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &options(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled, but should be refused"),
    }
}

/// Checks that a document compiles.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value, after tcs-xtce 0's readings.
///
/// # Panics
///
/// If it doesn't.
fn compiles(text: &str, flags: &'static str) {
    if let Err(e) = try_compile_with(&[text], &options(flags)) {
        panic!("{flags}: {}", e.render(Spelling::CommandLine));
    }
}

/// Reads a document into the run-time codec under tcs-xtce 0's readings
/// and `flags`, with Unx inverting every byte and Zx copying them.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value, or "" for none.
///
/// # Returns
///
/// The mission.
fn runtime(text: &str, flags: &str) -> dynxtce::Mission {
    runtime_with(text, flags, false)
}

/// Reads a document into the run-time codec under tcs-xtce 0's readings
/// and `flags`, with Unx inverting every byte and Zx inverting them too,
/// or copying them.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - A `--resolve-open` value, or "" for none.
/// * `invert` - Whether Zx inverts, undoing Unx, rather than copying.
///
/// # Returns
///
/// The mission.
fn runtime_with(text: &str, flags: &str, invert: bool) -> dynxtce::Mission {
    let given = [TCSXTCE_0, flags].into_iter().filter(|f| !f.is_empty());
    let r = Resolutions::parse(given).unwrap();
    let mut m =
        dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
            .unwrap_or_else(|e| panic!("{flags}: {e}"));
    let unx = Algorithm::binary_from(|d, o| {
        for (x, y) in d.iter().zip(o.iter_mut()) {
            *y = !x;
        }
        Some((d.len(), d.len()))
    });
    let zx = Algorithm::binary_to(move |d, o| {
        for (x, y) in d.iter().zip(o.iter_mut()) {
            *y = if invert { !x } else { *x };
        }
        Some(d.len())
    });
    if text.contains("\"Unx\"") {
        m.set_algorithm("Unx", unx).unwrap();
        m.set_algorithm("Zx", zx).unwrap();
    }
    m
}

/// The hooks and a round trip of a packet in the generated Python: Unx
/// inverts every byte, Zx as ZX says.
const PY_ROUND_TRIP: &str = r#"import sat
sat.HOOKS.update(unx=lambda b: (len(b), bytes(255 - x for x in b)),
                 zx=lambda b: ZX)
print(sat.PACKET.decode(bytes.fromhex(DATA)).to_bytes().hex())
"#;

/// Round-trips P in the code generated for Python, if there is a python3,
/// with Zx copying the bytes.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value, after tcs-xtce 0's readings.
/// * `data`  - The packet, in hexadecimal.
///
/// # Returns
///
/// The packet encoded again, in hexadecimal.
fn python_round_trip(
    text: &str,
    flags: &'static str,
    data: &str,
) -> Option<String> {
    python_round_trip_with(text, flags, "P", data, false)
}

/// Round-trips a packet in the code generated for Python, if there is a
/// python3.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - A `--resolve-open` value, after tcs-xtce 0's readings.
/// * `packet` - The packet's class, such as P.
/// * `data`   - The packet, in hexadecimal.
/// * `invert` - Whether Zx inverts, undoing Unx, rather than copying.
///
/// # Returns
///
/// The packet encoded again, in hexadecimal, or what decoding or
/// encoding raised.
fn python_round_trip_with(
    text: &str,
    flags: &'static str,
    packet: &str,
    data: &str,
    invert: bool,
) -> Option<String> {
    let m = xtce::compile_with(&[text], &options(flags));
    let code = python::emit(&m, "test.xtce").unwrap();
    let zx = if invert {
        "bytes(255 - x for x in b)"
    } else {
        "bytes(b)"
    };
    let script = PY_ROUND_TRIP
        .replace("DATA", &format!("'{data}'"))
        .replace("PACKET", packet)
        .replace("ZX", zx);
    run_python(&code, &script).map(|s| s.trim().to_string())
}

/// Checks that the code generated for C and Rust compiles, where there
/// is a compiler.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value, after tcs-xtce 0's readings.
fn generated_compiles(text: &str, flags: &'static str) {
    let m = xtce::compile_with(&[text], &options(flags));
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("Transform") || rs.contains("transform"), "{rs}");
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
}

// --- undefined 159: derived-check-span ----------------------------------

#[test]
fn a_derived_packets_own_check_is_refused_by_default() {
    let doc = tm_top(H, SUM).replace(
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
    );
    assert_default_rejects(&doc, "derived-check-span");
    let got = refused(&doc, "derived-check-span:reject");
    assert!(got.contains("(undefined 159)"), "{got}");
    assert!(got.contains("other resolution, whole-packet"), "{got}");
    // whole-packet: the sum covers H and A, from the packet's start.
    let m = runtime(&doc, "derived-check-span:whole-packet");
    assert_eq!(
        round_trip(&m, "/Sat/D", false, &[1, 2, 3]).unwrap(),
        [1, 2, 3]
    );
    let e = round_trip(&m, "/Sat/D", false, &[1, 2, 2]).unwrap_err();
    assert!(e.contains("does not match the data it checks"), "{e}");
}

#[test]
fn an_included_derived_containers_own_check_is_refused_by_default() {
    let doc = tm(H, SUM, P_ONCE).replace(
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
    );
    let got = refused(&doc, "derived-check-span:reject");
    assert!(got.contains("container /Sat/D"), "{got}");
    // whole-packet: the sum covers D from its start, H and A.
    let m = runtime(&doc, "derived-check-span:whole-packet");
    assert_eq!(
        round_trip(&m, "/Sat/P", false, &[1, 2, 3]).unwrap(),
        [1, 2, 3]
    );
    assert!(round_trip(&m, "/Sat/P", false, &[1, 2, 2]).is_err());
}

#[test]
fn a_check_with_nothing_inherited_is_not_the_point() {
    // Base declares no entry, so the readings agree.
    let doc = tm_top("", SUM).replace(
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
    );
    compiles(&doc, "derived-check-span:reject");
}

#[test]
fn an_inherited_conditional_entry_counts() {
    // Base's only entry, S, is there only where H, before D, is 1; D's
    // sum8 is in B.
    let conditional = r#"<ParameterRefEntry parameterRef="S">
        <IncludeCondition><Comparison parameterRef="H" value="1"/>
        </IncludeCondition></ParameterRefEntry>"#;
    let p = r#"<SequenceContainer name="P"><EntryList>
        <ParameterRefEntry parameterRef="H"/>
        <ContainerRefEntry containerRef="D"/></EntryList>
        </SequenceContainer>"#;
    let doc = tm(conditional, &SUM.replace("\"S\"", "\"B\""), p);
    let got = refused(&doc, "derived-check-span:reject");
    assert!(got.contains("(undefined 159)"), "{got}");
}

#[test]
fn a_derived_commands_own_check_is_refused_by_default() {
    // M's container extends Y, and its sum8 into S, a telemetry
    // parameter, covers H and A.
    let mc = format!(
        r#"<MetaCommand name="M"><CommandContainer name="MC">{SUM}
        <EntryList><ParameterRefEntry parameterRef="A"/>
        <ParameterRefEntry parameterRef="S"/></EntryList>
        <BaseContainer containerRef="Y"/></CommandContainer>
        </MetaCommand>"#
    );
    let doc = tc("", &mc);
    let got = refused(&doc, "derived-check-span:reject");
    assert!(got.contains("(undefined 159)"), "{got}");
    let m = runtime(&doc, "derived-check-span:whole-packet");
    assert_eq!(
        round_trip(&m, "/Sat/M", true, &[1, 2, 3]).unwrap(),
        [1, 2, 3]
    );
}

// --- undefined 160: derived-transform-span ------------------------------

#[test]
fn an_included_derived_transform_is_refused_by_default() {
    let doc = tm(H, &xform(16), P_ONCE);
    assert_default_rejects(&doc, "derived-transform-span");
    let got = refused(&doc, "derived-transform-span:reject");
    assert!(got.contains("(undefined 160)"), "{got}");
    // Both readings are offered for an included container.
    assert!(got.contains("own-entries, whole-container"), "{got}");
}

#[test]
fn own_entries_transforms_an_included_containers_own_entries() {
    // H, inherited, is read as it stands; A and B are transformed.
    let doc = tm(H, &xform(16), P_ONCE);
    for flags in ["derived-transform-span:own-entries", ""] {
        // "" is all:tcsxtce-0's own-entries, changed from tcs-xtce 0.
        let m = runtime(&doc, flags);
        let got = round_trip(&m, "/Sat/P", false, &[1, 0xfd, 0xfc]).unwrap();
        assert_eq!(got, [1, 2, 3], "{flags}");
    }
    if let Some(got) =
        python_round_trip(&doc, "derived-transform-span:own-entries", "01fdfc")
    {
        assert_eq!(got, "010203");
    }
    generated_compiles(&doc, "derived-transform-span:own-entries");
}

#[test]
fn whole_container_transforms_an_included_container_whole() {
    // H is transformed with A and B: three bytes on the wire.
    let doc = tm(H, &xform(24), P_ONCE);
    let m = runtime(&doc, "derived-transform-span:whole-container");
    let got = round_trip(&m, "/Sat/P", false, &[0xfe, 0xfd, 0xfc]).unwrap();
    assert_eq!(got, [1, 2, 3]);
    if let Some(got) = python_round_trip(
        &doc,
        "derived-transform-span:whole-container",
        "fefdfc",
    ) {
        assert_eq!(got, "010203");
    }
    generated_compiles(&doc, "derived-transform-span:whole-container");
}

#[test]
fn each_copy_of_a_repeated_container_follows_the_reading() {
    let doc = tm(H, &xform(16), P_TWICE);
    let got = refused(&doc, "derived-transform-span:reject");
    assert!(got.contains("(undefined 160)"), "{got}");
    let m = runtime(&doc, "derived-transform-span:own-entries");
    let data = [1, 0xfd, 0xfc, 4, 0xfa, 0xf9];
    let got = round_trip(&m, "/Sat/P", false, &data).unwrap();
    assert_eq!(got, [1, 2, 3, 4, 5, 6]);
    let doc = tm(H, &xform(24), P_TWICE);
    let m = runtime(&doc, "derived-transform-span:whole-container");
    let data = [0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0xf9];
    let got = round_trip(&m, "/Sat/P", false, &data).unwrap();
    assert_eq!(got, [1, 2, 3, 4, 5, 6]);
}

#[test]
fn a_derived_packets_transform_covers_its_own_entries_only() {
    let doc = tm_top(H, &xform(16));
    let got = refused(&doc, "derived-transform-span:reject");
    assert!(got.contains("(undefined 160)"), "{got}");
    // Only own-entries is offered for a packet.
    assert!(got.contains("derived-transform-span:own-entries"), "{got}");
    assert!(
        !got.contains("derived-transform-span:whole-container"),
        "{got}"
    );
    let got = refused(&doc, "derived-transform-span:whole-container");
    assert!(got.contains("ContainerRefEntry"), "{got}");
    assert!(got.contains("derived-transform-span:own-entries"), "{got}");
    let m = runtime(&doc, "derived-transform-span:own-entries");
    let got = round_trip(&m, "/Sat/D", false, &[1, 0xfd, 0xfc]).unwrap();
    assert_eq!(got, [1, 2, 3]);
}

#[test]
fn a_transform_with_nothing_inherited_is_not_the_point() {
    compiles(&tm("", &xform(16), P_ONCE), "derived-transform-span:reject");
    compiles(&tm_top("", &xform(16)), "derived-transform-span:reject");
}

#[test]
fn an_abstract_included_containers_derived_arms_are_the_point() {
    // Base, transformed and abstract, has E derived from it, matched
    // after Base's entries when P includes Base.
    let doc = tm(H, "", "")
        .replace(
            r#"<SequenceContainer name="D" abstract="true">"#,
            r#"<SequenceContainer name="D">"#,
        )
        .replace(
            r#"<SequenceContainer name="Base" abstract="true">"#,
            &format!(
                r#"<SequenceContainer name="Base" abstract="true">{}"#,
                xform(8)
            ),
        )
        .replace(
            "</ContainerSet>",
            r#"<SequenceContainer name="P"><EntryList>
            <ContainerRefEntry containerRef="Base"/></EntryList>
            </SequenceContainer></ContainerSet>"#,
        );
    let flags = "dynamic-match:first,derived-transform-span:reject";
    let got = refused(&doc, flags);
    assert!(got.contains("(undefined 160)"), "{got}");
    assert!(got.contains("matched after it"), "{got}");
    compiles(
        &doc,
        "dynamic-match:first,derived-transform-span:own-entries",
    );
}

/// Telemetry whose Base, of H then S, has a sum8 in S, which under
/// check-span:exclude-field runs to the end of the container, leaving S
/// out: through D's own entries, A and B, which D's transform algorithms
/// transform on their own under derived-transform-span:own-entries.
///
/// # Arguments
///
/// * `field` - The parameter the sum8 is in: S, in Base, or A, in D.
/// * `more`  - The containers that use D, as [`tm`] takes them.
///
/// # Returns
///
/// The document.
fn base_summed(field: &str, more: &str) -> String {
    tm(
        r#"<ParameterRefEntry parameterRef="H"/>
        <ParameterRefEntry parameterRef="S"/>"#,
        &xform(16),
        more,
    )
    .replace(
        r#"<SequenceContainer name="Base" abstract="true">"#,
        &format!(
            r#"<SequenceContainer name="Base" abstract="true">{}"#,
            SUM.replace("\"S\"", &format!("\"{field}\""))
        ),
    )
}

/// The readings [`base_summed`]'s documents are read with, before
/// transform-check's.
const SPLIT: &str =
    "check-span:exclude-field,derived-transform-span:own-entries";

#[test]
fn a_base_check_with_its_field_inside_own_entries_is_undefined_74() {
    // A, the sum's field, is in D's transformed entries: refused under
    // every reading of transform-check.
    let doc = base_summed("A", P_ONCE);
    for t in ["", ",transform-check:before", ",transform-check:after"] {
        let flags: &'static str = Box::leak(format!("{SPLIT}{t}").into());
        let got = refused(&doc, flags);
        assert!(got.contains("check-into-transform"), "{flags}: {got}");
    }
}

#[test]
fn a_base_check_into_own_entries_is_undefined_27() {
    // S, the sum's field, is in Base; the sum runs into D's transformed
    // entries. reject refuses it, offering after; before refuses it,
    // naming after.
    for more in [P_ONCE, ""] {
        let doc = base_summed("S", more);
        let doc = if more.is_empty() {
            doc.replace(
                r#"<SequenceContainer name="D" abstract="true">"#,
                r#"<SequenceContainer name="D">"#,
            )
        } else {
            doc
        };
        let flags: &'static str =
            Box::leak(format!("{SPLIT},transform-check:reject").into());
        let got = refused(&doc, flags);
        assert!(got.contains("transform-check:reject"), "{got}");
        assert!(got.contains("(undefined 27)"), "{got}");
        assert!(got.contains("transform-check:after"), "{got}");
        assert!(!got.contains("check-into-transform"), "{got}");
        let flags: &'static str =
            Box::leak(format!("{SPLIT},transform-check:before").into());
        let got = refused(&doc, flags);
        assert!(got.contains("transform-check:before covers"), "{got}");
        assert!(got.contains("transform-check:after"), "{got}");
    }
}

#[test]
fn after_covers_the_bytes_as_sent() {
    // On the wire: H, S, then A and B inverted. The sum covers H and the
    // inverted A and B: 1 + 0xfd + 0xfc is 0xfa; before the transform it
    // would be 6. The pin, which tests start from, reads it as after
    // does, as tcs-xtce 0 read a packet's.
    let wire = [1, 0xfa, 0xfd, 0xfc];
    let top = base_summed("S", "").replace(
        r#"<SequenceContainer name="D" abstract="true">"#,
        r#"<SequenceContainer name="D">"#,
    );
    let once = base_summed("S", P_ONCE);
    for (doc, path, class) in [(&top, "/Sat/D", "D"), (&once, "/Sat/P", "P")] {
        for t in [",transform-check:after", ""] {
            let flags: &'static str = Box::leak(format!("{SPLIT}{t}").into());
            // Decoding checks the bytes as sent; encoding computes the sum
            // over them once transformed.
            let m = runtime_with(doc, flags, true);
            let got = round_trip(&m, path, false, &wire).unwrap();
            assert_eq!(got, wire, "{path} {flags}");
            let e = round_trip(&m, path, false, &[1, 6, 0xfd, 0xfc]);
            assert!(e.is_err(), "{path} {flags}");
            if let Some(got) =
                python_round_trip_with(doc, flags, class, "01fafdfc", true)
            {
                assert_eq!(got, "01fafdfc", "{path} {flags}");
            }
            generated_compiles(doc, flags);
        }
    }
}

#[test]
fn after_refuses_a_check_inside_the_transformed_data() {
    // D, not derived, transformed, has a sum8 in B over its own entries:
    // before covers them before the transform; after doesn't read it.
    let be = xform(16).replace(
        "<BinaryEncoding>",
        r#"<BinaryEncoding><ErrorDetectCorrect>
        <Checksum name="sum8" parameterRef="B"/></ErrorDetectCorrect>"#,
    );
    let doc = tm("", &be, P_ONCE);
    let got = refused(&doc, "transform-check:after");
    assert!(got.contains("transform-check:after covers only"), "{got}");
    assert!(got.contains("transform-check:before"), "{got}");
    compiles(&doc, "transform-check:before");
    let got = refused(&doc, "transform-check:reject");
    assert!(got.contains("transform-check:before"), "{got}");
    assert!(!got.contains("transform-check:after"), "{got}");
}

#[test]
fn a_commands_extended_derived_container_is_top_level() {
    // X, which M's CommandContainer extends, is in M's inheritance.
    let doc = tc(&xform(8), M_EXTENDS);
    let got = refused(&doc, "derived-transform-span:reject");
    assert!(got.contains("(undefined 160)"), "{got}");
    assert!(!got.contains("whole-container"), "{got}");
    let got = refused(&doc, "derived-transform-span:whole-container");
    assert!(got.contains("derived-transform-span:own-entries"), "{got}");
    // own-entries: H as it stands, A transformed; tcs-xtce 0 transformed
    // both, and its pin now gives own-entries.
    for flags in ["derived-transform-span:own-entries", ""] {
        let m = runtime(&doc, flags);
        let got = round_trip(&m, "/Sat/M", true, &[1, 0xfd]).unwrap();
        assert_eq!(got, [1, 2], "{flags}");
    }
}

#[test]
fn a_commands_included_derived_container_may_be_whole() {
    let doc = tc(&xform(16), M_INCLUDES);
    let got = refused(&doc, "derived-transform-span:reject");
    assert!(got.contains("own-entries, whole-container"), "{got}");
    let m = runtime(&doc, "derived-transform-span:whole-container");
    let got = round_trip(&m, "/Sat/M", true, &[0xfe, 0xfd]).unwrap();
    assert_eq!(got, [1, 2]);
    let doc = tc(&xform(8), M_INCLUDES);
    let m = runtime(&doc, "derived-transform-span:own-entries");
    let got = round_trip(&m, "/Sat/M", true, &[1, 0xfd]).unwrap();
    assert_eq!(got, [1, 2]);
}

#[test]
fn a_commands_own_derived_container_is_top_level() {
    let mc = format!(
        r#"<MetaCommand name="M"><CommandContainer name="MC">{}
        <EntryList><ParameterRefEntry parameterRef="A"/></EntryList>
        <BaseContainer containerRef="Y"/></CommandContainer></MetaCommand>"#,
        xform(8)
    );
    let doc = tc("", &mc);
    let got = refused(&doc, "derived-transform-span:reject");
    assert!(got.contains("(undefined 160)"), "{got}");
    let got = refused(&doc, "derived-transform-span:whole-container");
    assert!(got.contains("derived-transform-span:own-entries"), "{got}");
    let m = runtime(&doc, "derived-transform-span:own-entries");
    let got = round_trip(&m, "/Sat/M", true, &[1, 0xfd]).unwrap();
    assert_eq!(got, [1, 2]);
}

#[test]
fn a_base_meta_commands_derived_container_is_inheritance() {
    // N extends M, whose own container extends Y and is transformed; I
    // includes N's container: M's is inherited, so whole-container is
    // refused there.
    let mcs = format!(
        r#"<MetaCommand name="M" abstract="true">
        <CommandContainer name="MC">{}<EntryList>
        <ParameterRefEntry parameterRef="A"/></EntryList>
        <BaseContainer containerRef="Y"/></CommandContainer></MetaCommand>
        <MetaCommand name="N" abstract="true"><BaseMetaCommand
        metaCommandRef="M"/>
        <CommandContainer name="NC"><EntryList/>
        <BaseContainer containerRef="MC"/></CommandContainer></MetaCommand>
        <MetaCommand name="I"><CommandContainer name="IC"><EntryList>
        <ContainerRefEntry containerRef="NC"/></EntryList>
        </CommandContainer></MetaCommand>"#,
        xform(8)
    );
    let doc = tc("", &mcs);
    let got = refused(&doc, "derived-transform-span:whole-container");
    assert!(got.contains("derived-transform-span:own-entries"), "{got}");
    let at_i = "/Sat/I: meta-command /Sat/I: the CommandContainer of /Sat/M";
    assert!(got.contains(at_i), "{got}");
    // own-entries: H as it stands, A transformed, in I too.
    let m = runtime(&doc, "derived-transform-span:own-entries");
    let got = round_trip(&m, "/Sat/I", true, &[1, 0xfd]).unwrap();
    assert_eq!(got, [1, 2]);
}

#[test]
fn an_extended_commands_derived_container_is_inheritance() {
    // Under command-container-extend:own-arguments, D's container extends
    // Shared, which extends Other's; Other's, transformed, extends Z. It
    // is inheritance: whole-container is refused, and own-entries leaves
    // Z's H as it stands.
    let mcs = format!(
        r#"<MetaCommand name="Other" abstract="true">
        <CommandContainer name="OtherC">{}<EntryList>
        <ParameterRefEntry parameterRef="A"/></EntryList>
        <BaseContainer containerRef="Z"/></CommandContainer></MetaCommand>
        <MetaCommand name="D"><CommandContainer name="DC"><EntryList/>
        <BaseContainer containerRef="Shared"/></CommandContainer>
        </MetaCommand>"#,
        xform(8)
    );
    let doc = tc("", &mcs).replace(
        "</CommandContainerSet>",
        r#"<CommandContainer name="Z"><EntryList>
        <ParameterRefEntry parameterRef="H"/></EntryList></CommandContainer>
        <CommandContainer name="Shared"><EntryList/>
        <BaseContainer containerRef="OtherC"/></CommandContainer>
        </CommandContainerSet>"#,
    );
    let at_d =
        "/Sat/D: meta-command /Sat/D: the CommandContainer of /Sat/Other";
    let extend = "command-container-extend:own-arguments";
    let got = refused(
        &doc,
        "command-container-extend:own-arguments,\
         derived-transform-span:reject",
    );
    assert!(got.contains(at_d), "{got}");
    assert!(got.contains("(undefined 160)"), "{got}");
    let got = refused(
        &doc,
        "command-container-extend:own-arguments,\
         derived-transform-span:whole-container",
    );
    assert!(got.contains(at_d), "{got}");
    assert!(got.contains("derived-transform-span:own-entries"), "{got}");
    let m = runtime(
        &doc,
        &format!("{extend},derived-transform-span:own-entries"),
    );
    let got = round_trip(&m, "/Sat/D", true, &[1, 0xfd]).unwrap();
    assert_eq!(got, [1, 2]);
}

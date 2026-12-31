//! Tests of `--resolve-open`: its errors, the generated header naming
//! the resolutions, and each resolution's effect on what the parser
//! accepts, on the generated Python, Rust and C, and on the run-time
//! codec.
//!
//! Where tcsxtce-parse's `tests/green_book.rs` already checks a
//! resolution in the run-time codec, only the generated code is checked
//! here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;
use support::{assert_compiles, have_cc, run_c, unhex};
use tcsxtce_parse::dynxtce::numbered;

use tcs_xtce::emit::{c, python, rust};
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use tcsxtce_parse::model::{Error, Mission};
use tcsxtce_parse::resolve::DEPARTURES;
use tcsxtce_parse::setting::Spelling;
use tcsxtce_parse::Document;
use xtce::{
    assert_default_rejects, compile_with, mission, round_trip,
    try_compile_with, Options,
};

/// What every Python script run on a generated module starts with: the
/// module, imported as `sat`, and two helpers. `vals` gives a decoded
/// packet's field values in order; `attempt` gives what a function
/// returns, or `error` and the kind of the PacketError it raises.
const PRELUDE: &str = r#"import dataclasses
import sat
pk = sat.pk


def vals(p):
    return [getattr(p, f.name) for f in dataclasses.fields(p)]


def attempt(f):
    try:
        return f()
    except pk.PacketError as e:
        return "error " + e.kind
"#;

/// Splits a list of `issue:resolution` and `departure:implementation`
/// items into the options that give them: `--resolve-open` and
/// `--match-implementation`.
///
/// # Arguments
///
/// * `flags` - The items, separated by commas.
///
/// # Returns
///
/// The options.
fn options(flags: &'static str) -> Options {
    let mut o = Options::default();
    for item in flags.split(',').filter(|i| !i.is_empty()) {
        let departs = item.split_once(':').is_some_and(|(t, i)| {
            DEPARTURES.iter().any(|d| {
                d.tag == t && d.implementations.iter().any(|(n, _)| *n == i)
            })
        });
        if departs {
            o.matching.push(item);
        } else {
            o.resolve.push(item);
        }
    }
    o
}

/// Compiles a document with resolutions, which must compile.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The mission.
fn generated(text: &str, flags: &'static str) -> Mission {
    compile_with(&[text], &options(flags))
}

/// Checks that a document is refused as unsupported with resolutions, and
/// gives why.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// What the error says.
///
/// # Panics
///
/// If it compiles, or fails with a loop.
fn refused(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &options(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled, but should be unsupported"),
    }
}

/// Compiles a document with resolutions under which it is refused as
/// invalid, rather than as unsupported.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// Why it is refused.
///
/// # Panics
///
/// If the document compiles, or fails other than as invalid.
fn invalid_under(text: &str, flags: &'static str) -> String {
    match try_compile_with(&[text], &options(flags)) {
        Err(Error::Invalid(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Invalid: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled, but should be invalid"),
    }
}

/// Generates Python for a document with resolutions and runs a script on
/// it, after [`PRELUDE`].
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - A `--resolve-open` value.
/// * `script` - The Python to run.
///
/// # Returns
///
/// The lines the script printed, or `None` if there is no `python3`.
///
/// # Panics
///
/// If the document doesn't compile or the script fails.
fn in_python(
    text: &str,
    flags: &'static str,
    script: &str,
) -> Option<Vec<String>> {
    let code = python::emit(&generated(text, flags), "test.xtce").unwrap();
    let out = support::run_python(&code, &format!("{PRELUDE}{script}"))?;
    Some(out.lines().map(String::from).collect())
}

/// Reads a document into the run-time codec, with resolutions.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// The mission.
///
/// # Panics
///
/// If it can't be read.
fn runtime(text: &str, flags: &'static str) -> dynxtce::Mission {
    let o = options(flags);
    // tcs-xtce 0's defaults, which these tests were written for.
    let given = std::iter::once(xtce::TCSXTCE_0).chain(o.resolve);
    let mut r = Resolutions::parse(given).unwrap();
    r.match_implementations(o.matching).unwrap();
    dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r)
        .unwrap_or_else(|e| panic!("{flags}: {e}"))
}

/// Decodes a packet with the run-time codec and gives some parameters'
/// values.
///
/// # Arguments
///
/// * `m`         - The mission.
/// * `container` - The container's path.
/// * `data`      - The packet.
/// * `params`    - The parameters' paths.
/// * `show`      - How to give a value as text.
///
/// # Returns
///
/// The values as text.
///
/// # Errors
///
/// What decoding says, or committing the values to a store, as text.
fn unpacked(
    m: &dynxtce::Mission,
    container: &str,
    data: &[u8],
    params: &[String],
    show: fn(&Datum) -> String,
) -> Result<Vec<String>, String> {
    let node = m.container(m.top(), container).unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, data, &mut scratch)
        .map_err(|e| m.describe(&e))?;
    let mut store = m.store();
    store.commit(&scratch).map_err(|e| e.to_string())?;
    Ok(params
        .iter()
        .map(|p| show(&store.get(m.parameter(m.top(), p).unwrap()).unwrap()))
        .collect())
}

/// Gives a value as its Debug text.
///
/// # Arguments
///
/// * `d` - The value.
///
/// # Returns
///
/// The text.
fn debug(d: &Datum) -> String {
    format!("{d:?}")
}

/// Builds a document with one telemetry container, P.
///
/// # Arguments
///
/// * `types`   - The ParameterTypeSet's content.
/// * `params`  - The ParameterSet's content.
/// * `entries` - The container's EntryList content.
/// * `binary`  - The container's BinaryEncoding, or "".
///
/// # Returns
///
/// The document.
fn container(types: &str, params: &str, entries: &str, binary: &str) -> String {
    mission(
        &format!(
            "<ParameterTypeSet>{types}</ParameterTypeSet>\
             <ParameterSet>{params}</ParameterSet><ContainerSet>\
             <SequenceContainer name=\"P\">{binary}\
             <EntryList>{entries}</EntryList></SequenceContainer>\
             </ContainerSet>"
        ),
        "",
    )
}

/// An unsigned integer parameter type, `U` and its size.
///
/// # Arguments
///
/// * `bits` - Its size in bits.
///
/// # Returns
///
/// The type's XML.
fn u(bits: u32) -> String {
    format!(
        r#"<IntegerParameterType name="U{bits}" signed="false">
            <IntegerDataEncoding sizeInBits="{bits}"/></IntegerParameterType>"#
    )
}

#[test]
fn parse_errors_say_what_is_wrong() {
    // That items parse, and a later one wins, is resolve.rs's own test.
    for (bad, says) in [
        ("overlap=reject", "is not issue:resolution"),
        ("nope:x", "no issue 'nope'"),
        ("overlap:maybe", "has no resolution 'maybe'"),
    ] {
        match Resolutions::parse([bad]) {
            Err(Error::Invalid(m)) => {
                let m = m.render(Spelling::CommandLine);
                assert!(m.contains(says), "{bad}: {m}")
            }
            other => panic!("{bad}: {other:?}"),
        }
    }
}

#[test]
fn the_generated_header_names_them() {
    let only = Options::current("overlap:runtime-error");
    let m = compile_with(&[&mission("", "")], &only);
    assert_eq!(m.resolve_open, ["overlap:runtime-error"]);
    let codes = [
        ("python", python::emit(&m, "test.xtce").unwrap()),
        ("rust", rust::emit(&m, "test.xtce", true)),
        ("c", c::emit(&m, "test.xtce", None).unwrap()),
    ];
    for (lang, code) in codes {
        let head: String = code.chars().take(2000).collect();
        assert!(
            head.contains("--resolve-open=overlap:runtime-error"),
            "{lang}: {head}"
        );
    }
}

/// Leaves out of a tests/interop document every type, parameter and
/// container of least significant bit first, whose layouts
/// space_packet_parser's departs from XTCE for.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The document with only its most significant bit first parts.
fn msb_only(text: &str) -> String {
    let mut out = String::new();
    let mut skip: Option<String> = None;
    for line in text.lines() {
        let t = line.trim_start();
        if let Some(end) = &skip {
            if t.starts_with(end.as_str()) {
                skip = None;
            }
            continue;
        }
        if t.starts_with('<') && t.contains("Lsb") && !t.starts_with("</") {
            if !t.ends_with("/>") {
                let tag = t[1..].split([' ', '>']).next().unwrap_or("");
                skip = Some(format!("</{tag}>"));
            }
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Decodes a tests/interop document's vectors with the generated Python
/// and the run-time codec, and compares them with the values another
/// implementation gave.
///
/// # Arguments
///
/// * `text`     - The document, or the part of it to check.
/// * `doc`      - The document's name in tests/interop.
/// * `flags`    - The `--resolve-open` and `--match-implementation`
///                items, as [`options`] takes them.
/// * `expected` - The suffix of the file of values to compare with.
/// * `orders`   - The containers to check.
/// * `back`     - Whether the generated Python must encode each packet
///                back to what decodes to the same values.
///
/// # Panics
///
/// If either codec gives other values, or a packet doesn't encode back.
fn check_interop(
    text: &str,
    doc: &str,
    flags: &'static str,
    expected: &str,
    orders: &[&str],
    back: bool,
) {
    let dir = support::top().join("tests/interop");
    let read = |s: &str| std::fs::read_to_string(dir.join(s)).unwrap();
    let want: Vec<String> = read(&format!("{doc}.{expected}"))
        .lines()
        .filter(|l| orders.iter().any(|o| l.starts_with(&format!("{o} "))))
        .map(String::from)
        .collect();
    let vectors = read(&format!("{doc}.vectors"));
    let vectors: Vec<&str> = vectors.split_whitespace().collect();
    let check = if back { "True" } else { "False" };
    let script = format!(
        r#"for c in {orders:?}:
    k = getattr(sat, c)
    for h in {vectors:?}:
        p = k.decode(bytes.fromhex(h))
        print(f"{{c}} {{h}}: " + " ".join(f"{{v:x}}" for v in vals(p)))
        if {check}:
            assert vals(k.decode(p.to_bytes())) == vals(p), (c, h)
"#
    );
    if let Some(got) = in_python(text, flags, &script) {
        assert_eq!(got, want, "{doc} {expected}: generated Python");
    }
    let m = runtime(text, flags);
    let mut got = Vec::new();
    for c in orders {
        let mut slots = Vec::new();
        loop {
            let path = format!("/Orders/{c}F{}", slots.len());
            if m.parameter(m.top(), &path).is_err() {
                break;
            }
            slots.push(path);
        }
        for h in &vectors {
            let hex = |d: &Datum| match d {
                Datum::Int(v) => format!("{v:x}"),
                other => panic!("not an integer: {other:?}"),
            };
            let vs =
                unpacked(&m, &format!("/Orders/{c}"), &unhex(h), &slots, hex)
                    .unwrap();
            got.push(format!("{c} {h}: {}", vs.join(" ")));
        }
    }
    assert_eq!(got, want, "{doc} {expected}: run-time codec");
}

/// Reads a tests/interop document. They are in XTCE 1.2's namespace, as
/// Yamcs and space_packet_parser were given them.
///
/// # Arguments
///
/// * `doc` - Its name in tests/interop.
///
/// # Returns
///
/// Its text.
fn interop(doc: &str) -> String {
    let path = support::top().join(format!("tests/interop/{doc}.xtce"));
    std::fs::read_to_string(path).unwrap()
}

/// Reads a tests/interop document in XTCE 1.3's namespace, for checks
/// that don't copy Yamcs's reading of elements in any namespace.
///
/// # Arguments
///
/// * `doc` - Its name in tests/interop.
///
/// # Returns
///
/// Its text.
fn interop_13(doc: &str) -> String {
    interop(doc).replace(
        "http://www.omg.org/spec/XTCE/20180204",
        "http://www.omg.org/spec/XTCE/20250214",
    )
}

/// What makes tcs-xtce read as Yamcs does, as the manual lists it: the
/// open points Yamcs reads its own way, and its departures from XTCE.
const YAMCS: &str =
    "fixed-value-short:reject,base-type-merge:replace-or-merge,\
                     command-container-base:extend,alarm-bounds:yamcs,\
                     calibrated-rounding:half-up,path-scope:upward,\
                     element-namespace:yamcs,bit-order:yamcs,\
                     partial-byte-order:yamcs,utf-byte-order:yamcs,\
                     container-size:yamcs";

#[test]
fn yamcs() {
    // The values Yamcs 5.14.1 gave, which tools/ in tests/interop made,
    // for every bit and byte order.
    for doc in ["orders", "aligned"] {
        let orders = ["BeMsb", "BeLsb", "LeMsb", "LeLsb"];
        check_interop(&interop(doc), doc, YAMCS, "yamcs", &orders, true);
    }
}

#[test]
fn space_packet_parser() {
    // The values space_packet_parser 6.2.0 gave, for the layouts that
    // read an open point (undefined 3) or that XTCE defines; it can't
    // encode, and its values of more than a byte that isn't whole bytes
    // may not fit their bits, so they aren't encoded back.
    for doc in ["orders", "aligned"] {
        let text = msb_only(&interop_13(doc));
        let orders = ["BeMsb", "LeMsb"];
        check_interop(
            &text,
            doc,
            "partial-byte-order:padded-bytes-reversed",
            "spp",
            &orders,
            false,
        );
    }
}

#[test]
fn space_packet_parser_with_its_departures() {
    // With its departures from XTCE too, it reads every bit order as most
    // significant bit first.
    for doc in ["orders", "aligned"] {
        let orders = ["BeMsb", "BeLsb", "LeMsb", "LeLsb"];
        let flags = "partial-byte-order:padded-bytes-reversed,bit-order:spp";
        check_interop(&interop_13(doc), doc, flags, "spp", &orders, false);
    }
}

#[test]
fn spp_layout_needs_most_significant_bit_first() {
    // space_packet_parser ignores bitOrder, which XTCE defines, so its
    // layout isn't offered for least significant bit first values, which
    // partial-bit-order alone lays out (Q-175-A), refusing them by default.
    let doc = container(
        r#"<IntegerParameterType name="U12" signed="false">
            <IntegerDataEncoding sizeInBits="12"
            byteOrder="leastSignificantByteFirst"
            bitOrder="leastSignificantBitFirst"/></IntegerParameterType>"#,
        r#"<Parameter name="A" parameterTypeRef="U12"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>"#,
        "",
    );
    let got = refused(&doc, "partial-byte-order:padded-bytes-reversed");
    assert!(got.contains("partial-bit-order"), "{got}");
    assert!(
        got.contains(
            "partial-byte-order:padded-bytes-reversed doesn't read it"
        ),
        "{got}"
    );
}

#[test]
fn lsb_first_fill() {
    // Undefined 3 read as C bit fields are laid out on a little-endian
    // machine: H a byte, then X 0xABC and Y 0xDEF, 12 bits each, filling
    // octets from their least significant bit, then Z a byte.
    let doc = container(
        &format!(
            r#"{}<IntegerParameterType name="U12" signed="false">
               <IntegerDataEncoding sizeInBits="12"
               byteOrder="leastSignificantByteFirst"/>
               </IntegerParameterType>"#,
            u(8)
        ),
        r#"<Parameter name="H" parameterTypeRef="U8"/>
           <Parameter name="X" parameterTypeRef="U12"/>
           <Parameter name="Y" parameterTypeRef="U12"/>
           <Parameter name="Z" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="H"/>
           <ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="Y"/>
           <ParameterRefEntry parameterRef="Z"/>"#,
        "",
    );
    let flags = "partial-byte-order:lsb-first-fill";
    let script = r#"p = sat.P(h=0x11, x=0xabc, y=0xdef, z=0x22)
print(p.to_bytes().hex())
print(" ".join(f"{v:x}" for v in vals(sat.P.decode(p.to_bytes()))))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["11bcfade22", "11 abc def 22"]);
    }
    let m = runtime(&doc, flags);
    let names: Vec<String> = ["H", "X", "Y", "Z"]
        .iter()
        .map(|n| format!("/Sat/{n}"))
        .collect();
    let got = unpacked(&m, "/Sat/P", &unhex("11bcfade22"), &names, debug);
    assert_eq!(
        got.unwrap(),
        ["Int(17)", "Int(2748)", "Int(3567)", "Int(34)"]
    );
    // The generated Rust and C read and write it with the run-time
    // library's Yamcs layout, the same one.
    let g = generated(&doc, flags);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("r.le_yamcs(12, "), "{rs}");
    assert!(rs.contains("w.le_yamcs(12, "), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    assert!(cs.contains("xtce_pk_read_le_yamcs(r, 12, "), "{cs}");
    assert!(cs.contains("xtce_pk_write_le_yamcs(w, 12, "), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // Under reject, as by default, the value is refused.
    let got = refused(&doc, "partial-byte-order:reject");
    assert!(got.contains("(undefined 3)"), "{got}");
    assert!(got.contains("lsb-first-fill"), "{got}");
    // An explicit mostSignificantBitFirst contradicts the reading, unless
    // a departure ignores bitOrder.
    let msb = doc.replace(
        r#"byteOrder="leastSignificantByteFirst""#,
        r#"byteOrder="leastSignificantByteFirst"
           bitOrder="mostSignificantBitFirst""#,
    );
    let got = refused(&msb, flags);
    assert!(got.contains("an explicit mostSignificantBitFirst"), "{got}");
    generated(&msb, "partial-byte-order:lsb-first-fill,bit-order:yamcs");
    // The departure copying Yamcs's layout and the reading are not given
    // together.
    let o = options("partial-byte-order:lsb-first-fill");
    let mut r = Resolutions::parse(o.resolve).unwrap();
    let got = r
        .match_implementations(["partial-byte-order:yamcs"])
        .unwrap_err()
        .render(Spelling::CommandLine);
    assert!(got.contains("given to --resolve-open too"), "{got}");
}

#[test]
fn partial_byte_order_octet_groups() {
    // Undefined 3 read as partial-bit-order:octet-groups reads a value
    // least significant bit first, mirrored: groups of 8 bits from the
    // value's start, each most significant bit first, the least
    // significant group first. H a byte, then X 0xABC and Y 0xDEF, 12
    // bits each, then Z a byte: 11, X's BC then A, Y's EF then D, 22.
    let types = format!(
        r#"{}<IntegerParameterType name="U12" signed="false">
           <IntegerDataEncoding sizeInBits="12"
           byteOrder="leastSignificantByteFirst"/>
           </IntegerParameterType>"#,
        u(8)
    );
    let params = r#"<Parameter name="H" parameterTypeRef="U8"/>
           <Parameter name="X" parameterTypeRef="U12"/>
           <Parameter name="Y" parameterTypeRef="U12"/>
           <Parameter name="Z" parameterTypeRef="U8"/>"#;
    let doc = container(
        &types,
        params,
        r#"<ParameterRefEntry parameterRef="H"/>
           <ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="Y"/>
           <ParameterRefEntry parameterRef="Z"/>"#,
        "",
    );
    let flags = "partial-byte-order:octet-groups";
    let script = r#"p = sat.P(h=0x11, x=0xabc, y=0xdef, z=0x22)
print(p.to_bytes().hex())
print(" ".join(f"{v:x}" for v in vals(sat.P.decode(p.to_bytes()))))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["11bcaefd22", "11 abc def 22"]);
    }
    let m = runtime(&doc, flags);
    let names: Vec<String> = ["H", "X", "Y", "Z"]
        .iter()
        .map(|n| format!("/Sat/{n}"))
        .collect();
    let p = unhex("11bcaefd22");
    assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.clone()));
    let got = unpacked(&m, "/Sat/P", &p, &names, debug);
    assert_eq!(
        got.unwrap(),
        ["Int(17)", "Int(2748)", "Int(3567)", "Int(34)"]
    );
    // X alone is BC A0, its last octet's four least significant bits
    // unused, as for any value most significant bit first.
    let alone = container(
        &types,
        params,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let m = runtime(&alone, flags);
    let p = unhex("bca0");
    assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.clone()));
    let x_only = ["/Sat/X".to_string()];
    let got = unpacked(&m, "/Sat/P", &p, &x_only, debug);
    assert_eq!(got.unwrap(), ["Int(2748)"]);
    // The generated Rust and C read and write it in the run-time
    // library's groups of 8 bits, most significant bit first, little
    // endian.
    let g = generated(&doc, flags);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(
        rs.contains("r.ordered(12, false, pk::ByteOrder::Little"),
        "{rs}"
    );
    assert!(
        rs.contains("w.ordered(12, false, pk::ByteOrder::Little"),
        "{rs}"
    );
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // Under reject, as by default, the value is refused, offering the
    // reading.
    let got = refused(&doc, "partial-byte-order:reject");
    assert!(got.contains("(undefined 3)"), "{got}");
    assert!(got.contains("octet-groups"), "{got}");
}

/// A little-endian unsigned integer parameter type, `L` and its size.
///
/// # Arguments
///
/// * `bits` - Its size in bits.
///
/// # Returns
///
/// The type's XML.
fn le(bits: u32) -> String {
    format!(
        r#"<IntegerParameterType name="L{bits}" signed="false">
            <IntegerDataEncoding sizeInBits="{bits}"
            byteOrder="leastSignificantByteFirst"/></IntegerParameterType>"#
    )
}

#[test]
fn yamcs_layout_shares_octets_only_with_its_own() {
    // Under the departure a little-endian value fills its octets from
    // their least significant bit, as Yamcs lays it out, where anything
    // else is placed from the most significant: X 0xABC in 12 bits and B
    // 5 in 4 bits after it would both be in the low half of the second
    // octet, BC 05, X's A lost. Yamcs may take that; tcs-xtce refuses it,
    // with B before X too.
    let flags = "partial-byte-order:yamcs";
    let types = format!("{}{}", le(12), u(4));
    let params = r#"<Parameter name="X" parameterTypeRef="L12"/>
                    <Parameter name="B" parameterTypeRef="U4"/>"#;
    let x = r#"<ParameterRefEntry parameterRef="X"/>"#;
    let b = r#"<ParameterRefEntry parameterRef="B"/>"#;
    for (entries, names) in [
        (format!("{x}{b}"), "X and B"),
        (format!("{b}{x}"), "B and X"),
    ] {
        let doc = container(&types, params, &entries, "");
        let got = refused(&doc, flags);
        for says in [
            "under --match-implementation partial-byte-order:yamcs",
            &format!("{names} may share an octet"),
            "opposite ends of it",
            "may overwrite the other's bits",
            "though Yamcs may not",
            "move one of them to an octet boundary",
            "make both little-endian",
            "leave the departure off",
        ] {
            assert!(got.contains(says), "{says}: {got}");
        }
    }
    // A packet ending part way through X's last octet leaves that octet's
    // four most significant bits to no entry, X's being its four least
    // significant: unused-bits:must-be-zero checks those four, where the
    // layout leaves them, under the departure and the reading alike;
    // unchecked, they are left alone.
    let doc = container(&types, params, x, "");
    let x_only = ["/Sat/X".to_string()];
    for zero in [
        "partial-byte-order:yamcs,unused-bits:must-be-zero",
        "partial-byte-order:lsb-first-fill,unused-bits:must-be-zero",
    ] {
        let m = runtime(&doc, zero);
        let p = unhex("bc0a");
        assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.clone()));
        let got = unpacked(&m, "/Sat/P", &p, &x_only, debug);
        assert_eq!(got.unwrap(), ["Int(2748)"], "{zero}");
        let e = unpacked(&m, "/Sat/P", &unhex("bc1a"), &x_only, debug);
        assert!(e.unwrap_err().contains("aren't zero"), "{zero}");
        let script = r#"print(" ".join(f"{v:x}" for v in vals(sat.P.decode(
    bytes.fromhex("bc0a")))))
print(attempt(lambda: sat.P.decode(bytes.fromhex("bc1a"))))
"#;
        if let Some(got) = in_python(&doc, zero, script) {
            assert_eq!(got, ["abc", "error Unused"], "{zero}");
        }
        let g = generated(&doc, zero);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("r.used_checked_fill(\"/Sat/P\")"), "{rs}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        assert!(cs.contains("xtce_pk_read_used_checked_fill(r, "), "{cs}");
        if have_cc() {
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
    let m = runtime(&doc, "partial-byte-order:yamcs,unused-bits:unchecked");
    let p = unhex("bc0a");
    assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.clone()));
    assert!(unpacked(&m, "/Sat/P", &unhex("bcfa"), &x_only, debug).is_ok());
    // A gap a location leaves in X's last octet would still be checked
    // where the stream places it, where X's bits are, and so is refused.
    let w = r#"<ParameterRefEntry parameterRef="B"><LocationInContainerInBits
        referenceLocation="previousEntry"><FixedValue>4</FixedValue>
        </LocationInContainerInBits></ParameterRefEntry>"#;
    let doc = container(&types, params, &format!("{x}{w}"), "");
    let got =
        refused(&doc, "partial-byte-order:yamcs,unused-bits:must-be-zero");
    assert!(got.contains("a gap a location may leave"), "{got}");
    assert!(got.contains("bits checked may be X's"), "{got}");
    assert!(got.contains("leave the departure off"), "{got}");
    // Little-endian values share octets with each other, and a run of
    // them that starts and ends on octet boundaries is read and written
    // as Yamcs does: H a byte, X 0x1234 in 16 bits, Y 0xABC in 12 and Z 5
    // in 4, then W a byte.
    let doc = container(
        &format!("{}{}{}{}", u(8), le(16), le(12), le(4)),
        r#"<Parameter name="H" parameterTypeRef="U8"/>
           <Parameter name="X" parameterTypeRef="L16"/>
           <Parameter name="Y" parameterTypeRef="L12"/>
           <Parameter name="Z" parameterTypeRef="L4"/>
           <Parameter name="W" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="H"/>
           <ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="Y"/>
           <ParameterRefEntry parameterRef="Z"/>
           <ParameterRefEntry parameterRef="W"/>"#,
        "",
    );
    let m = runtime(&doc, flags);
    let p = unhex("113412bc5a22");
    assert_eq!(round_trip(&m, "/Sat/P", false, &p), Ok(p.clone()));
    let names: Vec<String> = ["H", "X", "Y", "Z", "W"]
        .iter()
        .map(|n| format!("/Sat/{n}"))
        .collect();
    let got = unpacked(&m, "/Sat/P", &p, &names, debug);
    assert_eq!(
        got.unwrap(),
        ["Int(17)", "Int(4660)", "Int(2748)", "Int(5)", "Int(34)"]
    );
}

/// A container with one string of a character set, after an 8-bit size
/// tag.
///
/// # Arguments
///
/// * `cs` - The character set.
/// * `bo` - The byteOrder, or "".
///
/// # Returns
///
/// The document.
fn string_doc(cs: &str, bo: &str) -> String {
    let bo = if bo.is_empty() {
        String::new()
    } else {
        format!(r#" byteOrder="{bo}""#)
    };
    container(
        &format!(
            r#"<StringParameterType name="T"><StringDataEncoding
                encoding="{cs}"{bo}><Variable maxSizeInBits="128"><LeadingSize
                sizeInBitsOfSizeTag="8"/></Variable></StringDataEncoding>
                </StringParameterType>"#
        ),
        r#"<Parameter name="S" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    )
}

#[test]
fn byte_order_mark() {
    // Each resolution, character set and byteOrder, and what "A" is on
    // the wire. Either way a string is read in the order its mark gives,
    // and one without a mark is refused, as XTCE requires one.
    let le = "leastSignificantByteFirst";
    for (flags, cs, bo, wire) in [
        ("", "UTF-16", "", "04feff0041"),
        ("", "UTF-32", "", "080000feff00000041"),
        ("", "UTF-16", le, "04fffe4100"),
        (
            "utf-byte-order:always-big-endian",
            "UTF-16",
            le,
            "04feff0041",
        ),
        (
            "utf-byte-order:always-big-endian",
            "UTF-32",
            le,
            "080000feff00000041",
        ),
    ] {
        // "A" big endian after its size, without a byte order mark.
        let plain = if cs == "UTF-16" {
            "020041"
        } else {
            "0400000041"
        };
        let script = format!(
            r#"print(sat.P(s="A").to_bytes().hex())
print(sat.P.decode(bytes.fromhex("{wire}")).s)
print(attempt(lambda: sat.P.decode(bytes.fromhex("{plain}")).s))
"#
        );
        if let Some(got) = in_python(&string_doc(cs, bo), flags, &script) {
            assert_eq!(
                got,
                [wire, "A", "error InvalidString"],
                "{flags} {cs} {bo}"
            );
        }
    }
}

#[test]
fn byte_order_mark_departures() {
    // Each departure, character set, and what "A" is on the wire: Java's
    // UTF-16 writes a mark, its UTF-32 none, and either reads a string
    // without one big endian; space_packet_parser's has no mark at all.
    for (flags, cs, wire) in [
        ("utf-byte-order:yamcs", "UTF-16", "04feff0041"),
        ("utf-byte-order:yamcs", "UTF-32", "0400000041"),
        ("utf-byte-order:spp", "UTF-16", "020041"),
        ("utf-byte-order:spp", "UTF-32", "0400000041"),
    ] {
        let plain = if cs == "UTF-16" {
            "020041"
        } else {
            "0400000041"
        };
        let script = format!(
            r#"print(sat.P(s="A").to_bytes().hex())
print(sat.P.decode(bytes.fromhex("{wire}")).s)
print(attempt(lambda: sat.P.decode(bytes.fromhex("{plain}")).s))
"#
        );
        if let Some(got) = in_python(&string_doc(cs, ""), flags, &script) {
            assert_eq!(got, [wire, "A", "A"], "{flags} {cs}");
        }
    }
}

#[test]
fn spline_outside() {
    // A spline through (0, 0) and (10, 20) that doesn't extrapolate:
    // a raw value outside refused at run time, or the nearer end point's
    // value, in the generated Python run and the Rust and C emitted.
    let doc = container(
        r#"<FloatParameterType name="T">
            <IntegerDataEncoding sizeInBits="8" encoding="twosComplement">
            <DefaultCalibrator><SplineCalibrator>
            <SplinePoint raw="0" calibrated="0"/>
            <SplinePoint raw="10" calibrated="20"/>
            </SplineCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    );
    let script = r#"for b in (b"\x05", b"\xfb", b"\x0f"):
    print(attempt(lambda: sat.P.decode(b).s))
"#;
    let r = "spline-outside:runtime-error";
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(got, ["10.0", "error Calibration", "error Calibration"]);
    }
    let r = "spline-outside:clamp";
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(got, ["10.0", "0.0", "20.0"]);
    }
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains(".clamp(0.0_f64, 10.0_f64)"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    assert!(cs.contains(" < 0.0 ? 0.0 : "), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    let cs = c::emit(&generated(&doc, ""), "test.xtce", None).unwrap();
    assert!(!cs.contains(" < 0.0 ? 0.0 : "), "{cs}");
}

#[test]
fn excluded_value() {
    // N, then A only where N is 1, then C: a value given for A where N
    // isn't 1 refused by default, or dropped, in the generated Python run
    // and the Rust and C emitted (undefined 97).
    let doc = container(
        &u(8),
        r#"<Parameter name="N" parameterTypeRef="U8"/>
           <Parameter name="A" parameterTypeRef="U8"/>
           <Parameter name="C" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/>
           <ParameterRefEntry parameterRef="A"><IncludeCondition>
             <Comparison parameterRef="N" value="1"/>
           </IncludeCondition></ParameterRefEntry>
           <ParameterRefEntry parameterRef="C"/>"#,
        "",
    );
    let script = r#"for p in (sat.P(n=1, a=0xaa, c=0xbb), sat.P(n=0, c=0xbb),
          sat.P(n=0, a=0xaa, c=0xbb), sat.P(n=1, c=0xbb)):
    print(attempt(lambda: p.to_bytes().hex()))
"#;
    for r in ["", "excluded-value:runtime-error"] {
        if let Some(got) = in_python(&doc, r, script) {
            let want = ["01aabb", "00bb", "error Excluded", "error Missing"];
            assert_eq!(got, want, "{r}");
        }
        let g = generated(&doc, r);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("} else if self.a.is_some() {"), "{rs}");
        assert!(rs.contains("include condition /Sat/N == 1 doesn't"), "{rs}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        assert!(cs.contains("if (p->has_a)"), "{cs}");
        assert!(cs.contains("XTCE_PK_EXCLUDED, \"A\""), "{cs}");
        if have_cc() {
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
    let r = "excluded-value:ignore";
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(got, ["01aabb", "00bb", "00bb", "error Missing"]);
    }
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(!rs.contains("PacketError::Excluded"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    assert!(!cs.contains("XTCE_PK_EXCLUDED"), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // Refusing the document isn't offered.
    let got = Resolutions::parse(["excluded-value:reject"]).unwrap_err();
    let got = got.to_string();
    assert!(
        got.contains("its resolutions are runtime-error, ignore"),
        "{got}"
    );
}

/// A command Base of one argument, Op, with an initialValue of 5; Set,
/// which extends it, assigning Op 5; and Maybe, of an argument Go, whose
/// container includes Set's where Go is 1.
const MAYBE_SET: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<xtce:SpaceSystem xmlns:xtce="http://www.omg.org/spec/XTCE/20250214"
    name="Sat">
 <xtce:CommandMetaData>
  <xtce:ArgumentTypeSet>
   <xtce:IntegerArgumentType name="U8" signed="false" sizeInBits="8">
    <xtce:IntegerDataEncoding sizeInBits="8"/>
   </xtce:IntegerArgumentType>
  </xtce:ArgumentTypeSet>
  <xtce:MetaCommandSet>
   <xtce:MetaCommand name="Base">
    <xtce:ArgumentList>
     <xtce:Argument name="Op" argumentTypeRef="U8" initialValue="5"/>
    </xtce:ArgumentList>
    <xtce:CommandContainer name="BasePacket">
     <xtce:EntryList>
      <xtce:ArgumentRefEntry argumentRef="Op"/>
     </xtce:EntryList>
    </xtce:CommandContainer>
   </xtce:MetaCommand>
   <xtce:MetaCommand name="Set">
    <xtce:BaseMetaCommand metaCommandRef="Base">
     <xtce:ArgumentAssignmentList>
      <xtce:ArgumentAssignment argumentName="Op" argumentValue="5"/>
     </xtce:ArgumentAssignmentList>
    </xtce:BaseMetaCommand>
    <xtce:CommandContainer name="SetPacket">
     <xtce:EntryList/>
     <xtce:BaseContainer containerRef="BasePacket"/>
    </xtce:CommandContainer>
   </xtce:MetaCommand>
   <xtce:MetaCommand name="Maybe">
    <xtce:ArgumentList>
     <xtce:Argument name="Go" argumentTypeRef="U8" initialValue="0"/>
    </xtce:ArgumentList>
    <xtce:CommandContainer name="MaybePacket">
     <xtce:EntryList>
      <xtce:ArgumentRefEntry argumentRef="Go"/>
      <xtce:ContainerRefEntry containerRef="SetPacket">
       <xtce:IncludeCondition>
        <xtce:Comparison value="1">
         <xtce:ArgumentInstanceRef argumentRef="Go"/>
        </xtce:Comparison>
       </xtce:IncludeCondition>
      </xtce:ContainerRefEntry>
     </xtce:EntryList>
    </xtce:CommandContainer>
   </xtce:MetaCommand>
  </xtce:MetaCommandSet>
 </xtce:CommandMetaData>
</xtce:SpaceSystem>
"#;

#[test]
fn excluded_value_counts_no_initial_value() {
    // Where Go is 0, Set's copy is left out, Op with it. Op's
    // initialValue is no value the program gave, and isn't refused as one
    // left out (undefined 97): in the run-time codec, the generated
    // Python run and the generated C run.
    let r = "included-assignment:checked,excluded-value:runtime-error";
    let m = runtime(MAYBE_SET, r);
    let maybe = m.meta_command(m.top(), "/Sat/Maybe").unwrap();
    let go = m.argument_slots(maybe, "Go").unwrap().get(0).unwrap();
    let mut store = m.store();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
    let got = m.pack(maybe, &store, &mut out).map_err(|e| m.describe(&e));
    assert_eq!(got.map(<[u8]>::to_vec), Ok(vec![0]));
    store.set(go, Datum::Int(1)).unwrap();
    let got = m.pack(maybe, &store, &mut out).map_err(|e| m.describe(&e));
    assert_eq!(got.map(<[u8]>::to_vec), Ok(vec![1, 5]));
    let script = r#"for p in (sat.Maybe(), sat.Maybe(go=1, op=5),
          sat.Maybe(go=0, op=5)):
    print(attempt(lambda: p.to_bytes().hex()))
"#;
    if let Some(got) = in_python(MAYBE_SET, r, script) {
        assert_eq!(got, ["00", "0105", "error Excluded"]);
    }
    let g = generated(MAYBE_SET, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("} else if self.op.is_some() {"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    let main = r#"int main(void)
{
	uint8_t out[sat_Maybe_MAX_BYTES];
	size_t len = 0;
	xtce_pk_error err;
	sat_Maybe p;
	sat_Maybe_init(&p);
	int rc = sat_Maybe_encode(&p, out, sizeof out, &len, &err);
	printf("%d %zu %02x\n", rc, len, out[0]);
	p.has_op = true;
	p.op = 5;
	rc = sat_Maybe_encode(&p, out, sizeof out, &len, &err);
	printf("%d\n", rc == XTCE_PK_EXCLUDED);
	return 0;
}
"#;
    if let Some(got) = run_c(&cs, main) {
        assert_eq!(got, "0 1 00\n1\n");
    }
}

#[test]
fn check_location() {
    // P holds X and S with a Checksum that names no field for its value
    // (undefined 104): refused by default; under check-location:ignore,
    // and the tcsxtce-0 pin, the generated Python, Rust and C are those of
    // P without the check, any S read and written as it is, and the
    // command line warns as it generates them.
    let params = r#"<Parameter name="X" parameterTypeRef="U8"/>
           <Parameter name="S" parameterTypeRef="U8"/>"#;
    let entries = r#"<ParameterRefEntry parameterRef="X"/>
           <ParameterRefEntry parameterRef="S"/>"#;
    let doc = container(
        &u(8),
        params,
        entries,
        "<BinaryEncoding><ErrorDetectCorrect><Checksum name=\"sum8\"/>\
         </ErrorDetectCorrect></BinaryEncoding>",
    );
    let plain = container(&u(8), params, entries, "");
    let got = refused(&doc, "check-location:reject");
    assert!(
        got.contains("--resolve-open check-location:reject rejects it"),
        "{got}"
    );
    assert!(
        got.contains("give check-location its other resolution, ignore"),
        "{got}"
    );
    assert_default_rejects(&doc, "check-location");
    let script = r#"print(sat.P(x=0x12, s=0x34).to_bytes().hex())
print(vals(sat.P.decode(bytes.fromhex("12ff"))))
"#;
    for r in ["check-location:ignore", ""] {
        if let Some(got) = in_python(&doc, r, script) {
            assert_eq!(got, ["1234", "[18, 255]"], "{r}");
        }
        let (g, p) = (generated(&doc, r), generated(&plain, r));
        let w = g.warnings.join("\n");
        assert!(w.contains("a Checksum sum8 with no parameterRef"), "{w}");
        assert!(w.contains("neither computed nor verified"), "{w}");
        assert_eq!(
            rust::emit(&g, "test.xtce", true),
            rust::emit(&p, "test.xtce", true),
            "{r}"
        );
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        assert_eq!(cs, c::emit(&p, "test.xtce", None).unwrap(), "{r}");
        assert_eq!(
            python::emit(&g, "test.xtce").unwrap(),
            python::emit(&p, "test.xtce").unwrap(),
            "{r}"
        );
    }
    // The command line warns at generation time, since the generated code
    // can't, and refuses without the reading.
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("check.xtce");
    std::fs::write(&file, &doc).unwrap();
    let f = file.to_string_lossy().into_owned();
    for lang in ["rust", "c", "python"] {
        let run = |extra: &[&str]| {
            let mut args: Vec<String> =
                extra.iter().map(|a| a.to_string()).collect();
            args.extend([f.clone(), "-".into(), "--lang".into(), lang.into()]);
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let status = tcs_xtce::cli::run(&args, &mut out, &mut err);
            (status, String::from_utf8(err).unwrap())
        };
        let (status, err) = run(&[]);
        assert_ne!(status, 0, "{lang}");
        assert!(
            err.contains("--resolve-open check-location:reject rejects it"),
            "{lang}: {err}"
        );
        let (status, err) = run(&["--resolve-open", "check-location:ignore"]);
        assert_eq!(status, 0, "{lang}: {err}");
        assert!(
            err.contains("tcs-xtce: warning: ")
                && err.contains("under --resolve-open check-location:ignore")
                && err.contains("neither computed nor verified"),
            "{lang}: {err}"
        );
    }
}

/// A document whose 8-bit enumeration Sel, labels A (1) and S (2),
/// chooses the parameter of an IndirectParameterRefEntry in P, between
/// Sel and C; and whose U includes abstract container Base, holding N,
/// then C: X, derived from Base where N is 1, holds A and S, and Y, where
/// N is 2, W and S.
///
/// # Returns
///
/// The document.
fn not_chosen() -> String {
    mission(
        r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
             <EnumeratedParameterType name="Pick">
               <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
                 <Enumeration value="1" label="A"/>
                 <Enumeration value="2" label="S"/>
               </EnumerationList></EnumeratedParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="Sel" parameterTypeRef="Pick"/>
             <Parameter name="N" parameterTypeRef="U8"/>
             <Parameter name="A" parameterTypeRef="U8"/>
             <Parameter name="S" parameterTypeRef="U8"/>
             <Parameter name="W" parameterTypeRef="U8"/>
             <Parameter name="C" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet>
             <SequenceContainer name="P"><EntryList>
               <ParameterRefEntry parameterRef="Sel"/>
               <IndirectParameterRefEntry>
                 <ParameterInstance parameterRef="Sel"/>
               </IndirectParameterRefEntry>
               <ParameterRefEntry parameterRef="C"/>
             </EntryList></SequenceContainer>
             <SequenceContainer name="Base" abstract="true"><EntryList>
               <ParameterRefEntry parameterRef="N"/></EntryList>
             </SequenceContainer>
             <SequenceContainer name="X"><EntryList>
               <ParameterRefEntry parameterRef="A"/>
               <ParameterRefEntry parameterRef="S"/></EntryList>
               <BaseContainer containerRef="Base"><RestrictionCriteria>
                 <Comparison parameterRef="N" value="1"/>
               </RestrictionCriteria></BaseContainer>
             </SequenceContainer>
             <SequenceContainer name="Y"><EntryList>
               <ParameterRefEntry parameterRef="W"/>
               <ParameterRefEntry parameterRef="S"/></EntryList>
               <BaseContainer containerRef="Base"><RestrictionCriteria>
                 <Comparison parameterRef="N" value="2"/>
               </RestrictionCriteria></BaseContainer>
             </SequenceContainer>
             <SequenceContainer name="U"><EntryList>
               <ContainerRefEntry containerRef="Base"/>
               <ParameterRefEntry parameterRef="C"/>
             </EntryList></SequenceContainer>
           </ContainerSet>"#,
        "",
    )
}

#[test]
fn excluded_value_not_chosen() {
    // A value given for a parameter an IndirectParameterRefEntry didn't
    // choose, or for an entry of a container derived from an included
    // abstract one that wasn't chosen: refused by default, or dropped, in
    // the generated Python run and the Rust and C emitted (undefined 97).
    // Base's N is always written. In generated code each entry is a field
    // of its own: U's s is X's S, written where X is chosen, and s2 is
    // Y's, which is then left out.
    let doc = not_chosen();
    let script = r#"for p in (sat.P(sel=sat.Pick.A, a=9, c=7),
          sat.P(sel=sat.Pick.S, a=9, s=5, c=7),
          sat.U(n=1, a=9, s=5, c=7), sat.U(n=1, a=9, s=5, s2=5, c=7),
          sat.U(n=3, c=7), sat.U(n=3, s=5, c=7)):
    print(attempt(lambda: p.to_bytes().hex()))
for p in (sat.P(sel=sat.Pick.S, a=9, s=5, c=7),
          sat.U(n=1, a=9, s=5, w_=8, c=7), sat.U(n=3, s=5, c=7)):
    try:
        p.to_bytes()
    except pk.PacketError as e:
        print(e.what[0], "|", e)
"#;
    for r in [
        "dynamic-match:first,unlisted-enum:runtime-error",
        "dynamic-match:first,unlisted-enum:runtime-error,\
         excluded-value:runtime-error",
    ] {
        if let Some(got) = in_python(&doc, r, script) {
            let want = [
                "010907",
                "error Excluded",
                "01090507",
                "error Excluded",
                "0307",
                "error Excluded",
            ];
            assert_eq!(got[..6], want, "{r}");
            let (field, msg) = got[6].split_once(" | ").unwrap();
            assert_eq!(field, "A", "{r}");
            assert!(
                msg.contains(
                    "/Sat/Sel == S chose parameter /Sat/S for the \
                     IndirectParameterRefEntry that could hold it"
                ),
                "{r}: {msg}"
            );
            assert!(msg.contains("excluded-value:ignore"), "{r}: {msg}");
            let (field, msg) = got[7].split_once(" | ").unwrap();
            assert_eq!(field, "W", "{r}");
            assert!(
                msg.contains(
                    "container /Sat/X, derived from abstract container \
                     /Sat/Base, was chosen instead of the one holding it, as \
                     its restriction criteria /Sat/N == 1 hold"
                ),
                "{r}: {msg}"
            );
            let (field, msg) = got[8].split_once(" | ").unwrap();
            assert_eq!(field, "S", "{r}");
            assert!(
                msg.contains(
                    "no container derived from abstract container /Sat/Base \
                     was chosen"
                ),
                "{r}: {msg}"
            );
        }
        let g = generated(&doc, r);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("if self.a.is_some() && !taken"), "{rs}");
        assert!(rs.contains("if self.s2.is_some() && !taken"), "{rs}");
        assert!(rs.contains("chose parameter /Sat/S for the"), "{rs}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        assert!(cs.contains("XTCE_PK_EXCLUDED, \"A\""), "{cs}");
        assert!(cs.contains("XTCE_PK_EXCLUDED, \"W\""), "{cs}");
        if have_cc() {
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
    let r = "dynamic-match:first,unlisted-enum:runtime-error,\
             excluded-value:ignore";
    if let Some(got) = in_python(&doc, r, script) {
        let want = ["010907", "020507", "01090507", "01090507", "0307", "0307"];
        assert_eq!(got, want);
    }
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(!rs.contains("PacketError::Excluded"), "{rs}");
    assert!(!rs.contains("let mut taken"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    assert!(!cs.contains("XTCE_PK_EXCLUDED"), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
}

#[test]
fn strip_nul_ends_at_a_zero_code_unit_in_generated_code() {
    // UTF-16BE "A€" padded with one zero code unit: under
    // nul-width:whole-character a zero byte that is half of a code unit
    // ends nothing. The generated Python reads it
    // through the runtime's string reader, as the Rust and C do; the
    // emitted terminator is the whole zero code unit.
    let doc = container(
        r#"<StringParameterType name="T">
            <StringDataEncoding encoding="UTF-16BE"><SizeInBits><Fixed>
            <FixedValue>48</FixedValue></Fixed></SizeInBits>
            </StringDataEncoding></StringParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    );
    let script = r#"print(repr(sat.P.decode(bytes.fromhex("0041 20ac 0000")).s))
print(sat.P(s="A\u20ac").to_bytes().hex())
"#;
    let r = "string-fixed-padding:strip-nul,nul-width:whole-character";
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(got, ["'A€'", "004120ac0000"]);
    }
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("terminator: Some(&[0x00, 0x00])"), "{rs}");
}

#[test]
fn fixed_string() {
    let doc = container(
        r#"<StringParameterType name="T"><StringDataEncoding><SizeInBits><Fixed>
            <FixedValue>32</FixedValue></Fixed></SizeInBits>
            </StringDataEncoding></StringParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    );
    let s = ["/Sat/S".to_string()];
    let script = r#"print(repr(sat.P.decode(b"AB\0C").s))
print(attempt(lambda: sat.P(s="AB").to_bytes()))
print(sat.P(s="ABCD").to_bytes())
"#;
    // The whole field, as the Green Book says, both ways: a shorter string
    // is refused, where tcs-xtce once padded it with zeros.
    let r = "string-fixed-padding:keep-padding";
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(got, ["'AB\\x00C'", "error OutOfRange", "b'ABCD'"]);
    }
    let m = runtime(&doc, r);
    let got = unpacked(&m, "/Sat/P", b"AB\0C", &s, debug).unwrap();
    assert_eq!(got, [format!("{:?}", Datum::Str("AB\0C"))]);
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("must_fill: true"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    // The spec's last fields: tag_unit, must_fill, always_terminated and
    // sized, however the line is wrapped.
    let flat = cs.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("false, 0, true, false, false};"), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // Or ending at the first NUL character, as a TerminationChar of 00, both
    // ways: a shorter string is followed by a NUL and zeros.
    let r = "string-fixed-padding:strip-nul";
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(got, ["'AB'", "b'AB\\x00\\x00'", "b'ABCD'"]);
    }
    let m = runtime(&doc, r);
    let got = unpacked(&m, "/Sat/P", b"AB\0C", &s, debug).unwrap();
    assert_eq!(got, [format!("{:?}", Datum::Str("AB"))]);
}

#[test]
fn string_size_tag_and_terminator_in_generated_code() {
    // size-tag-unit:bits and string-size-includes:counted-apart, in the
    // generated Python run, and in the generated Rust and C emitted with
    // the flags the run-time library reads.
    let doc = container(
        r#"<StringParameterType name="T"><StringDataEncoding
            encoding="US-ASCII"><Variable maxSizeInBits="32">
            <LeadingSize sizeInBitsOfSizeTag="16"/></Variable>
            </StringDataEncoding></StringParameterType>
          <StringParameterType name="U"><StringDataEncoding
            encoding="US-ASCII"><SizeInBits><Fixed>
            <FixedValue>32</FixedValue></Fixed>
            <TerminationChar>00</TerminationChar></SizeInBits>
            </StringDataEncoding></StringParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="T"/>
          <Parameter name="Z" parameterTypeRef="U"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>
          <ParameterRefEntry parameterRef="Z"/>"#,
        "",
    );
    let r = "size-tag-unit:bits,string-size-includes:counted-apart";
    let script = r#"b = sat.P(s="ABCD", z="WXYZ").to_bytes()
print(b.hex())
print(vals(sat.P.decode(b)))
print(attempt(lambda: sat.P.decode(bytes.fromhex("0020414243445758595a41"))))
"#;
    if let Some(got) = in_python(&doc, r, script) {
        assert_eq!(
            got,
            [
                "0020414243445758595a00",
                "['ABCD', 'WXYZ']",
                "error Unterminated"
            ]
        );
    }
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("tag_unit: pk::TagUnit::Bits"), "{rs}");
    assert!(rs.contains("always_terminated: true"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    let flat = cs.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("false, 1, false, false, false};"), "{cs}");
    assert!(flat.contains("false, 0, false, true, false};"), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
}

/// A document whose P holds N, an 8-bit size in bytes, then S, a
/// US-ASCII string ended by a NUL within the N bytes a DynamicValue
/// gives it, then C, an 8-bit value.
///
/// # Returns
///
/// The document.
fn terminated_in_allocation() -> String {
    container(
        &format!(
            r#"{}<StringParameterType name="T"><StringDataEncoding
            encoding="US-ASCII"><Variable maxSizeInBits="64">
            <DynamicValue><ParameterInstanceRef parameterRef="N"/>
            <LinearAdjustment slope="8"/></DynamicValue>
            <TerminationChar>00</TerminationChar></Variable>
            </StringDataEncoding></StringParameterType>"#,
            u(8)
        ),
        r#"<Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="S" parameterTypeRef="T"/>
          <Parameter name="C" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/>
          <ParameterRefEntry parameterRef="S"/>
          <ParameterRefEntry parameterRef="C"/>"#,
        "",
    )
}

#[test]
fn missing_terminator() {
    // A string whose size N gives holds no terminator within it: refused
    // by default, decoding and encoding, or the string taken to the end
    // of its size, in the generated Python run, the Rust and C emitted
    // and the run-time codec (undefined 102).
    let doc = terminated_in_allocation();
    let script = r#"for h in ("03414200cc", "03414243cc"):
    print(attempt(lambda: vals(sat.P.decode(bytes.fromhex(h)))))
for s in ("AB", "ABC"):
    print(attempt(lambda: sat.P(n=3, s=s, c=0xcc).to_bytes().hex()))
"#;
    let s = ["/Sat/S".to_string(), "/Sat/C".to_string()];
    // These tests start from tcs-xtce 0's defaults, so runtime-error, the
    // default now, is asked for; tests/packets.rs and the C and Python
    // tests of the demo mission check the default itself.
    let r = "string-sizes:tag-or-terminator,string-size-includes:counted-in,\
             missing-terminator:runtime-error";
    if let Some(got) = in_python(&doc, r, script) {
        let want = [
            "[3, 'AB', 204]",
            "error Unterminated",
            "03414200cc",
            "error TooLong",
        ];
        assert_eq!(got, want);
    }
    let g = generated(&doc, r);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("always_terminated: true"), "{rs}");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    // always_terminated, then sized, which only
    // xtce_pk_string_spec_sized sets.
    assert!(cs.contains("false, 0, false, true, false};"), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // The run-time codec, read with tcs-xtce 0's defaults, which give
    // fill-allocation unless runtime-error is asked for.
    let m = runtime(&doc, "missing-terminator:runtime-error");
    let got = unpacked(&m, "/Sat/P", &unhex("03414243cc"), &s, debug);
    let got = got.unwrap_err();
    assert!(got.contains("must end with its termination"), "{got}");
    assert!(got.contains("missing-terminator:fill-allocation"), "{got}");
    // tcs-xtce 0's reading, fill-allocation, asked for or pinned.
    for r in [
        "string-sizes:tag-or-terminator,string-size-includes:counted-in,\
         missing-terminator:fill-allocation",
        "string-sizes:tag-or-terminator,string-size-includes:counted-in",
    ] {
        if let Some(got) = in_python(&doc, r, script) {
            let want = [
                "[3, 'AB', 204]",
                "[3, 'ABC', 204]",
                "03414200cc",
                "03414243cc",
            ];
            assert_eq!(got, want, "{r}");
        }
        let g = generated(&doc, r);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(!rs.contains("always_terminated: true"), "{rs}");
    }
    let m = runtime(&doc, "");
    let got = unpacked(&m, "/Sat/P", &unhex("03414243cc"), &s, debug);
    let want = [
        format!("{:?}", Datum::Str("ABC")),
        format!("{:?}", Datum::Int(0xcc)),
    ];
    assert_eq!(got.unwrap(), want);
    // Refusing the document isn't offered.
    let got = Resolutions::parse(["missing-terminator:reject"]).unwrap_err();
    let got = got.to_string();
    assert!(
        got.contains("its resolutions are runtime-error, fill-allocation"),
        "{got}"
    );
}

#[test]
fn charset_byte_order() {
    let doc = string_doc("UTF-16LE", "mostSignificantByteFirst");
    let script = "print(sat.P(s=\"A\").to_bytes().hex())\n";
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["024100"]);
    }
    let m = generated(&doc, "");
    assert!(
        m.warnings
            .iter()
            .any(|w| w.contains("UTF-16LE's own byte order")),
        "{:?}",
        m.warnings
    );
    if let Some(got) =
        in_python(&doc, "charset-byte-order:attribute-wins", script)
    {
        assert_eq!(got, ["020041"]);
    }
    refused(&doc, "charset-byte-order:reject");
    assert_default_rejects(&doc, "charset-byte-order");
    // A written byteOrder wins under written-wins.
    if let Some(got) =
        in_python(&doc, "charset-byte-order:written-wins", script)
    {
        assert_eq!(got, ["020041"]);
    }
}

#[test]
fn charset_byte_order_over_the_default() {
    // Without a byteOrder, the schema's default, mostSignificantByteFirst,
    // contradicts UTF-16LE and UTF-32LE too (contradictory 1).
    let script = "print(sat.P(s=\"A\").to_bytes().hex())\n";
    for (cs, own, msb) in [
        ("UTF-16LE", "024100", "020041"),
        ("UTF-32LE", "0441000000", "0400000041"),
    ] {
        let doc = string_doc(cs, "");
        let m = refused(&doc, "charset-byte-order:reject");
        assert!(
            m.contains(&format!("encoding {cs} with no byteOrder"))
                && m.contains("schema default is mostSignificantByteFirst"),
            "{m}"
        );
        assert_default_rejects(&doc, "charset-byte-order");
        // The character set's own order, under charset-wins and
        // written-wins, as nothing is written; the default under
        // attribute-wins. Each with a warning.
        for (flags, want, says) in [
            ("charset-byte-order:charset-wins", own, "own byte order"),
            ("charset-byte-order:written-wins", own, "own byte order"),
            (
                "charset-byte-order:attribute-wins",
                msb,
                "default byteOrder",
            ),
        ] {
            let m = generated(&doc, flags);
            assert!(
                m.warnings.iter().any(|w| w.contains(says)),
                "{flags}: {:?}",
                m.warnings
            );
            if let Some(got) = in_python(&doc, flags, script) {
                assert_eq!(got, [want], "{cs} {flags}");
            }
        }
        // tcs-xtce 0 took its own order without a warning, as its pin
        // does still.
        let m = generated(&doc, "charset-byte-order:tcsxtce-0");
        assert!(
            !m.warnings.iter().any(|w| w.contains("byte order")),
            "{:?}",
            m.warnings
        );
        if let Some(got) =
            in_python(&doc, "charset-byte-order:tcsxtce-0", script)
        {
            assert_eq!(got, [own], "{cs}");
        }
    }
    // A big-endian character set agrees with the default, so nothing is
    // refused or warned of.
    for cs in ["UTF-16BE", "UTF-32BE"] {
        let doc = string_doc(cs, "");
        let m = generated(&doc, "charset-byte-order:reject");
        assert!(m.warnings.is_empty(), "{cs}: {:?}", m.warnings);
    }
}

/// A document with one meta-command, C, of one 8-bit argument A.
///
/// # Arguments
///
/// * `entries` - Its container's entries after A.
/// * `binary`  - Its container's BinaryEncoding, or "".
///
/// # Returns
///
/// The document.
fn command_doc(entries: &str, binary: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
                </ArgumentTypeSet><MetaCommandSet><MetaCommand name="C">
                <ArgumentList><Argument name="A" argumentTypeRef="U8"/>
                </ArgumentList><CommandContainer name="CC">{binary}<EntryList>
                <ArgumentRefEntry argumentRef="A"/>{entries}</EntryList>
                </CommandContainer></MetaCommand></MetaCommandSet>"#
        ),
    )
}

#[test]
fn fixed_value_short() {
    let doc = command_doc(
        r#"<FixedValueEntry binaryValue="01" sizeInBits="16"/>"#,
        "",
    );
    let script = "print(sat.C(a=7).to_bytes().hex())\n";
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["070001"]);
    }
    let got = refused(&doc, "fixed-value-short:reject");
    assert!(got.contains("fewer than its 16 bits"), "{got}");
    assert_default_rejects(&doc, "fixed-value-short");
}

#[test]
fn container_size() {
    let doc = command_doc(
        "",
        "<BinaryEncoding><SizeInBits><FixedValue>32</FixedValue>\
         </SizeInBits></BinaryEncoding>",
    );
    let script = "print(sat.C(a=7).to_bytes().hex())\n";
    // Yamcs leaves a command container's SizeInBits out.
    for (flags, want) in [("", "07000000"), ("container-size:yamcs", "07")] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, [want], "{flags}");
        }
    }
}

#[test]
fn unused_bits() {
    // A 4-bit field, then an 8-bit one 4 bits later.
    let doc = container(
        &(u(4) + &u(8)),
        r#"<Parameter name="A" parameterTypeRef="U4"/><Parameter name="B"
            parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/><ParameterRefEntry
            parameterRef="B"><LocationInContainerInBits
            referenceLocation="previousEntry"><FixedValue>4</FixedValue>
            </LocationInContainerInBits></ParameterRefEntry>"#,
        "",
    );
    let script = r#"print(vals(sat.P.decode(bytes.fromhex("a055"))))
print(attempt(lambda: vals(sat.P.decode(bytes.fromhex("a555")))))
"#;
    for (flags, set) in [
        ("", "[10, 85]"),
        ("unused-bits:must-be-zero", "error Unused"),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["[10, 85]", set], "{flags}");
        }
        let m = runtime(&doc, flags);
        let none: [String; 0] = [];
        unpacked(&m, "/Sat/P", &[0xa0, 0x55], &none, debug).unwrap();
        let got = unpacked(&m, "/Sat/P", &[0xa5, 0x55], &none, debug);
        if flags.is_empty() {
            got.unwrap();
        } else {
            let e = got.unwrap_err();
            assert!(e.contains("aren't zero"), "{e}");
        }
    }
}

/// A container P of a 4-bit field A, then an 8-bit field B 4 bits later,
/// with an idlePattern.
///
/// # Arguments
///
/// * `pattern` - The idlePattern's text.
///
/// # Returns
///
/// The document.
fn idle_gap(pattern: &str) -> String {
    container(
        &(u(4) + &u(8)),
        r#"<Parameter name="A" parameterTypeRef="U4"/><Parameter name="B"
            parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/><ParameterRefEntry
            parameterRef="B"><LocationInContainerInBits
            referenceLocation="previousEntry"><FixedValue>4</FixedValue>
            </LocationInContainerInBits></ParameterRefEntry>"#,
        "",
    )
    .replace(
        r#"<SequenceContainer name="P">"#,
        &format!(r#"<SequenceContainer name="P" idlePattern="{pattern}">"#),
    )
}

#[test]
fn idle_pattern() {
    // Contradictory 21: the schema puts an idlePattern in a container's
    // unallocated bits, the Element Description makes it a whole idle
    // container's. A non-zero one where the container has a gap is
    // refused by default.
    let doc = idle_gap("0xAA");
    let why = refused(&doc, "idle-pattern:reject");
    assert!(why.contains("(contradictory 21)"), "{why}");
    assert!(why.contains("container /Sat/P has an idlePattern"), "{why}");
    assert!(why.contains("a gap a location may leave"), "{why}");
    assert_default_rejects(&doc, "idle-pattern");
    // Under whole-container, tcs-xtce 0's reading, the pattern is
    // ignored: the gap is written as zeros, and isn't checked.
    let flags = "idle-pattern:whole-container";
    let script = r#"print(sat.P(a=10, b=0x55).to_bytes().hex())
print(vals(sat.P.decode(bytes.fromhex("a555"))))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["a055", "[10, 85]"]);
    }
    let m = runtime(&doc, flags);
    let none: [String; 0] = [];
    unpacked(&m, "/Sat/P", &[0xa5, 0x55], &none, debug).unwrap();
    let g = generated(&doc, flags);
    rust::emit(&g, "test.xtce", true);
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // A zero pattern, in any form, fills a gap as both readings do.
    for zero in ["0", "0x00", "0b0", "0o0", "-0", " 0 "] {
        generated(&idle_gap(zero), "idle-pattern:reject");
    }
    // Without a gap, the pattern has nowhere to go but a whole container.
    let whole = container(
        &u(8),
        r#"<Parameter name="B" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        "",
    )
    .replace(
        r#"<SequenceContainer name="P">"#,
        r#"<SequenceContainer name="P" idlePattern="0xAA">"#,
    );
    generated(&whole, "idle-pattern:reject");
}

#[test]
fn idle_pattern_of_a_base_container() {
    // Q, derived from abstract P, adds a gap: P's pattern may fill it,
    // and Q is refused.
    let doc = mission(
        &format!(
            "<ParameterTypeSet>{}</ParameterTypeSet><ParameterSet>\
             <Parameter name=\"A\" parameterTypeRef=\"U4\"/>\
             <Parameter name=\"B\" parameterTypeRef=\"U8\"/></ParameterSet>\
             <ContainerSet><SequenceContainer name=\"P\" \
             abstract=\"true\" idlePattern=\"0xAA\"><EntryList>\
             <ParameterRefEntry parameterRef=\"A\"/></EntryList>\
             </SequenceContainer>\
             <SequenceContainer name=\"Q\"><EntryList><ParameterRefEntry \
             parameterRef=\"B\"><LocationInContainerInBits \
             referenceLocation=\"previousEntry\"><FixedValue>4</FixedValue>\
             </LocationInContainerInBits></ParameterRefEntry></EntryList>\
             <BaseContainer containerRef=\"P\"/></SequenceContainer>\
             </ContainerSet>",
            u(4) + &u(8)
        ),
        "",
    );
    let why = refused(&doc, "idle-pattern:reject");
    assert!(why.contains("container /Sat/P has an idlePattern"), "{why}");
    assert!(why.contains("/Sat/Q"), "{why}");
    generated(&doc, "idle-pattern:whole-container");
}

#[test]
fn idle_pattern_must_be_an_integer() {
    for bad in ["0xZZ", "0x", "AA", "1 2", "0b2", "12O"] {
        let why = invalid_under(&idle_gap(bad), "idle-pattern:whole-container");
        // The check against the schema refuses it, first.
        assert!(
            why.contains(&format!(
                "attribute idlePattern of <SequenceContainer> is \"{bad}\", \
                 which isn't a whole number"
            )),
            "{why}"
        );
    }
}

#[test]
fn binary_span() {
    // Incomplete 6 in generated code: X, binary data of 12 bits ABC, then
    // Y, 5D, at once under exact-bits, and after the rest of X's last byte
    // under whole-bytes.
    let doc = container(
        &(r#"<BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>
            <FixedValue>12</FixedValue></SizeInBits></BinaryDataEncoding>
            </BinaryParameterType>"#
            .to_string()
            + &u(8)),
        r#"<Parameter name="X" parameterTypeRef="B"/><Parameter name="Y"
            parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/><ParameterRefEntry
            parameterRef="Y"/>"#,
        "",
    );
    for (flags, sent, x, y) in [
        ("binary-span:exact-bits", "abc5d0", "0abc", "5d"),
        ("binary-span:whole-bytes", "abc05d", "0abc", "5d"),
    ] {
        let script = format!(
            r#"p = sat.P.decode(bytes.fromhex("{sent}"))
print(p.x.hex(), f"{{p.y:x}}")
print(sat.P(x=bytes.fromhex("{x}"), y=0x{y}).to_bytes().hex())
"#
        );
        if let Some(got) = in_python(&doc, flags, &script) {
            assert_eq!(got, [format!("{x} {y}"), sent.to_string()], "{flags}");
        }
        let m = runtime(&doc, flags);
        let got = unpacked(
            &m,
            "/Sat/P",
            &unhex(sent),
            &["/Sat/Y".to_string()],
            debug,
        );
        assert_eq!(got, Ok(vec![format!("Int({})", 0x5d)]), "{flags}");
        let m = generated(&doc, flags);
        let code = c::emit(&m, "test.xtce", None).unwrap();
        let pads = code.contains("xtce_pk_read_pad(r, 4,")
            && code.contains("xtce_pk_write_zeros(w, 4)");
        assert_eq!(pads, flags.ends_with("whole-bytes"), "{flags}: C");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
        let code = rust::emit(&m, "test.xtce", true);
        let pads = code.contains("r.pad(4,") && code.contains("w.zeros(4)?");
        assert_eq!(pads, flags.ends_with("whole-bytes"), "{flags}: Rust");
    }
    let got = refused(&doc, "binary-span:reject");
    assert!(got.contains("(incomplete 6)"), "{got}");
    assert_default_rejects(&doc, "binary-span");
    // Where SizeInBits is whole bytes the readings agree, and reject
    // takes it as they read and write it: X ABCD, then Y 5D.
    let whole = doc
        .replace("<FixedValue>12</FixedValue>", "<FixedValue>16</FixedValue>");
    let flags = "binary-span:reject";
    let script = r#"p = sat.P.decode(bytes.fromhex("abcd5d"))
print(p.x.hex(), f"{p.y:x}")
print(sat.P(x=bytes.fromhex("abcd"), y=0x5d).to_bytes().hex())
"#;
    if let Some(got) = in_python(&whole, flags, script) {
        assert_eq!(got, ["abcd 5d", "abcd5d"]);
    }
    let m = runtime(&whole, flags);
    let names = ["/Sat/X".to_string(), "/Sat/Y".to_string()];
    let got = unpacked(&m, "/Sat/P", &unhex("abcd5d"), &names, debug);
    let x = format!("{:?}", Datum::Binary(&[0xab, 0xcd]));
    assert_eq!(got, Ok(vec![x, "Int(93)".into()]));
}

/// A command C: an 8-bit argument N, then an 8-bit FixedValueEntry A5
/// repeated N times, 4 bits apart.
///
/// # Returns
///
/// The document.
fn repeated_fixed() -> String {
    mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="C">
            <ArgumentList><Argument name="N" argumentTypeRef="U8"/>
            </ArgumentList><CommandContainer name="CC"><EntryList>
            <ArgumentRefEntry argumentRef="N"/><FixedValueEntry
            binaryValue="A5" sizeInBits="8"><RepeatEntry><Count><DynamicValue>
            <ArgumentInstanceRef argumentRef="N"/></DynamicValue></Count>
            <Offset><FixedValue>4</FixedValue></Offset></RepeatEntry>
            </FixedValueEntry></EntryList></CommandContainer></MetaCommand>
            </MetaCommandSet>"#,
    )
}

/// Decodes a packet of command C with the run-time codec.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
///
/// # Returns
///
/// Nothing.
///
/// # Errors
///
/// What decoding says, as text.
fn unpacked_c(m: &dynxtce::Mission, data: &[u8]) -> Result<(), String> {
    let c = m.meta_command(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    m.unpack(c, data, &mut scratch)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[test]
fn unused_bits_leaves_a_repeated_fixed_value_alone() {
    // Twice A5, 4 zero bits apart: the A5s are the entry's bits, which
    // unused-bits:must-be-zero doesn't check, while the gap's are checked.
    let doc = repeated_fixed();
    let script = r#"print(sat.C.decode(bytes.fromhex("02a50a50")).n)
print(attempt(lambda: sat.C.decode(bytes.fromhex("02a51a50")).n))
"#;
    if let Some(got) = in_python(&doc, "unused-bits:must-be-zero", script) {
        assert_eq!(got, ["2", "error Unused"]);
    }
    let m = runtime(&doc, "unused-bits:must-be-zero");
    unpacked_c(&m, &[0x02, 0xa5, 0x0a, 0x50]).unwrap();
    let e = unpacked_c(&m, &[0x02, 0xa5, 0x1a, 0x50]).unwrap_err();
    assert!(e.contains("aren't zero"), "{e}");
    let m = generated(&doc, "unused-bits:must-be-zero");
    let code = c::emit(&m, "test.xtce", None).unwrap();
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn fixed_value_check() {
    // Undefined 10: whether decoding checks a FixedValueEntry's bits. C
    // holds A, then A5; repeated_fixed's C, A5s N times.
    let once = command_doc(
        r#"<FixedValueEntry binaryValue="A5" sizeInBits="8"/>"#,
        "",
    );
    let twice = repeated_fixed();
    let cases = [
        (
            &once,
            "print(sat.C.decode(bytes.fromhex(\"07a5\")).a)",
            "07a4",
        ),
        (
            &twice,
            "print(sat.C.decode(bytes.fromhex(\"02a50a50\")).n)",
            "02a50a40",
        ),
    ];
    for (doc, good, bad) in cases {
        let script = format!(
            "{good}\ngot = attempt(lambda: sat.C.decode(bytes.fromhex(\
             \"{bad}\")))\nprint(got if isinstance(got, str) else \
             \"decoded\")\n"
        );
        for (flags, set) in [
            ("fixed-value-check:ignore", "decoded"),
            ("fixed-value-check:check", "error InvalidValue"),
        ] {
            if let Some(got) = in_python(doc, flags, &script) {
                assert_eq!(got[1], set, "{flags}: {got:?}");
            }
            let m = runtime(doc, flags);
            let got = unpacked_c(&m, &unhex(bad));
            if flags.ends_with("ignore") {
                got.unwrap();
            } else {
                let e = got.unwrap_err();
                assert!(e.contains("not a value of its encoding"), "{e}");
            }
        }
        let m = generated(doc, "fixed-value-check:check");
        let code = c::emit(&m, "test.xtce", None).unwrap();
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
        let code = rust::emit(&m, "test.xtce", true);
        assert!(code.contains("PacketError::InvalidValue"), "{code}");
        let got = refused(doc, "fixed-value-check:reject");
        assert!(got.contains("(undefined 10)"), "{got}");
        assert_default_rejects(doc, "fixed-value-check");
    }
}

/// A command C of one argument A, of type AT: a number held as an 8-bit
/// unsigned integer, ten times its raw value, valid from 1 to 5.
///
/// # Arguments
///
/// * `kind` - AT's kind, `Float` or `Integer`.
///
/// # Returns
///
/// The document.
fn ranged_command(kind: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><{kind}ArgumentType name="AT">
                <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
                <PolynomialCalibrator><Term coefficient="10" exponent="1"/>
                </PolynomialCalibrator></DefaultCalibrator>
                </IntegerDataEncoding><ValidRangeSet><ValidRange
                minInclusive="1" maxInclusive="5"/></ValidRangeSet>
                </{kind}ArgumentType></ArgumentTypeSet><MetaCommandSet>
                <MetaCommand name="C"><ArgumentList><Argument name="A"
                argumentTypeRef="AT"/></ArgumentList><CommandContainer
                name="CC"><EntryList><ArgumentRefEntry argumentRef="A"/>
                </EntryList></CommandContainer></MetaCommand>
                </MetaCommandSet>"#
        ),
    )
}

#[test]
fn valid_range_domain() {
    // Contradictory 35, in generated code: under raw, A's range applies
    // to its raw value, which encoding rounds (54 is raw 5.4, written 5).
    for (kind, a) in [("Float", "30.0"), ("Integer", "30")] {
        let doc = ranged_command(kind);
        let script = format!(
            "print(sat.C(a={a}).to_bytes().hex())
print(sat.C(a=54).to_bytes().hex())
print(attempt(lambda: sat.C(a=70).to_bytes()))
print(sat.C.decode(bytes.fromhex(\"03\")).a)
print(attempt(lambda: sat.C.decode(bytes.fromhex(\"07\"))))
"
        );
        if let Some(got) = in_python(&doc, "valid-range-domain:raw", &script) {
            assert_eq!(
                got,
                ["03", "05", "error OutOfRange", a, "error OutOfRange"],
                "{kind}"
            );
        }
        let m = generated(&doc, "valid-range-domain:raw");
        let code = c::emit(&m, "test.xtce", None).unwrap();
        assert!(code.contains("double raw"), "{kind}");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
        let code = rust::emit(&m, "test.xtce", true);
        assert!(code.contains("let x = "), "{kind}");
    }
}

#[test]
fn array_order() {
    // Contradictory 50 in generated code: X is 2 by 3, its elements
    // alarmed above 2; the 9 is the packet's 3rd element, [0][2] in row
    // order and [0][1] in column order.
    let two = format!(
        "{}{}",
        xtce::dim(&xtce::fixed(0), &xtce::fixed(1)),
        xtce::dim(&xtce::fixed(0), &xtce::fixed(2))
    );
    let doc = container(
        &format!(
            r#"<IntegerParameterType name="E" signed="false">
                <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
                <StaticAlarmRanges><WarningRange minInclusive="0"
                maxInclusive="2"/></StaticAlarmRanges></DefaultAlarm>
                </IntegerParameterType><ArrayParameterType name="A"
                arrayTypeRef="E"><DimensionList>{two}</DimensionList>
                </ArrayParameterType>"#
        ),
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let script = r#"p = sat.P.decode(bytes([1, 1, 9, 1, 1, 1]))
print(list(p.x))
for (where, level) in p.alarms():
    print(where, level.name)
"#;
    for (flags, at) in [
        ("array-order:row-major", "x[0][2] WARNING"),
        ("array-order:column-major", "x[0][1] WARNING"),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got[0], "[1, 1, 9, 1, 1, 1]", "{flags}");
            let warned: Vec<_> =
                got.iter().filter(|l| l.ends_with("WARNING")).collect();
            assert_eq!(warned, [at], "{flags}");
        }
        let m = generated(&doc, flags);
        let code = c::emit(&m, "test.xtce", None).unwrap();
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
    }
    let got = refused(&doc, "array-order:reject");
    assert!(got.contains("(contradictory 50)"), "{got}");
    assert_default_rejects(&doc, "array-order");
}

#[test]
fn unused_bits_at_the_end() {
    let doc = container(
        &u(4),
        r#"<Parameter name="A" parameterTypeRef="U4"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>"#,
        "",
    );
    let script = r#"print(vals(sat.P.decode(bytes.fromhex("a0"))))
print(attempt(lambda: sat.P.decode(bytes.fromhex("a1"))))
"#;
    if let Some(got) = in_python(&doc, "unused-bits:must-be-zero", script) {
        assert_eq!(got, ["[10]", "error Unused"]);
    }
}

#[test]
fn overlap() {
    // B starts 4 bits before A ends.
    let doc = container(
        &u(8),
        r#"<Parameter name="A" parameterTypeRef="U8"/><Parameter name="B"
            parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/><ParameterRefEntry
            parameterRef="B"><LocationInContainerInBits
            referenceLocation="previousEntry"><FixedValue>-4</FixedValue>
            </LocationInContainerInBits></ParameterRefEntry>"#,
        "",
    );
    let script =
        "print(attempt(lambda: vals(sat.P.decode(bytes.fromhex(\"1234\")))))\n";
    // B is the last 4 bits of A and 4 more.
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["[18, 35]"]);
    }
    if let Some(got) = in_python(&doc, "overlap:runtime-error", script) {
        assert_eq!(got, ["error BadPosition"]);
    }
    let m = runtime(&doc, "overlap:runtime-error");
    let e = unpacked(&m, "/Sat/P", &[0x12, 0x34], &[], debug).unwrap_err();
    // B is placed before A's end, not before the packet's start, which
    // was all the message said.
    assert!(e.contains("before the end of the entries before it"), "{e}");
}

/// A container P of X, of C, an 8-bit signed type based on I, a 16-bit
/// unsigned one, and Y, of F, an enumeration based on E, each with a
/// label of its own.
///
/// # Returns
///
/// The document.
fn base_type_doc() -> String {
    container(
        r#"<IntegerParameterType name="I" signed="false"><IntegerDataEncoding
            sizeInBits="16"/></IntegerParameterType><IntegerParameterType
            name="C" baseType="I" signed="true"><IntegerDataEncoding
            sizeInBits="8"/></IntegerParameterType><EnumeratedParameterType
            name="E"><IntegerDataEncoding sizeInBits="8"/><EnumerationList>
            <Enumeration value="1" label="A"/></EnumerationList>
            </EnumeratedParameterType><EnumeratedParameterType name="F"
            baseType="E"><EnumerationList><Enumeration value="2" label="B"/>
            </EnumerationList></EnumeratedParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/><Parameter name="Y"
            parameterTypeRef="F"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/><ParameterRefEntry
            parameterRef="Y"/>"#,
        "",
    )
}

#[test]
fn base_type() {
    let doc = base_type_doc();
    // The Element Description's Tables 4-1 and 4-2: C's encoding and
    // signed="true" don't change I's, and F has both labels.
    let script = r#"p = sat.P.decode(bytes.fromhex("ffff01"))
print(p.x, p.y.name)
print(sat.P(x=1, y=sat.F.B).to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["65535 A", "000102"]);
    }
    let m = generated(&doc, "");
    assert!(
        m.warnings
            .iter()
            .any(|w| w.contains("signed isn't its base type's")),
        "{:?}",
        m.warnings
    );
    // As Yamcs reads it: C's encoding is 8 bits, and F has only its own
    // label.
    let script = r#"p = sat.P.decode(bytes.fromhex("ff02"))
print(p.x, p.y.name)
print(hasattr(sat.F, "A"))
"#;
    if let Some(got) =
        in_python(&doc, "base-type-merge:replace-or-merge", script)
    {
        assert_eq!(got, ["255 B", "False"]);
    }
}

#[test]
fn base_type_calibrators() {
    let doc = container(
        r#"<IntegerParameterType name="I" signed="false"><IntegerDataEncoding
            sizeInBits="8"/></IntegerParameterType><IntegerParameterType
            name="C" baseType="I"><IntegerDataEncoding sizeInBits="16">
            <DefaultCalibrator><PolynomialCalibrator><Term coefficient="2"
            exponent="1"/></PolynomialCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    // The calibrator is C's, the 8 bits I's, with a warning.
    let script = "print(sat.P.decode(bytes.fromhex(\"03\")).x)\n";
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["6"]);
    }
    let m = generated(&doc, "");
    assert!(
        m.warnings
            .iter()
            .any(|w| w.contains("data encoding it gives isn't")),
        "{:?}",
        m.warnings
    );
    let script = "print(sat.P.decode(bytes.fromhex(\"0003\")).x)\n";
    if let Some(got) =
        in_python(&doc, "base-type-merge:replace-or-merge", script)
    {
        assert_eq!(got, ["6"]);
    }
    // A type may not give an encoding its base type hasn't got.
    let bare = container(
        r#"<IntegerParameterType name="I"/><IntegerParameterType name="C"
            baseType="I"><IntegerDataEncoding/></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="C"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let got = refused(&bare, "");
    assert!(got.contains("its base type has none"), "{got}");
    generated(&bare, "base-type-merge:replace-or-merge");
}

#[test]
fn alarm_bounds() {
    // The Element Description's example (4.3.2.3.7.2.1): "the normal
    // range is -5 < x < 5; the warning range is -20 < x <= -5 and
    // 5 <= x < 20; the critical range is x <= -20 and x >= 20".
    let doc = container(
        r#"<FloatParameterType name="F"><FloatDataEncoding sizeInBits="32"/>
            <DefaultAlarm><StaticAlarmRanges><WarningRange minInclusive="-5"
            maxInclusive="5"/><CriticalRange minInclusive="-20"
            maxInclusive="20"/></StaticAlarmRanges></DefaultAlarm>
            </FloatParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="F"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let script = r#"for x in (4.5, 5.0, -5.0, 19.5, 20.0, -20.0):
    ((_, level),) = sat.P.decode(sat.P(x=x).to_bytes()).alarms()
    print(level.name)
"#;
    for (flags, want) in [
        (
            "",
            [
                "NORMAL", "WARNING", "WARNING", "WARNING", "CRITICAL",
                "CRITICAL",
            ],
        ),
        (
            "alarm-bounds:yamcs",
            [
                "NORMAL", "NORMAL", "NORMAL", "WARNING", "WARNING", "WARNING",
            ],
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
    }
}

#[test]
fn alarm_match() {
    // Undefined 40: a matchPattern matches the whole string, or a part
    // of it, as the Element Description's example (4.3.2.4.2.9.4, p.
    // 4-74) needs for "SHIELDS DOWN TO" in a string starting "REDALERT".
    let doc = container(
        r#"<StringParameterType name="ST"><StringDataEncoding><SizeInBits>
            <Fixed><FixedValue>32</FixedValue></Fixed></SizeInBits>
            </StringDataEncoding><DefaultAlarm><StringAlarmList>
            <StringAlarm alarmLevel="critical" matchPattern="ERR"/>
            </StringAlarmList></DefaultAlarm></StringParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="ST"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    );
    let why = refused(&doc, "alarm-match:reject");
    assert!(why.contains("(undefined 40)"), "{why}");
    assert_default_rejects(&doc, "alarm-match");
    let script = r#"for s in (b"ERR ", b" ERR"):
    ((_, level),) = sat.P.decode(s).alarms()
    print(level.name)
"#;
    for (flags, want) in [
        ("alarm-match:whole", ["NORMAL", "NORMAL"]),
        ("alarm-match:search", ["CRITICAL", "CRITICAL"]),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        if have_cc() {
            let g = generated(&doc, flags);
            assert_compiles(&c::emit(&g, "test.xtce", None).unwrap(), &["c"]);
        }
    }
}

#[test]
fn change_sign() {
    // Contradictory 27: a change alarm's range of 5 and up, inside, holds
    // a fall of 7 only as an absolute value.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <ChangeAlarmRanges changeType="changePerSample" rangeForm="inside">
            <WarningRange minInclusive="5"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let script = r#"m = sat.AlarmMonitor()
for t, x in enumerate((10, 3, 20)):
    ((_, level),) = sat.P.decode(bytes([x])).monitor(m, float(t))
    print(level.name)
"#;
    for (flags, want, abs) in [
        ("change-sign:signed", ["NORMAL", "NORMAL", "WARNING"], false),
        (
            "change-sign:absolute",
            ["NORMAL", "WARNING", "WARNING"],
            true,
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let m = generated(&doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        assert_eq!(rs.contains("let d = d.abs();"), abs, "{flags}");
        assert_eq!(cs.contains("if (d < 0) d = -d;"), abs, "{flags}");
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

#[test]
fn a_percentage_change_is_of_the_earlier_sample() {
    // A rise from 10 to 14 is 40% of the earlier sample, in the warning
    // range; a change from 0 can't be judged.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <ChangeAlarmRanges changeType="changePerSample"
            changeBasis="percentageChange" rangeForm="inside">
            <WarningRange minInclusive="40"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let script = r#"m = sat.AlarmMonitor()
for t, x in enumerate((10, 14)):
    ((_, level),) = sat.P.decode(bytes([x])).monitor(m, float(t))
    print(level.name)
m = sat.AlarmMonitor()
sat.P.decode(bytes([0])).monitor(m, 0.0)
print(attempt(lambda: sat.P.decode(bytes([5])).monitor(m, 1.0)))
"#;
    let flags = "change-too-few:normal";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["NORMAL", "WARNING", "error PercentOfZero"]);
    }
    let m = generated(&doc, flags);
    let rs = rust::emit(&m, "test.xtce", true);
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    assert!(rs.contains("percent: true"), "{rs}");
    assert!(rs.contains("pk::PacketError::PercentOfZero"));
    assert!(cs.contains("XTCE_PK_CHANGE_PERCENT"));
    assert!(cs.contains("XTCE_PK_PERCENT_OF_ZERO"));
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
}

#[test]
fn a_value_that_cant_be_judged_leaves_the_others_judged() {
    // Q394: X's rise from 0 can't be judged; the generated Python's
    // monitor raises PercentOfZero naming X once Y after it is judged,
    // and the exception carries every level: X none, Y a warning.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <ChangeAlarmRanges changeType="changePerSample"
            changeBasis="percentageChange" rangeForm="inside">
            <WarningRange minInclusive="40"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>
            <IntegerParameterType name="B" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <StaticAlarmRanges rangeForm="inside">
            <WarningRange minInclusive="10" maxInclusive="20"/>
            </StaticAlarmRanges></DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>
            <Parameter name="Y" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>
            <ParameterRefEntry parameterRef="Y"/>"#,
        "",
    );
    let script = r#"m = sat.AlarmMonitor()
sat.P.decode(bytes([0, 15])).monitor(m, 0.0)
try:
    sat.P.decode(bytes([5, 15])).monitor(m, 1.0)
    print("no error")
except pk.PacketError as e:
    print(e.kind, e.what[0])
    for name, level in e.levels:
        print(name, level.name if level is not None else None)
"#;
    let flags = "change-too-few:normal,percent-change-baseline-zero:error";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["PercentOfZero x", "x None", "y WARNING"]);
    }
}

#[test]
fn percent_change_baseline() {
    // Incomplete 22: a change from 0, and a rise from -10 to -5, under
    // each reading, in the generated Python, Rust and C. A rise of 40% or
    // more is a warning.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="true">
            <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
            <DefaultAlarm><ChangeAlarmRanges changeType="changePerSample"
            changeBasis="percentageChange" rangeForm="inside">
            <WarningRange minInclusive="40"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    for tag in [
        "percent-change-baseline-zero",
        "percent-change-baseline-negative",
    ] {
        assert_default_rejects(&doc, tag);
    }
    let why = refused(&doc, "percent-change-baseline-zero:reject");
    assert!(why.contains("(incomplete 22)"), "{why}");
    let why = refused(&doc, "percent-change-baseline-negative:reject");
    assert!(why.contains("(incomplete 22)"), "{why}");
    let script = r#"m = sat.AlarmMonitor()
for t, x in enumerate((0, 5, 0, 0, -10, -5)):
    print(attempt(lambda: sat.P.decode(bytes([x & 0xff])).monitor(
        m, float(t))[0][1].name))
"#;
    // Under error, a change from 0 fails, but its sample is recorded
    // (Q404): 0 after 5 is a fall of 100%, and -5 after -10 a rise of
    // 50%.
    let (n, w, e) = ("NORMAL", "WARNING", "error PercentOfZero");
    for (flags, want, rs, c_flags) in [
        (
            "change-too-few:normal,change-sign:signed,\
             percent-change-baseline-zero:tcsxtce-0,\
             percent-change-baseline-negative:tcsxtce-0",
            [n, e, n, e, e, w],
            "percent_zero: pk::PercentZero::Error, percent_signed: false",
            "",
        ),
        (
            "change-too-few:normal,change-sign:signed,\
             percent-change-baseline-zero:no-alarm,\
             percent-change-baseline-negative:signed",
            [n, n, n, n, n, n],
            "percent_zero: pk::PercentZero::NoAlarm, percent_signed: true",
            "XTCE_PK_CHANGE_ZERO_NO_ALARM | XTCE_PK_CHANGE_NEGATIVE_SIGNED",
        ),
        (
            "change-too-few:normal,change-sign:signed,\
             percent-change-baseline-zero:infinite,\
             percent-change-baseline-negative:absolute",
            [n, w, n, n, n, w],
            "percent_zero: pk::PercentZero::Infinite, percent_signed: false",
            "XTCE_PK_CHANGE_ZERO_INFINITE",
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let m = generated(&doc, flags);
        let r = rust::emit(&m, "test.xtce", true);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        let flat = r.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(flat.contains(rs), "{flags}: {r}");
        let flat_c = cs.split_whitespace().collect::<Vec<_>>().join(" ");
        for f in [
            "XTCE_PK_CHANGE_ZERO_NO_ALARM",
            "XTCE_PK_CHANGE_ZERO_INFINITE",
            "XTCE_PK_CHANGE_NEGATIVE_SIGNED",
        ] {
            assert_eq!(flat_c.contains(f), c_flags.contains(f), "{flags}: {f}");
        }
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

#[test]
fn change_sample_span() {
    // Contradictory 88: a span of 2 takes each sample's change over 2
    // samples under the schema, and judges only one sample in every 2
    // under the Element Description. A change of 1 or less either way is a
    // warning.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <ChangeAlarmRanges changeType="changePerSample"
            spanOfInterestInSamples="2" rangeForm="inside"><WarningRange
            minInclusive="-1" maxInclusive="1"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let why = refused(&doc, "change-sample-span:reject");
    assert!(why.contains("(contradictory 88)"), "{why}");
    assert_default_rejects(&doc, "change-sample-span");
    let script = r#"m = sat.AlarmMonitor()
for t, x in enumerate((10, 20, 10, 21, 12)):
    ((_, level),) = sat.P.decode(bytes([x])).monitor(m, float(t))
    print(level.name)
"#;
    let (n, w) = ("NORMAL", "WARNING");
    for (flags, want, rs_use, c_flag) in [
        ("change-sample-span:total", [n, n, w, w, n], "Total", ""),
        (
            "change-sample-span:per-sample",
            [n, n, w, w, w],
            "PerSample",
            "XTCE_PK_CHANGE_PER_SAMPLE",
        ),
        (
            "change-sample-span:decimate,change-unjudged:normal",
            [n, n, w, n, n],
            "Decimate",
            "XTCE_PK_CHANGE_DECIMATE",
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let m = generated(&doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        let used = format!("span_use: pk::SpanUse::{rs_use}");
        assert!(rs.contains(&used), "{flags}");
        for f in ["XTCE_PK_CHANGE_PER_SAMPLE", "XTCE_PK_CHANGE_DECIMATE"] {
            assert_eq!(cs.contains(f), f == c_flag, "{flags}: {f}");
        }
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

#[test]
fn change_unjudged() {
    // Incomplete 19: under change-sample-span:decimate, the fourth
    // sample, 30, falls between those judged, the third and the fifth. A
    // change of 1 or less either way over 2 samples is a warning.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <ChangeAlarmRanges changeType="changePerSample"
            spanOfInterestInSamples="2" rangeForm="inside"><WarningRange
            minInclusive="-1" maxInclusive="1"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let why =
        refused(&doc, "change-sample-span:decimate,change-unjudged:reject");
    assert!(why.contains("(incomplete 19)"), "{why}");
    let script = r#"m = sat.AlarmMonitor()
for t, x in enumerate((10, 20, 10, 30, 40)):
    ((_, level),) = sat.P.decode(bytes([x])).monitor(m, float(t))
    print(level.name if level is not None else None)
"#;
    for (flags, fourth, skip) in [
        (
            "change-sample-span:decimate,change-unjudged:normal",
            "NORMAL",
            "",
        ),
        (
            "change-sample-span:decimate,change-unjudged:no-level",
            "None",
            "wait = true",
        ),
        (
            "change-sample-span:decimate,change-unjudged:carry-previous",
            "WARNING",
            "carry = true",
        ),
    ] {
        let want = ["NORMAL", "NORMAL", "WARNING", fourth, "NORMAL"];
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let m = generated(&doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        let skips = !skip.is_empty();
        let rust_skip = format!("pk::Delta::Skip => {skip},");
        assert_eq!(rs.contains(&rust_skip), skips, "{flags}");
        assert_eq!(cs.contains("if (got == XTCE_PK_DELTA_SKIP)"), skips);
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

#[test]
fn change_too_few() {
    // Incomplete 18: the first sample has no earlier one to take a change
    // from. A change of 5 or less either way is a warning.
    let doc = container(
        r#"<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
            <ChangeAlarmRanges changeType="changePerSample"
            rangeForm="inside"><WarningRange minInclusive="-5"
            maxInclusive="5"/></ChangeAlarmRanges>
            </DefaultAlarm></IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let why = refused(&doc, "change-too-few:reject");
    assert!(why.contains("(incomplete 18)"), "{why}");
    assert_default_rejects(&doc, "change-too-few");
    let script = r#"m = sat.AlarmMonitor()
for t, x in enumerate((10, 12, 30)):
    ((_, level),) = sat.P.decode(bytes([x])).monitor(m, float(t))
    print(level.name if level is not None else None)
"#;
    for (flags, want, waits) in [
        (
            "change-too-few:normal",
            ["NORMAL", "WARNING", "NORMAL"],
            false,
        ),
        (
            "change-too-few:no-level",
            ["None", "WARNING", "NORMAL"],
            true,
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let m = generated(&doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        assert_eq!(rs.contains("pk::Delta::Wait => wait = true,"), waits);
        assert_eq!(cs.contains("if (got == XTCE_PK_DELTA_WAIT)"), waits);
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

#[test]
fn command_base() {
    // Ping derives from Cmd, which places Op, and assigns Op 1, but its
    // CommandContainer has no BaseContainer.
    let doc = mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="Cmd"
            abstract="true"><ArgumentList><Argument name="Op"
            argumentTypeRef="U8"/></ArgumentList><CommandContainer name="CmdC">
            <EntryList><ArgumentRefEntry argumentRef="Op"/></EntryList>
            </CommandContainer></MetaCommand><MetaCommand name="Ping">
            <BaseMetaCommand metaCommandRef="Cmd"><ArgumentAssignmentList>
            <ArgumentAssignment argumentName="Op" argumentValue="1"/>
            </ArgumentAssignmentList></BaseMetaCommand><CommandContainer
            name="PingC"><EntryList><FixedValueEntry binaryValue="AA"
            sizeInBits="8"/></EntryList></CommandContainer></MetaCommand>
            </MetaCommandSet>"#,
    );
    // Its container is "only inherited if the BaseContainer is explicitly
    // set" (Element Description, 4.4.5.2.3.4); as Yamcs reads it, it is
    // inherited anyway.
    let script = "print(sat.Ping().to_bytes().hex())\n";
    for (flags, wire) in [("", "aa"), ("command-container-base:extend", "01aa")]
    {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, [wire], "{flags}");
        }
    }
}

#[test]
fn command_calibrator() {
    // Contradictory 57: y = 1 + 2x maps the raw value to the engineering
    // value as the schema reads it, and the engineering value to the raw
    // value as the Element Description does.
    let doc = mission(
        "",
        r#"<ArgumentTypeSet><FloatArgumentType name="F">
            <IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
            <PolynomialCalibrator><Term coefficient="1" exponent="0"/>
            <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
            </DefaultCalibrator></IntegerDataEncoding></FloatArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="C">
            <ArgumentList><Argument name="A" argumentTypeRef="F"/>
            </ArgumentList><CommandContainer name="CC"><EntryList>
            <ArgumentRefEntry argumentRef="A"/></EntryList>
            </CommandContainer></MetaCommand></MetaCommandSet>"#,
    );
    let script = "b = sat.C(a=7.0).to_bytes()\nprint(b.hex())\n\
                  print(sat.C.decode(b).a)\n";
    for (flags, want) in [
        ("command-calibrator:invert", "03"),
        ("command-calibrator:direct", "0f"),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, [want, "7.0"], "{flags}");
        }
        let m = generated(&doc, flags);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
    let got = refused(&doc, "command-calibrator:reject");
    assert!(got.contains("(contradictory 57)"), "{got}");
    assert_default_rejects(&doc, "command-calibrator");
}

#[test]
fn command_container_extend() {
    // Contradictory 23: Shared, of the CommandContainerSet, extends
    // Hdr's own CommandContainer; Ping extends Shared.
    let doc = mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="U8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="Hdr"
            abstract="true"><ArgumentList><Argument name="Op"
            argumentTypeRef="U8"/></ArgumentList><CommandContainer name="HdrC">
            <EntryList><ArgumentRefEntry argumentRef="Op"/></EntryList>
            </CommandContainer></MetaCommand><MetaCommand name="Ping">
            <ArgumentList><Argument name="Op" argumentTypeRef="U8"/>
            <Argument name="N" argumentTypeRef="U8"/></ArgumentList>
            <CommandContainer name="PingC"><EntryList><ArgumentRefEntry
            argumentRef="N"/></EntryList><BaseContainer containerRef="Shared"/>
            </CommandContainer></MetaCommand></MetaCommandSet>
            <CommandContainerSet><CommandContainer name="Shared"><EntryList/>
            <BaseContainer containerRef="HdrC"/></CommandContainer>
            </CommandContainerSet>"#,
    );
    let flags = "command-container-extend:own-arguments";
    let script = "b = sat.Ping(op=5, n=9).to_bytes()\nprint(b.hex())\n\
                  print(sat.Ping.decode(b).op)\n";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["0509", "5"]);
    }
    let m = generated(&doc, flags);
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
    let got = refused(&doc, "command-container-extend:reject");
    assert!(got.contains("(contradictory 23)"), "{got}");
}

#[test]
fn container_size_is_inherited() {
    // The Element Description's Table 4-19: Kid, without a
    // BinaryEncoding, gets Hdr's 32 bits, which size the whole packet.
    let doc = |abstract_: &str| {
        mission(
            &format!(
                r#"<ParameterTypeSet>{}</ParameterTypeSet><ParameterSet>
                    <Parameter name="I" parameterTypeRef="U8"/><Parameter
                    name="X" parameterTypeRef="U8"/></ParameterSet>
                    <ContainerSet><SequenceContainer name="Hdr"
                    abstract="{abstract_}"><BinaryEncoding><SizeInBits>
                    <FixedValue>32</FixedValue></SizeInBits></BinaryEncoding>
                    <EntryList><ParameterRefEntry parameterRef="I"/></EntryList>
                    </SequenceContainer><SequenceContainer name="Kid">
                    <EntryList><ParameterRefEntry parameterRef="X"/></EntryList>
                    <BaseContainer containerRef="Hdr"><RestrictionCriteria>
                    <Comparison parameterRef="I" value="1"/>
                    </RestrictionCriteria></BaseContainer></SequenceContainer>
                    </ContainerSet>"#,
                u(8)
            ),
            "",
        )
    };
    let script = r#"print(sat.Kid(x=0xAA).to_bytes().hex())
print(sat.Kid.decode(bytes.fromhex("01aa0000")).x)
"#;
    if let Some(got) = in_python(&doc("true"), "", script) {
        assert_eq!(got, ["01aa0000", "170"]);
    }
    // A concrete Hdr would be a packet of 32 bits too, as would Kid.
    let got = refused(&doc("false"), "");
    assert!(
        got.contains("a SizeInBits on a concrete container"),
        "{got}"
    );
}

#[test]
fn restriction_criteria_in_commanding_fix_values() {
    // "In CommandMetaData, RestrictionCriteria are assertions" (Element
    // Description, 4.4.5.2.4.8): K == 3 is written.
    let doc = mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet><ParameterSet><Parameter
                name="K" parameterTypeRef="U8"/></ParameterSet><ContainerSet>
                <SequenceContainer name="Head"><EntryList><ParameterRefEntry
                parameterRef="K"/></EntryList></SequenceContainer>
                </ContainerSet>"#,
            u(8)
        ),
        r#"<MetaCommandSet><MetaCommand name="C"><CommandContainer name="CC">
            <EntryList><FixedValueEntry binaryValue="AA" sizeInBits="8"/>
            </EntryList><BaseContainer containerRef="Head"><RestrictionCriteria>
            <Comparison parameterRef="K" value="3"/></RestrictionCriteria>
            </BaseContainer></CommandContainer></MetaCommand>
            </MetaCommandSet>"#,
    );
    let script = r#"print(sat.C().to_bytes().hex())
print(sat.C.decode(bytes.fromhex("03aa")).to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["03aa", "03aa"]);
    }
}

#[test]
fn repeat_count() {
    // XTCE 1.3: "A Count of 1 indicates no repetition"; the Element
    // Description (5.3.3): "the original entry + (the original entry ×
    // repeat count)", and 0 is no RepeatEntry.
    let doc = |count: &str| {
        container(
            &u(8),
            r#"<Parameter name="N" parameterTypeRef="U8"/><Parameter name="X"
                parameterTypeRef="U8"/>"#,
            &format!(
                r#"<ParameterRefEntry parameterRef="N"/><ParameterRefEntry
                    parameterRef="X"><RepeatEntry><Count>{count}</Count>
                    </RepeatEntry></ParameterRefEntry>"#
            ),
            "",
        )
    };
    let fixed = doc("<FixedValue>2</FixedValue>");
    let dynamic =
        doc(r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>
            </DynamicValue>"#);
    for (flags, fixed_x, dynamic_x) in [
        ("", "[2, 3]", "[7, 8]"),
        ("repeat-count:count-extra", "[2, 3, 4]", "[7, 8, 9]"),
    ] {
        let script = "print(sat.P.decode(bytes(range(1, 5))).x)\n";
        if let Some(got) = in_python(&fixed, flags, script) {
            assert_eq!(got, [fixed_x], "{flags}: fixed");
        }
        let script = "print(sat.P.decode(bytes([2, 7, 8, 9])).x)\n";
        if let Some(got) = in_python(&dynamic, flags, script) {
            assert_eq!(got, [dynamic_x], "{flags}: dynamic");
        }
    }
    // A Count of 0: an issue, as XTCE 1.3 says it "must be positive", or
    // a single X.
    let zero = doc("<FixedValue>0</FixedValue>");
    match try_compile_with(&[&zero], &Options::skipping()) {
        Err(Error::Invalid(m)) => {
            assert!(m.contains("is not positive"), "{m}")
        }
        r => panic!("a Count of 0: {r:?}"),
    }
    let script = "print(sat.P.decode(bytes([1, 2])).x)\n";
    if let Some(got) = in_python(&zero, "repeat-count:count-extra", script) {
        assert_eq!(got, ["2"]);
    }
}

#[test]
fn range_form() {
    // The schema's default rangeForm is outside; the Element Description
    // (4.3.2.3.7.6): "Inside, the default".
    let doc = container(
        &u(8).replace(
            "</IntegerParameterType>",
            r#"<DefaultAlarm><StaticAlarmRanges><WarningRange minInclusive="0"
                maxInclusive="10"/></StaticAlarmRanges></DefaultAlarm>
                </IntegerParameterType>"#,
        ),
        r#"<Parameter name="X" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    );
    let script = r#"for x in (5, 20):
    ((_, level),) = sat.P.decode(bytes([x])).alarms()
    print(level.name)
"#;
    for (flags, want) in [
        ("", ["NORMAL", "WARNING"]),
        ("range-form:inside", ["WARNING", "NORMAL"]),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
    }
}

#[test]
fn instance_zero() {
    // The Element Description (3.4.4): "An instance of zero means the last
    // decommutated value"; the schema: "the first value in a container".
    // N is twice, then D, of N bytes.
    let doc = container(
        &(u(8)
            + r#"<BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>
                <DynamicValue><ParameterInstanceRef parameterRef="N"/>
                <LinearAdjustment slope="8"/></DynamicValue></SizeInBits>
                </BinaryDataEncoding></BinaryParameterType>"#),
        r#"<Parameter name="N" parameterTypeRef="U8"/><Parameter name="D"
            parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/><ParameterRefEntry
            parameterRef="N"/><ParameterRefEntry parameterRef="D"/>"#,
        "",
    );
    for (flags, d) in [("", "aabb"), ("instance-zero:first-in-packet", "aa")] {
        let script = format!(
            "print(sat.P.decode(bytes.fromhex(\"0102{d}\")).d.hex())\n"
        );
        if let Some(got) = in_python(&doc, flags, &script) {
            assert_eq!(got, [d], "{flags}");
        }
    }
}

/// A document whose packet P holds 8-bit M three times, then U, a 32-bit
/// float times 10 where instance -1 of M is 2, and times 1 otherwise.
///
/// # Returns
///
/// The document.
fn past_calibrated() -> String {
    container(
        &(u(8)
            + r#"<FloatParameterType name="Scaled" sizeInBits="64">
                <FloatDataEncoding sizeInBits="32"><DefaultCalibrator>
                <PolynomialCalibrator><Term coefficient="1" exponent="1"/>
                </PolynomialCalibrator></DefaultCalibrator>
                <ContextCalibratorList><ContextCalibrator><ContextMatch>
                <Comparison parameterRef="M" instance="-1" value="2"/>
                </ContextMatch><Calibrator><PolynomialCalibrator>
                <Term coefficient="10" exponent="1"/></PolynomialCalibrator>
                </Calibrator></ContextCalibrator></ContextCalibratorList>
                </FloatDataEncoding></FloatParameterType>"#),
        r#"<Parameter name="M" parameterTypeRef="U8"/>
           <Parameter name="U" parameterTypeRef="Scaled"/>"#,
        r#"<ParameterRefEntry parameterRef="M"/>
           <ParameterRefEntry parameterRef="M"/>
           <ParameterRefEntry parameterRef="M"/>
           <ParameterRefEntry parameterRef="U"/>"#,
        "",
    )
}

/// What the Rust emitted for [`past_calibrated`] tests when U is encoded:
/// the second M, instance -1 counted back from the third.
const RUST_M1: &str = "if (self.m2 as i128) == 2 {";

/// What the C emitted for [`past_calibrated`] tests when U is encoded.
const C_M1: &str = "xtce_pk_cmp_u(p->m2, UINT64_C(2))";

/// A C program that decodes [`past_calibrated`]'s two packets with the
/// generated C and prints U of each.
const C_MAIN: &str = r#"int main(void) {
	static const uint8_t a[] = {1, 2, 3, 0x3f, 0xc0, 0, 0};
	static const uint8_t b[] = {2, 1, 3, 0x3f, 0xc0, 0, 0};
	const uint8_t* ps[] = {a, b};
	for (int i = 0; i < 2; ++i) {
		sat_P p;
		if (sat_P_decode(&p, ps[i], sizeof a, NULL) != 0)
			return 1;
		printf("%.1f\n", p.u);
	}
	return 0;
}
"#;

#[test]
fn instance_past() {
    // Undefined 90: M is 1, 2, 3, then U 1.5, so instance -1 of M is 2
    // and U 15.0; with M 2, 1, 3, it is 1 and U 1.5. That is so counting
    // back from the latest M (from-latest), and from instance 0 where
    // instance-zero:last puts it there (from-instance-zero), so reject,
    // which refuses only where the two differ, reads it too; in the
    // run-time codec, the generated Python run, and the Rust and C
    // emitted.
    let doc = past_calibrated();
    let packets = ["0102033fc00000", "0201033fc00000"];
    let script = format!(
        "for h in {packets:?}:\n    print(sat.P.decode(bytes.fromhex(h)).u)\n"
    );
    // U is encoded through its calibrators, which calibrator-inverse:invert
    // inverts (undefined 158), so that the criteria are emitted.
    let agree = [
        "instance-past:from-latest,calibrator-inverse:invert",
        "instance-past:from-latest,instance-zero:first-in-packet,\
         calibrator-inverse:invert",
        "instance-past:from-latest,instance-zero:reject,\
         calibrator-inverse:invert",
        "instance-past:reject,calibrator-inverse:invert",
        "instance-past:from-instance-zero,calibrator-inverse:invert",
    ];
    for flags in agree {
        let m = runtime(&doc, flags);
        let u = ["/Sat/U".to_string()];
        for (h, want) in packets.iter().zip(["Float(15.0)", "Float(1.5)"]) {
            let got = unpacked(&m, "/Sat/P", &unhex(h), &u, debug);
            if flags.contains("instance-zero:reject") {
                // A store refuses to choose among M's three values
                // (contradictory 28; the user, 2026-12-27).
                let e = got.unwrap_err();
                assert!(e.contains("more than one value"), "{flags}: {e}");
            } else {
                assert_eq!(got.unwrap(), [want], "{flags}: {h}");
            }
        }
        if let Some(got) = in_python(&doc, flags, &script) {
            assert_eq!(got, ["15.0", "1.5"], "{flags}");
        }
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains(RUST_M1), "{flags}: {rs}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        assert!(cs.contains(C_M1), "{flags}: {cs}");
        if let Some(got) = run_c(&cs, C_MAIN) {
            assert_eq!(got, "15.0\n1.5\n", "{flags}");
            assert_compiles(&cs, &["c++"]);
        }
    }
    // Where instance-zero puts instance 0 at the first M, or refuses it,
    // the readings differ: reject refuses, and from-instance-zero finds
    // nothing before instance 0.
    for zero in ["first-in-packet", "reject"] {
        let flags: &'static str = Box::leak(
            format!("instance-past:reject,instance-zero:{zero}").into(),
        );
        let got = refused(&doc, flags);
        assert!(got.contains("instance-past:reject rejects it"), "{got}");
    }
    let got = refused(
        &doc,
        "instance-past:from-instance-zero,instance-zero:first-in-packet",
    );
    assert!(got.contains("none comes 1 before it"), "{got}");
    let got = refused(
        &doc,
        "instance-past:from-instance-zero,instance-zero:reject",
    );
    assert!(got.contains("instance-zero:reject rejects it"), "{got}");
    // This version's defaults, instance-zero:reject among them, refuse it.
    match try_compile_with(&[&doc], &Options::current("")) {
        Err(Error::Unsupported(m)) => {
            let m = m.render(Spelling::CommandLine);
            assert!(m.contains("instance-past:reject rejects it"), "{m}")
        }
        other => panic!("by default {:?}", other.err()),
    }
}

#[test]
fn dynamic_container_matching_is_refused() {
    // Main includes abstract Abs, from which CA derives: the Element
    // Description (4.3.4.8.5.2) would include CA if its criteria match,
    // which tcs-xtce doesn't do, so it refuses Main.
    let doc = |abstract_: &str| {
        mission(
            &format!(
                r#"<ParameterTypeSet>{}</ParameterTypeSet><ParameterSet>
                    <Parameter name="X" parameterTypeRef="U8"/><Parameter
                    name="Id" parameterTypeRef="U8"/></ParameterSet>
                    <ContainerSet><SequenceContainer name="Main"><EntryList>
                    <ContainerRefEntry containerRef="Abs"/></EntryList>
                    </SequenceContainer><SequenceContainer name="Abs"
                    abstract="{abstract_}"><EntryList><ParameterRefEntry
                    parameterRef="X"/></EntryList></SequenceContainer>
                    <SequenceContainer name="CA"><EntryList><ParameterRefEntry
                    parameterRef="Id"/></EntryList><BaseContainer
                    containerRef="Abs"><RestrictionCriteria><Comparison
                    parameterRef="X" value="1"/></RestrictionCriteria>
                    </BaseContainer></SequenceContainer></ContainerSet>"#,
                u(8)
            ),
            "",
        )
    };
    let got = refused(&doc("true"), "");
    assert!(
        got.contains("(contradictory 22)")
            && got.contains("--resolve-open dynamic-match:reject"),
        "{got}"
    );
    // A concrete container is included as itself.
    let script = "print(sat.Main.decode(bytes([1])).x)\n";
    if let Some(got) = in_python(&doc("false"), "", script) {
        assert_eq!(got, ["1"]);
    }
}

/// The Green Book's inheritance example (660.1-G-2, 4.3.4.9.5.3): abstract
/// AllMyPackets holds ID and Length, and abstract MyPacket1, derived from
/// it where ID is 10, holds Volt; and abstract meta-command Cmd sends Op
/// (contradictory 61).
///
/// # Returns
///
/// The document.
fn abstract_doc() -> String {
    let params: String = ["ID", "Length", "Volt"]
        .iter()
        .map(|p| format!(r#"<Parameter name="{p}" parameterTypeRef="U8"/>"#))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet><ContainerSet>
            <SequenceContainer name="AllMyPackets" abstract="true">
            <EntryList><ParameterRefEntry parameterRef="ID"/>
            <ParameterRefEntry parameterRef="Length"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="MyPacket1" abstract="true">
            <EntryList><ParameterRefEntry parameterRef="Volt"/></EntryList>
            <BaseContainer containerRef="AllMyPackets"><RestrictionCriteria>
            <Comparison parameterRef="ID" value="10"/></RestrictionCriteria>
            </BaseContainer></SequenceContainer></ContainerSet>"#,
            u(8)
        ),
        r#"<ArgumentTypeSet><IntegerArgumentType name="A8" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
            </ArgumentTypeSet><MetaCommandSet>
            <MetaCommand name="Cmd" abstract="true"><ArgumentList>
            <Argument name="Op" argumentTypeRef="A8" initialValue="7"/>
            </ArgumentList><CommandContainer name="CmdC"><EntryList>
            <ArgumentRefEntry argumentRef="Op"/></EntryList>
            </CommandContainer></MetaCommand></MetaCommandSet>"#,
    )
}

#[test]
fn abstract_packet() {
    // Contradictory 61. Under reject, no abstract container or meta-command
    // is a packet: the generated code has none of them, the run-time codec
    // refuses to pack one, naming the resolution that packs it, and a
    // packet whose deepest match is abstract fails with NoMatch.
    let doc = abstract_doc();
    for flags in ["", "abstract-packet:reject"] {
        let m = runtime(&doc, flags);
        let p1 = m.container(m.top(), "/Sat/MyPacket1").unwrap();
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
        let e = m.describe(&m.pack(p1, &m.store(), &mut out).unwrap_err());
        assert!(
            e.contains("/Sat/MyPacket1 is abstract")
                && e.contains(
                    r#"Resolutions::parse(["abstract-packet:pack"])"#
                )
                && e.contains("(contradictory 61"),
            "{e}"
        );
        let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let e = m.describe(&m.pack(cmd, &m.store(), &mut out).unwrap_err());
        assert!(e.contains("abstract-packet:pack"), "{e}");
        let all = "/Sat/AllMyPackets";
        let got = unpacked(&m, all, &unhex("0a0203"), &[], debug);
        let e = got.unwrap_err();
        assert!(e.contains("matches"), "{e}");
        let rs = rust::emit(&generated(&doc, flags), "test.xtce", true);
        assert!(!rs.contains("pub struct MyPacket1 "), "{rs}");
    }
    // Under pack, each is a packet of its own entries: MyPacket1 holds ID,
    // Length and Volt, and is chosen where ID is 10, as in the Green
    // Book's example; AllMyPackets holds its own two otherwise.
    let flags = "abstract-packet:pack";
    let m = runtime(&doc, flags);
    let all = m.container(m.top(), "/Sat/AllMyPackets").unwrap();
    let mut scratch = m.scratch();
    for (h, path) in
        [("0a0203", "/Sat/MyPacket1"), ("0b02", "/Sat/AllMyPackets")]
    {
        let got = m.unpack(all, &unhex(h), &mut scratch).unwrap();
        assert_eq!(m.path_of_node(got), path, "{h}");
    }
    let mut store = m.store();
    for (p, v) in [("/Sat/ID", 10), ("/Sat/Length", 2), ("/Sat/Volt", 3)] {
        let slot = m.parameter(m.top(), p).unwrap();
        store.set(slot, Datum::Int(v)).unwrap();
    }
    let p1 = m.container(m.top(), "/Sat/MyPacket1").unwrap();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
    assert_eq!(m.pack(p1, &store, &mut out).unwrap(), unhex("0a0203"));
    let cmd = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
    assert_eq!(m.pack(cmd, &m.store(), &mut out).unwrap(), unhex("07"));
    let script = r#"for h in ["0a0203", "0b02"]:
    p = sat.AllMyPacketsKind.decode(bytes.fromhex(h))
    print(type(p).__name__, vals(p), p.to_bytes().hex())
print(sat.Cmd().to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(
            got,
            ["MyPacket1 [2, 3] 0a0203", "AllMyPackets [11, 2] 0b02", "07",]
        );
    }
    let gen = generated(&doc, flags);
    let rs = rust::emit(&gen, "test.xtce", true);
    assert!(rs.contains("pub struct MyPacket1 "), "{rs}");
    if have_cc() {
        let cs = c::emit(&gen, "test.xtce", None).unwrap();
        assert!(cs.contains("MyPacket1"), "{cs}");
        assert_compiles(&cs, &["c", "c++"]);
    }
}

/// A container P of F, a float held as a 32-bit IEEE 754 value.
///
/// # Returns
///
/// The document.
fn float32_doc() -> String {
    container(
        r#"<FloatParameterType name="F32"><FloatDataEncoding
            sizeInBits="32"/></FloatParameterType>"#,
        r#"<Parameter name="F" parameterTypeRef="F32"/>"#,
        r#"<ParameterRefEntry parameterRef="F"/>"#,
        "",
    )
}

#[test]
fn float_overflow() {
    // Undefined 98: 1e300 is finite, and too large for a binary32, which
    // IEEE 754 rounds to infinity. Under reject it is refused as out of
    // range when it is encoded; under ieee-overflow it is infinity.
    let doc = float32_doc();
    let script = r#"print(attempt(lambda: sat.P(f=1e300).to_bytes()))
print(attempt(lambda: sat.P(f=-1e300).to_bytes()))
print(attempt(lambda: sat.P(f=1.0).to_bytes().hex()))
print(attempt(lambda: sat.P(f=float("inf")).to_bytes().hex()))
"#;
    for (flags, want) in [
        (
            "float-overflow:reject",
            ["error OutOfRange", "error OutOfRange"],
        ),
        (
            "float-overflow:ieee-overflow",
            ["b'\\x7f\\x80\\x00\\x00'", "b'\\xff\\x80\\x00\\x00'"],
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got[..2], want, "{flags}");
            // Neither changes a value that fits, or an infinity.
            assert_eq!(got[2..], ["3f800000", "7f800000"], "{flags}");
        }
        let m = runtime(&doc, flags);
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let slot = m.parameter(m.top(), "/Sat/F").unwrap();
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
        for raw in [false, true] {
            let mut store = m.store();
            if raw {
                store.set_raw(slot, Datum::Float(1e300)).unwrap();
            } else {
                store.set(slot, Datum::Float(1e300)).unwrap();
            }
            let got = m.pack(p, &store, &mut out).map(|b| b.to_vec());
            if flags.ends_with("reject") {
                let e = m.describe(&got.unwrap_err());
                assert!(e.contains("outside its valid range, its"), "{e}");
            } else {
                assert_eq!(got.unwrap(), unhex("7f800000"), "{raw}");
            }
        }
        let gen = generated(&doc, flags);
        let rs = rust::emit(&gen, "test.xtce", true);
        let cs = c::emit(&gen, "test.xtce", None).unwrap();
        let fits = flags.ends_with("reject");
        assert_eq!(rs.contains("pk::float_fit("), fits, "{rs}");
        assert_eq!(cs.contains("xtce_pk_float_fit("), fits, "{cs}");
        if have_cc() {
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
    // The default is reject; tcs-xtce 0 took ieee-overflow.
    let gen = compile_with(&[doc.as_str()], &Options::current(""));
    assert!(rust::emit(&gen, "test.xtce", true).contains("pk::float_fit("));
}

/// A container P of F, of float type FT, which may write a sizeInBits.
///
/// # Arguments
///
/// * `size` - FT's sizeInBits attribute, as ` sizeInBits="32"`; "" for
///            none.
/// * `enc`  - FT's data encoding.
///
/// # Returns
///
/// The document.
fn float_type_doc(size: &str, enc: &str) -> String {
    container(
        &format!(
            r#"<FloatParameterType name="FT"{size}>{enc}</FloatParameterType>"#
        ),
        r#"<Parameter name="F" parameterTypeRef="FT"/>"#,
        r#"<ParameterRefEntry parameterRef="F"/>"#,
        "",
    )
}

/// A document with one meta-command, C, of one argument A, of float type
/// AT, of 32 bits, held in a 64-bit float encoding.
///
/// # Returns
///
/// The document.
fn float_type_command() -> String {
    mission(
        "",
        r#"<ArgumentTypeSet><FloatArgumentType name="AT" sizeInBits="32">
            <FloatDataEncoding sizeInBits="64"/></FloatArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="C">
            <ArgumentList><Argument name="A" argumentTypeRef="AT"/>
            </ArgumentList><CommandContainer name="CC"><EntryList>
            <ArgumentRefEntry argumentRef="A"/></EntryList>
            </CommandContainer></MetaCommand></MetaCommandSet>"#,
    )
}

/// An integer encoding of some bits, optionally with a calibrator that
/// multiplies the raw value by 1e38.
///
/// # Arguments
///
/// * `bits` - Its size in bits.
/// * `cal`  - Whether it has the calibrator.
///
/// # Returns
///
/// The encoding's XML.
fn int_enc(bits: u32, cal: bool) -> String {
    let cal = if cal {
        r#"<DefaultCalibrator><PolynomialCalibrator><Term
            coefficient="1e38" exponent="1"/></PolynomialCalibrator>
            </DefaultCalibrator>"#
    } else {
        ""
    };
    format!(
        r#"<IntegerDataEncoding sizeInBits="{bits}">{cal}
            </IntegerDataEncoding>"#
    )
}

/// A float encoding of some bits.
///
/// # Arguments
///
/// * `bits` - Its size in bits.
///
/// # Returns
///
/// The encoding's XML.
fn float_enc(bits: u32) -> String {
    format!(r#"<FloatDataEncoding sizeInBits="{bits}"/>"#)
}

#[test]
fn float_type_size_refuses_only_where_the_readings_differ() {
    // Ambiguous 25: reject refuses a sizeInBits narrower than a float
    // encoding, than an uncalibrated integer encoding's values beyond
    // what the float holds exactly, or below 64 with a calibrator or for
    // a number held as text. A size left out is its default, 32, as
    // though written (the user, 2026-12-23, suite Q339).
    let size = |n: u32| format!(r#" sizeInBits="{n}""#);
    let coded = |bits: u32, enc: &str| {
        format!(
            r#"<IntegerDataEncoding sizeInBits="{bits}" encoding="{enc}"/>"#
        )
    };
    let text = r#"<StringDataEncoding><Variable maxSizeInBits="128">
        <TerminationChar>00</TerminationChar></Variable>
        </StringDataEncoding>"#;
    let (s32, s64) = (size(32), size(64));
    let cases = [
        // An unwritten size is 32, as though written.
        ("", float_enc(32), None),
        ("", int_enc(24, false), None),
        (
            "",
            float_enc(64),
            Some("leaves sizeInBits to its default, 32,"),
        ),
        ("", int_enc(64, false), Some("a 64-bit unsigned integer")),
        ("", int_enc(8, true), Some("and a calibrator")),
        ("", text.to_string(), Some("held as text")),
        (&*s32, float_enc(32), None),
        (&*s64, float_enc(64), None),
        (&*s32, float_enc(64), Some("a 64-bit float encoding")),
        (&*s64, float_enc(80), Some("a 80-bit float encoding")),
        // An integer encoding's largest magnitude against 2 to the 24th
        // or 53rd, up to which the float holds every integer exactly.
        (&*s32, int_enc(24, false), None),
        (&*s32, coded(25, "twosComplement"), None),
        (&*s32, coded(28, "packedBCD"), None),
        (&*s32, coded(32, "BCD"), None),
        (&*s32, int_enc(25, false), Some("a 25-bit unsigned integer")),
        (
            &*s32,
            coded(26, "twosComplement"),
            Some("26-bit twosComplement"),
        ),
        (&*s32, coded(32, "packedBCD"), Some("a 32-bit packedBCD")),
        (&*s64, int_enc(53, false), None),
        (&*s64, coded(54, "signMagnitude"), None),
        (&*s64, int_enc(54, false), Some("a 54-bit unsigned integer")),
        // A calibrator or a number held as text, below 64.
        (&*s32, int_enc(8, true), Some("and a calibrator")),
        (&*s64, int_enc(8, true), None),
        (&*size(128), int_enc(8, true), None),
        (&*s32, text.to_string(), Some("held as text")),
        (&*s64, text.to_string(), None),
    ];
    // A number held as text needs number-text:decimal-text, and 28-bit
    // packed BCD bcd-size:nibbles, given with each.
    const REJECT: &str = concat!(
        "float-type-size:reject,",
        "number-text:decimal-text,bcd-size:nibbles"
    );
    const ENCODING: &str = concat!(
        "float-type-size:encoding-size,",
        "number-text:decimal-text,bcd-size:nibbles"
    );
    const TYPE: &str = concat!(
        "float-type-size:type-size,",
        "number-text:decimal-text,bcd-size:nibbles"
    );
    for (size, enc, why) in cases {
        let doc = float_type_doc(size, &enc);
        let Some(why) = why else {
            generated(&doc, REJECT);
            continue;
        };
        let got = refused(&doc, REJECT);
        assert!(got.contains(why), "{size} {enc}: {got}");
        assert!(got.contains("(ambiguous 25)"), "{got}");
        assert!(got.contains("encoding-size, type-size"), "{got}");
        if !enc.contains("String") && !enc.contains("BCD") {
            assert_default_rejects(&doc, "float-type-size");
        }
        // The other readings read it.
        generated(&doc, ENCODING);
        generated(&doc, TYPE);
    }
    // A calibrated float encoding too, and an argument's type.
    let doc = float_type_doc(
        &size(32),
        r#"<FloatDataEncoding sizeInBits="32"><DefaultCalibrator>
            <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
            </PolynomialCalibrator></DefaultCalibrator></FloatDataEncoding>"#,
    );
    let got = refused(&doc, "float-type-size:reject");
    assert!(got.contains("and a calibrator"), "{got}");
    let got = refused(&float_type_command(), "float-type-size:reject");
    assert!(got.contains("a 64-bit float encoding"), "{got}");
    assert_default_rejects(&float_type_command(), "float-type-size");
}

#[test]
fn float_type_size_left_out_is_32_in_the_run_time_codec() {
    // Ambiguous 25, a float type that leaves sizeInBits to its default,
    // 32, in a 64-bit encoding, as the suite's
    // named-float-type-size-default has it: under type-size 0.1 is
    // rounded to a 32-bit float's, decoding and encoding; under
    // encoding-size it is kept.
    let doc = float_type_doc("", &float_enc(64));
    let f = ["/Sat/F".to_string()];
    for (flags, tenth, want) in [
        ("float-type-size:encoding-size", 0.1, "3fb999999999999a"),
        (
            "float-type-size:type-size",
            0.10000000149011612,
            "3fb99999a0000000",
        ),
    ] {
        let m = runtime(&doc, flags);
        let got = unpacked(&m, "/Sat/P", &unhex("3fb999999999999a"), &f, debug);
        assert_eq!(got.unwrap(), [debug(&Datum::Float(tenth))], "{flags}");
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let slot = m.parameter(m.top(), "/Sat/F").unwrap();
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
        let mut store = m.store();
        store.set(slot, Datum::Float(0.1)).unwrap();
        let got = m.pack(p, &store, &mut out).unwrap();
        assert_eq!(got, unhex(want), "{flags}");
    }
    let got = refused(&doc, "float-type-size:reject");
    assert!(
        got.contains("leaves sizeInBits to its default, 32,"),
        "{got}"
    );
    assert_default_rejects(&doc, "float-type-size");
}

#[test]
fn float_type_size_readings_in_the_run_time_codec() {
    // Ambiguous 25: a 32-bit type in a 64-bit encoding. Under
    // encoding-size, tcs-xtce 0's reading, 1e300 and 0.1 are kept; under
    // type-size, 0.1 is rounded to a 32-bit float's, and 1e300, beyond
    // its range, is refused, decoding and encoding.
    let doc = float_type_doc(r#" sizeInBits="32""#, &float_enc(64));
    let f = ["/Sat/F".to_string()];
    for (flags, big, tenth) in [
        ("float-type-size:encoding-size", Some(1e300), 0.1),
        ("float-type-size:type-size", None, 0.10000000149011612),
    ] {
        let m = runtime(&doc, flags);
        let got = unpacked(&m, "/Sat/P", &unhex("7e37e43c8800759c"), &f, debug);
        match big {
            Some(x) => assert_eq!(got.unwrap(), [debug(&Datum::Float(x))]),
            None => {
                let e = got.unwrap_err();
                assert!(e.contains("outside its valid range"), "{e}")
            }
        }
        let got = unpacked(&m, "/Sat/P", &unhex("3fb999999999999a"), &f, debug);
        assert_eq!(got.unwrap(), [debug(&Datum::Float(tenth))], "{flags}");
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let slot = m.parameter(m.top(), "/Sat/F").unwrap();
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
        let mut store = m.store();
        store.set(slot, Datum::Float(1e300)).unwrap();
        let got = m.pack(p, &store, &mut out).map(|b| b.to_vec());
        match big {
            Some(_) => assert_eq!(got.unwrap(), unhex("7e37e43c8800759c")),
            None => {
                let e = m.describe(&got.unwrap_err());
                assert!(e.contains("outside its valid range"), "{e}");
            }
        }
        store.set(slot, Datum::Float(0.1)).unwrap();
        let want = if big.is_some() {
            "3fb999999999999a"
        } else {
            "3fb99999a0000000"
        };
        assert_eq!(m.pack(p, &store, &mut out).unwrap(), unhex(want));
        // An argument's type too.
        let m = runtime(&float_type_command(), flags);
        let c = m.meta_command(m.top(), "/Sat/C").unwrap();
        let mut store = m.store();
        store
            .set(m.argument(c, "A").unwrap(), Datum::Float(0.1))
            .unwrap();
        assert_eq!(m.pack(c, &store, &mut out).unwrap(), unhex(want));
    }
    // An integer encoding a 32-bit float can't hold exactly, and a
    // calibrator that gives a value beyond its range.
    let doc = float_type_doc(r#" sizeInBits="32""#, &int_enc(32, false));
    for (flags, want) in [
        ("float-type-size:encoding-size", 16777217.0),
        ("float-type-size:type-size", 16777216.0),
    ] {
        let m = runtime(&doc, flags);
        let got = unpacked(&m, "/Sat/P", &unhex("01000001"), &f, debug);
        assert_eq!(got.unwrap(), [debug(&Datum::Float(want))], "{flags}");
    }
    let doc = float_type_doc(r#" sizeInBits="32""#, &int_enc(8, true));
    let m = runtime(&doc, "float-type-size:encoding-size");
    let got = unpacked(&m, "/Sat/P", &unhex("0a"), &f, debug);
    assert_eq!(got.unwrap(), [debug(&Datum::Float(1e39))]);
    let m = runtime(&doc, "float-type-size:type-size");
    let got = unpacked(&m, "/Sat/P", &unhex("01"), &f, debug);
    assert_eq!(got.unwrap(), [debug(&Datum::Float(1e38f32 as f64))]);
    let e = unpacked(&m, "/Sat/P", &unhex("0a"), &f, debug).unwrap_err();
    assert!(e.contains("outside its valid range"), "{e}");
}

#[test]
fn a_wide_float_beyond_a_double_is_refused() {
    // A finite 128-bit IEEE value of 2 to the 1024th, beyond a double's
    // range, was decoded as an infinity; it is refused as out of range,
    // a limitation of holding doubles. An infinity in the packet is kept.
    let doc = float_type_doc(r#" sizeInBits="128""#, &float_enc(128));
    let zeros = "0".repeat(28);
    let (big, inf) = (format!("43ff{zeros}"), format!("7fff{zeros}"));
    let f = ["/Sat/F".to_string()];
    let m = runtime(&doc, "");
    let e = unpacked(&m, "/Sat/P", &unhex(&big), &f, debug).unwrap_err();
    assert!(e.contains("outside its valid range"), "{e}");
    let got = unpacked(&m, "/Sat/P", &unhex(&inf), &f, debug);
    assert_eq!(got.unwrap(), [debug(&Datum::Float(f64::INFINITY))]);
    let script = format!(
        "print(attempt(lambda: sat.P.decode(bytes.fromhex(\"{big}\")).f))
print(sat.P.decode(bytes.fromhex(\"{inf}\")).f)
"
    );
    if let Some(got) = in_python(&doc, "", &script) {
        assert_eq!(got, ["error OutOfRange", "inf"]);
    }
}

#[test]
fn float_type_size_readings_in_generated_code() {
    // Ambiguous 25, as the run-time codec reads it.
    let doc = float_type_doc(r#" sizeInBits="32""#, &float_enc(64));
    let script = r#"def f(h):
    return sat.P.decode(bytes.fromhex(h)).f
print(attempt(lambda: f("7e37e43c8800759c")))
print(f("3fb999999999999a"))
print(attempt(lambda: sat.P(f=1e300).to_bytes().hex()))
print(sat.P(f=0.1).to_bytes().hex())
"#;
    for (flags, want) in [
        (
            "float-type-size:encoding-size",
            ["1e+300", "0.1", "7e37e43c8800759c", "3fb999999999999a"],
        ),
        (
            "float-type-size:type-size",
            [
                "error OutOfRange",
                "0.10000000149011612",
                "error OutOfRange",
                "3fb99999a0000000",
            ],
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let single = flags.ends_with("type-size");
        let gen = generated(&doc, flags);
        let rs = rust::emit(&gen, "test.xtce", true);
        assert_eq!(rs.contains("pk::float_fit("), single, "{rs}");
        let cs = c::emit(&gen, "test.xtce", None).unwrap();
        assert_eq!(cs.contains("xtce_pk_float_fit("), single, "{cs}");
        if have_cc() {
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
    let doc = float_type_command();
    let script = "print(sat.C(a=0.1).to_bytes().hex())\n";
    if let Some(got) = in_python(&doc, "float-type-size:type-size", script) {
        assert_eq!(got, ["3fb99999a0000000"]);
    }
    let gen = generated(&doc, "float-type-size:type-size");
    assert!(rust::emit(&gen, "test.xtce", true).contains("pk::float_fit("));
    let cs = c::emit(&gen, "test.xtce", None).unwrap();
    assert!(cs.contains("xtce_pk_float_fit("), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
}

/// A mission whose container Main includes abstract Abs, which holds X,
/// then T. CA, holding A, derives from Abs where X is 1; CB, holding B,
/// where X is at least 1, so that both match a packet whose X is 1
/// (contradictory 22).
///
/// # Arguments
///
/// * `more` - More containers.
///
/// # Returns
///
/// The document.
fn dynamic_doc(more: &str) -> String {
    let derived = |name: &str, base: &str, p: &str, crit: &str| {
        format!(
            r#"<SequenceContainer name="{name}"><EntryList>
            <ParameterRefEntry parameterRef="{p}"/></EntryList>
            <BaseContainer containerRef="{base}"><RestrictionCriteria>
            {crit}</RestrictionCriteria></BaseContainer>
            </SequenceContainer>"#
        )
    };
    let params: String = ["X", "A", "B", "C", "T"]
        .iter()
        .map(|p| format!(r#"<Parameter name="{p}" parameterTypeRef="U8"/>"#))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet>
            <ContainerSet><SequenceContainer name="Main"><EntryList>
            <ContainerRefEntry containerRef="Abs"/>
            <ParameterRefEntry parameterRef="T"/></EntryList>
            </SequenceContainer><SequenceContainer name="Abs"
            abstract="true"><EntryList><ParameterRefEntry
            parameterRef="X"/></EntryList></SequenceContainer>
            {}{}{more}</ContainerSet>"#,
            u(8),
            derived(
                "CA",
                "Abs",
                "A",
                r#"<Comparison parameterRef="X" value="1"/>"#
            ),
            derived(
                "CB",
                "Abs",
                "B",
                r#"<Comparison parameterRef="X" value="1"
                comparisonOperator="&gt;="/>"#
            ),
        ),
        "",
    )
}

#[test]
fn dynamic_container_matching_takes_the_first_on_request() {
    // The first derived container whose criteria hold, in document order;
    // none, and Abs alone (contradictory 22; Green Book 4.3.4.8.5.2 and
    // 5.5).
    let doc = dynamic_doc("");
    let got = refused(&doc, "");
    assert!(
        got.contains("its other resolutions, first, overlay"),
        "{got}"
    );
    let m = runtime(&doc, "dynamic-match:first");
    for (data, want) in [
        // X is 1: CA, though CB matches too.
        ("0107ee", "1 7 - - 238"),
        // X is 2: CB.
        ("020811", "2 - 8 - 17"),
        // X is 0: Abs alone.
        ("0011", "0 - - - 17"),
    ] {
        let bytes = unhex(data);
        let node = m.container(m.top(), "/Sat/Main").unwrap();
        let mut scratch = m.scratch();
        m.unpack(node, &bytes, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = ["X", "A", "B", "C", "T"]
            .iter()
            .map(|p| {
                let slot = m.parameter(m.top(), &format!("/Sat/{p}")).unwrap();
                match store.get(slot) {
                    Some(Datum::Int(v)) => v.to_string(),
                    _ => "-".into(),
                }
            })
            .collect();
        assert_eq!(got.join(" "), want, "{data}");
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
        assert_eq!(m.pack(node, &store, &mut out).unwrap(), &bytes[..]);
    }
    // The generated Python decodes and encodes the same.
    let script = r#"
for h in ["0107ee", "020811", "0011"]:
    p = sat.Main.decode(bytes.fromhex(h))
    print(p.x, p.a, p.b, p.t, p.to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, "dynamic-match:first", script) {
        assert_eq!(
            got,
            [
                "1 7 None 238 0107ee",
                "2 None 8 17 020811",
                "0 None None 17 0011",
            ]
        );
    }
    // The generated C compiles without warnings.
    if have_cc() {
        let m = generated(&doc, "dynamic-match:first");
        let code = c::emit(&m, "test.xtce", None).unwrap();
        assert_compiles(&code, &["c", "c++"]);
    }
    // A container derived from one derived from Abs, and an abstract one
    // derived from Abs, which the Element Description doesn't speak of.
    let deeper = r#"<SequenceContainer name="CC"><EntryList>
        <ParameterRefEntry parameterRef="C"/></EntryList>
        <BaseContainer containerRef="CB"/></SequenceContainer>"#;
    let got = refused(&dynamic_doc(deeper), "dynamic-match:first");
    assert!(got.contains("CB, derived from abstract"), "{got}");
    assert!(got.contains("is one others derive from"), "{got}");
    let got = refused(
        &dynamic_doc(
            &deeper
                .replace(r#"name="CC">"#, r#"name="CC" abstract="true">"#)
                .replace(r#"containerRef="CB""#, r#"containerRef="Abs""#),
        ),
        "dynamic-match:first",
    );
    assert!(got.contains("CC, derived from abstract"), "{got}");
    assert!(got.contains("is abstract"), "{got}");
}

/// A mission whose container Base holds X. CA, holding A, derives from
/// it where X is 1; CB, holding B, where X is at least 1, so that both
/// match a packet whose X is 1; and CC, holding C, where X is 3, which
/// excludes CA (undefined 24).
///
/// # Arguments
///
/// * `abstract_` - Whether Base is abstract.
///
/// # Returns
///
/// The document.
fn derived_doc(abstract_: bool) -> String {
    let derived = |name: &str, p: &str, crit: &str| {
        format!(
            r#"<SequenceContainer name="{name}"><EntryList>
            <ParameterRefEntry parameterRef="{p}"/></EntryList>
            <BaseContainer containerRef="Base"><RestrictionCriteria>
            {crit}</RestrictionCriteria></BaseContainer>
            </SequenceContainer>"#
        )
    };
    let params: String = ["X", "A", "B", "C"]
        .iter()
        .map(|p| format!(r#"<Parameter name="{p}" parameterTypeRef="U8"/>"#))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet>
            <ContainerSet><SequenceContainer name="Base"
            abstract="{abstract_}"><EntryList><ParameterRefEntry
            parameterRef="X"/></EntryList></SequenceContainer>
            {}{}{}</ContainerSet>"#,
            u(8),
            derived("CA", "A", r#"<Comparison parameterRef="X" value="1"/>"#),
            derived(
                "CB",
                "B",
                r#"<Comparison parameterRef="X" value="1"
                comparisonOperator="&gt;="/>"#
            ),
            derived("CC", "C", r#"<Comparison parameterRef="X" value="3"/>"#),
        ),
        "",
    )
}

#[test]
fn derived_matches_are_refused_taken_or_failed() {
    // Undefined 24: CA and CB both match a packet whose X is 1.
    let doc = derived_doc(true);
    assert_default_rejects(&doc, "derived-match");
    let got = refused(&doc, "derived-match:reject");
    assert!(got.contains("container /Sat/CB"), "{got}");
    assert!(got.contains("container /Sat/CA, both derived"), "{got}");
    assert!(got.contains("undefined 24"), "{got}");
    assert!(got.contains("other resolutions, first, runtime-e"), "{got}");
    let show = |d: &Datum| match d {
        Datum::Int(v) => v.to_string(),
        _ => format!("{d:?}"),
    };
    let names: Vec<String> =
        ["A", "B"].iter().map(|p| format!("/Sat/{p}")).collect();
    for (flags, data, want) in [
        ("derived-match:first", "0107", Ok("7 -")),
        ("derived-match:first", "0209", Ok("- 9")),
        ("derived-match:runtime-error", "0107", Err("more than one")),
        ("derived-match:runtime-error", "0209", Ok("- 9")),
        ("derived-match:runtime-error", "0009", Err("no container")),
    ] {
        let m = runtime(&doc, flags);
        let node = m.container(m.top(), "/Sat/Base").unwrap();
        let mut scratch = m.scratch();
        let got = m
            .unpack(node, &unhex(data), &mut scratch)
            .map_err(|e| e.to_string())
            .map(|_| {
                let mut store = m.store();
                store.commit(&scratch).unwrap();
                names
                    .iter()
                    .map(|p| {
                        let slot = m.parameter(m.top(), p).unwrap();
                        store.get(slot).map_or("-".into(), |d| show(&d))
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            });
        match (got, want) {
            (Ok(g), Ok(w)) => assert_eq!(g, w, "{flags} {data}"),
            (Err(g), Err(w)) => assert!(g.contains(w), "{flags} {data}: {g}"),
            (g, w) => panic!("{flags} {data}: {g:?}, not {w:?}"),
        }
    }
    // The generated Python decodes the same.
    let script = r#"for h in ["0107", "0209", "0009"]:
    print(attempt(lambda: vals(sat.BaseKind.decode(bytes.fromhex(h)))))
"#;
    for (flags, want) in [
        ("derived-match:first", ["[7]", "[2, 9]", "error NoMatch"]),
        (
            "derived-match:runtime-error",
            ["error Ambiguous", "[2, 9]", "error NoMatch"],
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
    }
    // The generated C and Rust test them together.
    let m = generated(&doc, "derived-match:runtime-error");
    let code = c::emit(&m, "test.xtce", None).unwrap();
    assert!(code.contains("XTCE_PK_AMBIGUOUS"), "{code}");
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
    let code = rust::emit(&m, "test.xtce", false);
    assert!(code.contains("PacketError::Ambiguous"), "{code}");
    let code = c::emit(&generated(&doc, "derived-match:first"), "t", None);
    assert!(!code.unwrap().contains("XTCE_PK_AMBIGUOUS"));
}

#[test]
fn derived_matches_that_exclude_each_other_are_taken() {
    // CA and CC compare X by == with different constants; with CB gone,
    // no two can both hold, and the default reads them.
    let doc = derived_doc(false);
    let start = doc.find(r#"<SequenceContainer name="CB""#).unwrap();
    let end = start + doc[start..].find("</SequenceContainer>").unwrap();
    let doc = format!("{}{}", &doc[..start], &doc[end + 20..]);
    let m = generated(&doc, "derived-match:reject");
    assert!(m.nodes.iter().all(|n| n.get(&m.recs).error.is_none()));
    let got = refused(&derived_doc(false), "derived-match:reject");
    assert!(got.contains("container /Sat/CB"), "{got}");
}

/// A mission whose abstract container Base holds X, an 8-bit value, and
/// CA and CB, holding A and B, derive from it with the criteria given.
///
/// # Arguments
///
/// * `ca` - The XML inside CA's RestrictionCriteria.
/// * `cb` - The XML inside CB's.
///
/// # Returns
///
/// The document.
fn two_derived_doc(ca: &str, cb: &str) -> String {
    let derived = |name: &str, p: &str, crit: &str| {
        format!(
            r#"<SequenceContainer name="{name}"><EntryList>
            <ParameterRefEntry parameterRef="{p}"/></EntryList>
            <BaseContainer containerRef="Base"><RestrictionCriteria>
            {crit}</RestrictionCriteria></BaseContainer>
            </SequenceContainer>"#
        )
    };
    let params: String = ["X", "A", "B"]
        .iter()
        .map(|p| format!(r#"<Parameter name="{p}" parameterTypeRef="U8"/>"#))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet>
            <ContainerSet><SequenceContainer name="Base"
            abstract="true"><EntryList><ParameterRefEntry
            parameterRef="X"/></EntryList></SequenceContainer>
            {}{}</ContainerSet>"#,
            u(8),
            derived("CA", "A", ca),
            derived("CB", "B", cb),
        ),
        "",
    )
}

/// A Comparison of X with a value, for [`two_derived_doc`].
///
/// # Arguments
///
/// * `op`    - The operator, escaped for XML.
/// * `value` - The value.
///
/// # Returns
///
/// Its XML.
fn x_is(op: &str, value: &str) -> String {
    format!(
        r#"<Comparison parameterRef="X" comparisonOperator="{op}"
        value="{value}"/>"#
    )
}

/// A ComparisonList of comparisons of X, all of which must hold.
///
/// # Arguments
///
/// * `cs` - Each comparison's operator, escaped for XML, and value.
///
/// # Returns
///
/// Its XML.
fn x_all(cs: &[(&str, &str)]) -> String {
    let all: String = cs.iter().map(|(o, v)| x_is(o, v)).collect();
    format!("<ComparisonList>{all}</ComparisonList>")
}

/// A BooleanExpression of conditions on X, one of which must hold.
///
/// # Arguments
///
/// * `cs` - Each condition's operator, escaped for XML, and value.
///
/// # Returns
///
/// Its XML.
fn x_any(cs: &[(&str, &str)]) -> String {
    let any: String = cs
        .iter()
        .map(|(o, v)| {
            format!(
                r#"<Condition><ParameterInstanceRef parameterRef="X"/>
                <ComparisonOperator>{o}</ComparisonOperator>
                <Value>{v}</Value></Condition>"#
            )
        })
        .collect();
    format!(
        "<BooleanExpression><ORedConditions>{any}</ORedConditions>\
         </BooleanExpression>"
    )
}

#[test]
fn derived_matches_no_value_meets_together_are_taken() {
    // Undefined 24: criteria that leave X nothing it can be in both are
    // read under the default, comparisons other than == too.
    for (ca, cb) in [
        (x_is("&gt;", "10"), x_is("&lt;=", "10")),
        (x_is("==", "5"), x_is("&gt;", "10")),
        (x_is("&lt;", "3"), x_is("&gt;=", "3")),
        (x_is("!=", "4"), x_is("==", "4")),
        (
            x_all(&[("&gt;=", "1"), ("&lt;=", "5")]),
            x_all(&[("&gt;=", "6"), ("&lt;=", "9")]),
        ),
        // Together they leave X only 5, which != takes away.
        (x_all(&[("&gt;=", "5"), ("!=", "5")]), x_is("&lt;=", "5")),
        (x_any(&[("==", "1"), ("==", "2")]), x_is("&gt;=", "3")),
        (
            x_any(&[("&lt;", "2"), ("&gt;", "8")]),
            x_all(&[("&gt;=", "2"), ("&lt;=", "8")]),
        ),
    ] {
        let doc = two_derived_doc(&ca, &cb);
        let m = generated(&doc, "derived-match:reject");
        assert!(
            m.nodes.iter().all(|n| n.get(&m.recs).error.is_none()),
            "{ca} {cb}"
        );
    }
}

#[test]
fn derived_matches_some_value_meets_together_are_refused() {
    // Each leaves X a value that meets both, or one tcs-xtce can't rule
    // out: X is 1.5 for > 1 and < 2, as far as the test knows.
    for (ca, cb) in [
        (x_is("&gt;=", "5"), x_is("&lt;=", "5")),
        (
            x_all(&[("&gt;=", "1"), ("&lt;=", "5")]),
            x_all(&[("&gt;=", "5"), ("&lt;=", "9")]),
        ),
        (x_is("&gt;", "1"), x_is("&lt;", "2")),
        (x_is("!=", "1"), x_is("!=", "2")),
        (x_any(&[("==", "1"), ("==", "3")]), x_is("&gt;=", "3")),
    ] {
        let doc = two_derived_doc(&ca, &cb);
        let got = refused(&doc, "derived-match:reject");
        assert!(got.contains("container /Sat/CB"), "{ca} {cb}: {got}");
        assert!(got.contains("X > 10 and X <= 10"), "{got}");
    }
}

/// A mission whose abstract container Base holds H, an 8-bit value, and
/// CA and CB derive from it, each where an ID is 1 and 2: the ID Base
/// holds after H, or, with `own`, an ID each holds first itself, as
/// `--resolve-open forward-condition:decode-then-test` reads criteria on
/// a container's own entries (contradictory 17).
///
/// # Arguments
///
/// * `own`    - Whether each holds its own ID.
/// * `before` - What CB holds before its ID: nothing, or an entry.
/// * `cb_id`  - The parameter CB holds as its ID: `ID`, or `Wide`, a
///              16-bit value.
///
/// # Returns
///
/// The document.
fn id_doc(own: bool, before: &str, cb_id: &str) -> String {
    let derived = |name: &str, id: &str, pre: &str, value: &str| {
        let entry = if own {
            format!(r#"{pre}<ParameterRefEntry parameterRef="{id}"/>"#)
        } else {
            String::new()
        };
        format!(
            r#"<SequenceContainer name="{name}"><EntryList>{entry}
            <ParameterRefEntry parameterRef="{name}V"/></EntryList>
            <BaseContainer containerRef="Base"><RestrictionCriteria>
            <Comparison parameterRef="{id}" value="{value}"/>
            </RestrictionCriteria></BaseContainer></SequenceContainer>"#
        )
    };
    let params: String = ["H", "ID", "CAV", "CBV"]
        .iter()
        .map(|p| format!(r#"<Parameter name="{p}" parameterTypeRef="U8"/>"#))
        .collect();
    let base_id = if own {
        ""
    } else {
        r#"<ParameterRefEntry parameterRef="ID"/>"#
    };
    mission(
        &format!(
            r#"<ParameterTypeSet>{}{}</ParameterTypeSet>
            <ParameterSet>{params}<Parameter name="Wide"
            parameterTypeRef="U16"/></ParameterSet>
            <ContainerSet><SequenceContainer name="Base"
            abstract="true"><EntryList><ParameterRefEntry
            parameterRef="H"/>{base_id}</EntryList></SequenceContainer>
            {}{}</ContainerSet>"#,
            u(8),
            u(16),
            derived("CA", "ID", "", "1"),
            derived("CB", cb_id, before, "2"),
        ),
        "",
    )
}

#[test]
fn derived_ids_read_from_one_place_exclude_each_other() {
    // ID == 1 and ID == 2 of the ID Base holds, under each
    // forward-condition reading.
    let doc = id_doc(false, "", "ID");
    for flags in [
        "derived-match:reject",
        "derived-match:reject,forward-condition:decode-then-test",
    ] {
        let m = generated(&doc, flags);
        assert!(
            m.nodes.iter().all(|n| n.get(&m.recs).error.is_none()),
            "{flags}"
        );
    }
    // Each holding its own ID, at the same place, of the same type: the
    // two read the same bits the same way.
    let flags = "derived-match:reject,forward-condition:decode-then-test";
    let doc = id_doc(true, "", "ID");
    let m = generated(&doc, flags);
    assert!(m.nodes.iter().all(|n| n.get(&m.recs).error.is_none()));
    let show = |d: &Datum| match d {
        Datum::Int(v) => v.to_string(),
        _ => format!("{d:?}"),
    };
    let m = runtime(&doc, flags);
    for (data, want) in [("000107", "7 -"), ("000209", "- 9")] {
        let node = m.container(m.top(), "/Sat/Base").unwrap();
        let mut scratch = m.scratch();
        m.unpack(node, &unhex(data), &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = ["/Sat/CAV", "/Sat/CBV"]
            .iter()
            .map(|p| {
                let slot = m.parameter(m.top(), p).unwrap();
                store.get(slot).map_or("-".into(), |d| show(&d))
            })
            .collect();
        assert_eq!(got.join(" "), want, "{data}");
    }
    // Under forward-condition:reject criteria on their own entries are
    // refused for that, before derived-match.
    let got = refused(&doc, "derived-match:reject");
    assert!(got.contains("forward-condition"), "{got}");
    // An ID at another place, or of another type, may hold 1 where the
    // other holds 2.
    for doc in [
        id_doc(true, r#"<ParameterRefEntry parameterRef="H"/>"#, "ID"),
        id_doc(true, "", "Wide"),
    ] {
        let got = refused(&doc, flags);
        assert!(got.contains("container /Sat/CB"), "{got}");
        assert!(got.contains("same place with the same type"), "{got}");
    }
}

#[test]
fn derived_command_matches_are_refused_taken_or_failed() {
    // Undefined 36: Ping and Echo both assign Op 1.
    let cmd = |name: &str| {
        format!(
            r#"<MetaCommand name="{name}"><BaseMetaCommand
            metaCommandRef="Cmd"><ArgumentAssignmentList>
            <ArgumentAssignment argumentName="Op" argumentValue="1"/>
            </ArgumentAssignmentList></BaseMetaCommand><CommandContainer
            name="{name}C"><EntryList/><BaseContainer containerRef="CmdC"/>
            </CommandContainer></MetaCommand>"#
        )
    };
    let doc = mission(
        "",
        &format!(
            r#"<ArgumentTypeSet><IntegerArgumentType name="U8"
            signed="false"><IntegerDataEncoding sizeInBits="8"/>
            </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>
            <MetaCommand name="Cmd" abstract="true"><ArgumentList>
            <Argument name="Op" argumentTypeRef="U8"/></ArgumentList>
            <CommandContainer name="CmdC"><EntryList><ArgumentRefEntry
            argumentRef="Op"/></EntryList></CommandContainer></MetaCommand>
            {}{}</MetaCommandSet>"#,
            cmd("Ping"),
            cmd("Echo")
        ),
    );
    assert_default_rejects(&doc, "derived-match");
    let got = refused(&doc, "derived-match:reject");
    assert!(got.contains("meta-command /Sat/Echo"), "{got}");
    assert!(got.contains("undefined 36"), "{got}");
    for (flags, want) in [
        ("derived-match:first", "ok"),
        ("derived-match:runtime-error", "more than one"),
    ] {
        let m = runtime(&doc, flags);
        let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let mut scratch = m.scratch();
        let got = m
            .unpack(c, &[1], &mut scratch)
            .map_or_else(|e| e.to_string(), |_| "ok".into());
        assert!(got.contains(want), "{flags}: {got}");
    }
}

#[test]
fn the_most_derived_command_is_taken() {
    // Undefined 36: Ping and Echo both assign Op 1; Louder derives from
    // Echo, a derivation further down, and is taken; without it, Ping and
    // Echo tie.
    let cmd = |name: &str, base: &str, assign: bool| {
        let a = if assign {
            r#"<ArgumentAssignmentList><ArgumentAssignment
            argumentName="Op" argumentValue="1"/></ArgumentAssignmentList>"#
        } else {
            ""
        };
        format!(
            r#"<MetaCommand name="{name}"><BaseMetaCommand
            metaCommandRef="{base}">{a}</BaseMetaCommand><CommandContainer
            name="{name}C"><EntryList/><BaseContainer
            containerRef="{base}C"/></CommandContainer></MetaCommand>"#
        )
    };
    let doc = |louder: bool| {
        mission(
            "",
            &format!(
                r#"<ArgumentTypeSet><IntegerArgumentType name="U8"
                signed="false"><IntegerDataEncoding sizeInBits="8"/>
                </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>
                <MetaCommand name="Cmd" abstract="true"><ArgumentList>
                <Argument name="Op" argumentTypeRef="U8"/></ArgumentList>
                <CommandContainer name="CmdC"><EntryList><ArgumentRefEntry
                argumentRef="Op"/></EntryList></CommandContainer>
                </MetaCommand>{}{}{}</MetaCommandSet>"#,
                cmd("Ping", "Cmd", true),
                cmd("Echo", "Cmd", true),
                if louder {
                    cmd("Louder", "Echo", false)
                } else {
                    String::new()
                },
            ),
        )
    };
    for (louder, want) in [(true, "/Sat/Louder"), (false, "more than one")] {
        let d = doc(louder);
        let m = runtime(&d, "derived-match:most-derived");
        let c = m.meta_command(m.top(), "/Sat/Cmd").unwrap();
        let mut scratch = m.scratch();
        let got = m
            .unpack(c, &[1], &mut scratch)
            .map_or_else(|e| e.to_string(), |n| m.path_of_node(n).to_string());
        assert!(got.contains(want), "{louder}: {got}");
        // The generated Python takes the same.
        let script = r#"print(attempt(lambda: type(
    sat.CmdKind.decode(bytes([1]))).__name__))
"#;
        let want = if louder { "Louder" } else { "error Ambiguous" };
        if let Some(got) = in_python(&d, "derived-match:most-derived", script) {
            assert_eq!(got, [want], "{louder}");
        }
        let m = generated(&d, "derived-match:most-derived");
        let code = c::emit(&m, "t", None).unwrap();
        assert!(code.contains("XTCE_PK_AMBIGUOUS"), "{code}");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
    }
}

/// A mission whose container Main includes abstract Abs, which holds X,
/// then T. CB, holding B then C, derives from Abs where X is at least 1;
/// CA, holding A, where X is 1, so that a packet whose X is 1 has both,
/// A laid over B (contradictory 22).
///
/// # Returns
///
/// The document.
fn overlay_doc() -> String {
    let derived = |name: &str, ps: &[&str], crit: &str| {
        let entries: String = ps
            .iter()
            .map(|p| format!(r#"<ParameterRefEntry parameterRef="{p}"/>"#))
            .collect();
        format!(
            r#"<SequenceContainer name="{name}"><EntryList>{entries}
            </EntryList><BaseContainer containerRef="Abs">
            <RestrictionCriteria>{crit}</RestrictionCriteria>
            </BaseContainer></SequenceContainer>"#
        )
    };
    let params: String = ["X", "A", "B", "C", "T"]
        .iter()
        .map(|p| format!(r#"<Parameter name="{p}" parameterTypeRef="U8"/>"#))
        .collect();
    mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet>{params}</ParameterSet>
            <ContainerSet><SequenceContainer name="Main"><EntryList>
            <ContainerRefEntry containerRef="Abs"/>
            <ParameterRefEntry parameterRef="T"/></EntryList>
            </SequenceContainer><SequenceContainer name="Abs"
            abstract="true"><EntryList><ParameterRefEntry
            parameterRef="X"/></EntryList></SequenceContainer>
            {}{}</ContainerSet>"#,
            u(8),
            derived(
                "CB",
                &["B", "C"],
                r#"<Comparison parameterRef="X" value="1"
                comparisonOperator="&gt;="/>"#
            ),
            derived(
                "CA",
                &["A"],
                r#"<Comparison parameterRef="X" value="1"/>"#
            ),
        ),
        "",
    )
}

#[test]
fn dynamic_container_matching_lays_every_match_over_the_others_on_request() {
    // Every derived container whose criteria hold, each from where the
    // first starts, laid over one another, the packet going on after the
    // furthest; none, and Abs alone (contradictory 22; Green Book
    // 4.3.4.8.5.2 and 5.5).
    let doc = overlay_doc();
    let got = refused(&doc, "");
    assert!(
        got.contains("its other resolutions, first, overlay"),
        "{got}"
    );
    let m = runtime(&doc, "dynamic-match:overlay");
    let node = m.container(m.top(), "/Sat/Main").unwrap();
    let slot = |p: &str| m.parameter(m.top(), &format!("/Sat/{p}")).unwrap();
    for (data, want) in [
        // X is 1: CB and CA, A laid over B, then C, then T.
        ("010709ee", "1 7 7 9 238"),
        // X is 2: CB alone.
        ("02080911", "2 - 8 9 17"),
        // X is 0: Abs alone.
        ("0011", "0 - - - 17"),
    ] {
        let bytes = unhex(data);
        let mut scratch = m.scratch();
        m.unpack(node, &bytes, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = ["X", "A", "B", "C", "T"]
            .iter()
            .map(|p| match store.get(slot(p)) {
                Some(Datum::Int(v)) => v.to_string(),
                _ => "-".into(),
            })
            .collect();
        assert_eq!(got.join(" "), want, "{data}");
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
        assert_eq!(m.pack(node, &store, &mut out).unwrap(), &bytes[..]);
    }
    // A and B laid over one another must agree.
    let mut scratch = m.scratch();
    m.unpack(node, &unhex("010709ee"), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    store.set(slot("A"), Datum::Int(8)).unwrap();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    let e = m.pack(node, &store, &mut out).unwrap_err().to_string();
    assert!(e.contains("lays over one another"), "{e}");
    // The generated Python decodes and encodes the same.
    let script = r#"
for h in ["010709ee", "02080911", "0011"]:
    p = sat.Main.decode(bytes.fromhex(h))
    print(p.x, p.a, p.b, p.c, p.t, p.to_bytes().hex())
try:
    sat.Main(x=1, a=8, b=7, c=9, t=1).to_bytes()
except pk.PacketError as e:
    print(e.kind)
"#;
    if let Some(got) = in_python(&doc, "dynamic-match:overlay", script) {
        assert_eq!(
            got,
            [
                "1 7 7 9 238 010709ee",
                "2 None 8 9 17 02080911",
                "0 None None None 17 0011",
                "BadOverlay",
            ]
        );
    }
    // The generated C compiles without warnings.
    if have_cc() {
        let m = generated(&doc, "dynamic-match:overlay");
        let code = c::emit(&m, "test.xtce", None).unwrap();
        assert!(code.contains("xtce_pk_write_overlay_close"), "{code}");
        assert_compiles(&code, &["c", "c++"]);
    }
    // CA holding C, which CB holds too, after B: where both hold, the
    // two values of C must agree.
    let twin = doc.replace(
        r#"<ParameterRefEntry parameterRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="C"/>"#,
    );
    assert_ne!(twin, doc);
    let m = runtime(&twin, "dynamic-match:overlay");
    let node = m.container(m.top(), "/Sat/Main").unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, &unhex("010707ee"), &mut scratch).unwrap();
    let e = m
        .unpack(node, &unhex("010709ee"), &mut scratch)
        .unwrap_err();
    let got = m.describe(&e);
    assert!(got.contains("dynamic-match:overlay"), "{got}");
    // With nothing after Abs, the packet still ends where CB, the
    // furthest, does, though CA is laid last.
    let last = doc.replace(
        r#"<ParameterRefEntry parameterRef="T"/></EntryList>"#,
        "</EntryList>",
    );
    assert_ne!(last, doc);
    let m = runtime(&last, "dynamic-match:overlay");
    let node = m.container(m.top(), "/Sat/Main").unwrap();
    let mut scratch = m.scratch();
    m.unpack(node, &unhex("010709"), &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
    assert_eq!(m.pack(node, &store, &mut out).unwrap(), unhex("010709"));
    // A located from CA's start, after X, where B is: the arms start
    // where the group does, so that it lies over no bit placed before
    // the group.
    let located = doc.replace(
        r#"<ParameterRefEntry parameterRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="A"><LocationInContainerInBits
        referenceLocation="containerStart"><FixedValue>8</FixedValue>
        </LocationInContainerInBits></ParameterRefEntry>"#,
    );
    assert_ne!(located, doc);
    generated(&located, "dynamic-match:overlay,overlap:reject");
    // A container derived from one derived from Abs, and an abstract one
    // derived from Abs, which the Element Description doesn't speak of.
    let deeper = |base: &str, abs: &str| {
        overlay_doc().replace(
            "</ContainerSet>",
            &format!(
                r#"<SequenceContainer name="CC" abstract="{abs}">
                <EntryList/><BaseContainer containerRef="{base}"/>
                </SequenceContainer></ContainerSet>"#
            ),
        )
    };
    let got = refused(&deeper("CB", "false"), "dynamic-match:overlay");
    assert!(got.contains("CB, derived from abstract"), "{got}");
    assert!(got.contains("dynamic-match:overlay includes"), "{got}");
    let got = refused(&deeper("Abs", "true"), "dynamic-match:overlay");
    assert!(got.contains("CC, derived from abstract"), "{got}");
}

/// P holds C, an 8-bit integer calibrated as half its raw value, then F,
/// a float on an 8-bit signed integer encoding.
///
/// # Arguments
///
/// * `signed` - C's type's signed attribute.
///
/// # Returns
///
/// The document.
fn rounded_doc(signed: &str) -> String {
    container(
        &format!(
            r#"<IntegerParameterType name="CT" signed="{signed}" sizeInBits="8">
                <IntegerDataEncoding sizeInBits="8" encoding="twosComplement">
                <DefaultCalibrator><PolynomialCalibrator><Term coefficient="0.5"
                exponent="1"/></PolynomialCalibrator></DefaultCalibrator>
                </IntegerDataEncoding></IntegerParameterType><FloatParameterType
                name="FT"><IntegerDataEncoding sizeInBits="8"
                encoding="twosComplement"/></FloatParameterType>"#
        ),
        r#"<Parameter name="C" parameterTypeRef="CT"/><Parameter name="F"
            parameterTypeRef="FT"/>"#,
        r#"<ParameterRefEntry parameterRef="C"/><ParameterRefEntry
            parameterRef="F"/>"#,
        "",
    )
}

#[test]
fn rounding() {
    // As Yamcs does: a calibrated value half up (Math.round), a float into
    // an integer encoding without a calibrator towards zero; or half away
    // from zero, half to even or towards zero everywhere. Raw 5 is 2.5, fb
    // -2.5, ff -0.5.
    let script = r#"for raw in (0x05, 0xFB, 0xFF):
    print(sat.P.decode(bytes([raw, 0])).c)
for f in (2.5, -2.5):
    print(sat.P(c=3, f=f).to_bytes().hex())
"#;
    // A calibrated value of an unsigned type that rounds below 0, raw f9,
    // -3.5: out of range under every reading, half up too, never 0.
    let unsigned = "print(attempt(lambda: sat.P.decode(bytes([0xF9, 0])).c))\n";
    // C is packed from its engineering value, which needs its calibrator
    // inverted (undefined 158).
    for (flags, want, negative) in [
        (
            "calibrator-inverse:invert",
            ["3", "-2", "0", "0602", "06fe"],
            "error OutOfRange",
        ),
        (
            "calibrated-rounding:half-away,calibrator-inverse:invert",
            ["3", "-3", "-1", "0603", "06fd"],
            "error OutOfRange",
        ),
        (
            "calibrated-rounding:half-even,calibrator-inverse:invert",
            ["2", "-2", "0", "0602", "06fe"],
            "error OutOfRange",
        ),
        (
            "calibrated-rounding:toward-zero,calibrator-inverse:invert",
            ["2", "-2", "0", "0602", "06fe"],
            "error OutOfRange",
        ),
    ] {
        if let Some(got) = in_python(&rounded_doc("true"), flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        if let Some(got) = in_python(&rounded_doc("false"), flags, unsigned) {
            assert_eq!(got, [negative], "{flags}: unsigned");
        }
    }
}

#[test]
fn python_refuses_a_value_its_type_does_not_hold() {
    // C is unsigned: -1 would be raw fe, which decodes to -1, out of
    // range, under every reading. Its smallest and largest values are written.
    let script = r#"for c in (-1, 0, 255, 256):
    print(attempt(lambda: sat.P(c=c, f=0).to_bytes().hex()))
"#;
    // C is packed from its engineering value, which needs its calibrator
    // inverted (undefined 158).
    for flags in [
        "calibrated-rounding:half-up,calibrator-inverse:invert",
        "calibrated-rounding:half-away,calibrator-inverse:invert",
        "calibrated-rounding:half-even,calibrator-inverse:invert",
        "calibrated-rounding:toward-zero,calibrator-inverse:invert",
    ] {
        if let Some(got) = in_python(&rounded_doc("false"), flags, script) {
            assert_eq!(
                got,
                [
                    "error OutOfRange",
                    "0000",
                    "error OutOfRange",
                    "error \
                  OutOfRange"
                ],
                "{flags}"
            );
        }
    }
}

#[test]
fn rounding_in_rust_and_c() {
    // The generated Rust and C pass the chosen rounding to their runtimes.
    let doc = rounded_doc("true");
    let all = ["HalfAway", "HalfUp", "Trunc", "HalfEven"];
    for (flags, rs_names, c_names) in [
        ("", &["HalfUp", "Trunc"][..], &["HALF_UP", "TRUNC"][..]),
        (
            "calibrated-rounding:half-away",
            &["HalfAway"][..],
            &["HALF_AWAY"][..],
        ),
        (
            "calibrated-rounding:half-even",
            &["HalfEven"][..],
            &["HALF_EVEN"][..],
        ),
        (
            "calibrated-rounding:toward-zero",
            &["Trunc"][..],
            &["TRUNC"][..],
        ),
    ] {
        let m = generated(&doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        for name in rs_names {
            assert!(rs.contains(&format!("pk::Rounding::{name})")), "{name}");
        }
        for name in c_names {
            assert!(cs.contains(&format!("XTCE_PK_ROUND_{name},")), "{name}");
        }
        for name in all.iter().filter(|n| !rs_names.contains(n)) {
            assert!(!rs.contains(&format!("pk::Rounding::{name})")), "{name}");
        }
        // And the C compiles.
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

/// A container P of R, an 8-bit integer whose ValidRange is 0 to 10, and
/// E, an 8-bit enumeration that lists only 1, as A.
///
/// # Returns
///
/// The document.
fn checked_doc() -> String {
    container(
        r#"<IntegerParameterType name="RT" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>
            <ValidRange minInclusive="0" maxInclusive="10"/>
            </IntegerParameterType><EnumeratedParameterType name="ET">
            <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
            <Enumeration value="1" label="A"/></EnumerationList>
            </EnumeratedParameterType>"#,
        r#"<Parameter name="R" parameterTypeRef="RT"/><Parameter name="E"
            parameterTypeRef="ET"/>"#,
        r#"<ParameterRefEntry parameterRef="R"/><ParameterRefEntry
            parameterRef="E"/>"#,
        "",
    )
}

#[test]
fn valid_range_and_unlisted_enum() {
    // Decoding refuses a value outside its ValidRange and an enumerated
    // value no label lists, unless told to accept them; encoding always
    // refuses the first, and the second unless told to accept it.
    let doc = checked_doc();
    let script = r#"for h in ("0501", "0b01", "0502"):
    print(attempt(lambda: [int(x) for x in vals(sat.P.decode(
        bytes.fromhex(h)))]))
print(attempt(lambda: sat.P(r_=11, e=sat.ET.A).to_bytes().hex()))
print(attempt(lambda: sat.P(r_=5, e=pk.enum_value(sat.ET, 2)).to_bytes().hex()))
"#;
    let range = "error OutOfRange";
    let label = "error InvalidValue";
    for (flags, decoded, encoded) in [
        ("", [range, label], label),
        ("valid-range:accept", ["[11, 1]", label], label),
        ("unlisted-enum:accept", [range, "[5, 2]"], "0502"),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            let want = ["[5, 1]", decoded[0], decoded[1], range, encoded];
            assert_eq!(got, want, "{flags}");
        }
        let m = runtime(&doc, flags);
        let ps = ["/Sat/R".to_string(), "/Sat/E".to_string()];
        let show = |h: &str| unpacked(&m, "/Sat/P", &unhex(h), &ps, debug);
        assert!(show("0501").is_ok(), "{flags}");
        for (h, want) in [("0b01", decoded[0]), ("0502", decoded[1])] {
            match show(h) {
                Ok(_) => assert!(!want.starts_with("error"), "{flags} {h}"),
                Err(e) => {
                    let m = if want == range {
                        "outside its valid range"
                    } else {
                        "not a value of its encoding"
                    };
                    assert!(e.contains(m), "{flags} {h}: {e}");
                }
            }
        }
        // The generated Rust and C check as the resolutions say, and the C
        // compiles.
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let labels = !flags.starts_with("unlisted-enum");
        assert_eq!(rs.contains("label().is_none()"), labels, "{flags}");
        assert_eq!(cs.contains("_label(") && cs.contains("== NULL)"), labels);
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

#[test]
fn a_fixed_size_must_be_whole() {
    // Blob's size in bits is 4 * Len, 12 for Len fixed at 3: not whole
    // bytes.
    let text = assigned_with(
        r#"<LinearAdjustment slope="8"/>"#,
        r#"<LinearAdjustment slope="4"/>"#,
    );
    // Under binary-partial:right-aligned, which the tests' readings
    // give, its 12 bits are taken (undefined 5).
    let e =
        invalid_under(&text, "included-assignment:fixed,binary-partial:reject");
    assert!(
        e.contains("Len, fixed by Len = 3, gives the size or count of Blob"),
        "{e}"
    );
    assert!(e.contains("isn't a whole"), "{e}");
}

/// Reads tests/mission/demo-assigned.xtce, changing its text.
///
/// # Arguments
///
/// * `from` - Text in it, which must be there.
/// * `to`   - What replaces it.
///
/// # Returns
///
/// The changed document.
fn assigned_with(from: &str, to: &str) -> String {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../tests/mission/demo-assigned.xtce"
    ))
    .unwrap();
    assert!(text.contains(from), "{from}");
    text.replace(from, to)
}

#[test]
fn a_fixed_size_must_not_be_negative() {
    // Values' last index is Len - 5, so its count is Len - 4, -1 for Len
    // fixed at 3.
    let text = assigned_with(
        r#"<LinearAdjustment intercept="-1"/>"#,
        r#"<LinearAdjustment intercept="-5"/>"#,
    );
    let e = invalid_under(&text, "included-assignment:fixed");
    assert!(
        e.contains("Len, fixed by Len = 3, gives the size or count of Values"),
        "{e}"
    );
    assert!(e.contains("-1 isn't a whole, non-negative number"), "{e}");
}

#[test]
fn a_fixed_size_must_not_pass_the_largest() {
    // Blob, made a string of at most 2 bytes, takes Len bytes, 3 for Len
    // fixed at 3.
    let text = assigned_with(
        r#"<BinaryArgumentType name="BlobType">
        <BinaryDataEncoding>
          <SizeInBits>
            <DynamicValue>
              <ArgumentInstanceRef argumentRef="Len"/>
              <LinearAdjustment slope="8"/>
            </DynamicValue>
          </SizeInBits>
        </BinaryDataEncoding>
      </BinaryArgumentType>"#,
        r#"<StringArgumentType name="BlobType">
        <StringDataEncoding>
          <Variable maxSizeInBits="16">
            <DynamicValue>
              <ArgumentInstanceRef argumentRef="Len"/>
              <LinearAdjustment slope="8"/>
            </DynamicValue>
            <TerminationChar>00</TerminationChar>
          </Variable>
        </StringDataEncoding>
      </StringArgumentType>"#,
    );
    let e = invalid_under(&text, "included-assignment:fixed");
    assert!(
        e.contains("Len, fixed by Len = 3, gives the size or count of Blob"),
        "{e}"
    );
    assert!(e.contains("3 is more than its largest, 2"), "{e}");
}

/// Builds a document whose one parameter, X, is calibrated as given.
///
/// # Arguments
///
/// * `calibrator` - The DefaultCalibrator's content.
///
/// # Returns
///
/// The document.
fn calibrated_doc(calibrator: &str) -> String {
    container(
        &format!(
            r#"<FloatParameterType name="XT"><IntegerDataEncoding
            sizeInBits="8"><DefaultCalibrator>{calibrator}</DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>"#
        ),
        r#"<Parameter name="X" parameterTypeRef="XT"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    )
}

#[test]
fn calibration_precision() {
    // Under calibration-precision:reject an elementary function, or a
    // polynomial term that needs a power, is rejected; a straight line is
    // not. By default every language calls the runtime's libm functions;
    // under correctly-rounded, the ones that are there only with its
    // coremath-c feature.
    let sin = r#"<MathOperationCalibrator><ThisParameterOperand/>
        <Operator>sin</Operator></MathOperationCalibrator>"#;
    let square = r#"<PolynomialCalibrator><Term coefficient="2"
        exponent="2"/></PolynomialCalibrator>"#;
    let line = r#"<PolynomialCalibrator><Term coefficient="3" exponent="0"/>
        <Term coefficient="2" exponent="1"/></PolynomialCalibrator>"#;
    let abs = r#"<MathOperationCalibrator><ThisParameterOperand/>
        <Operator>abs</Operator></MathOperationCalibrator>"#;
    let cr = "calibration-precision:correctly-rounded";
    for (cal, what, rust, c, py) in [
        (
            sin,
            "operator 'sin'",
            "pk::correctly_rounded(",
            "xtce_pk_correctly_rounded(",
            "pk.correctly_rounded_op(",
        ),
        (
            square,
            "exponent 2",
            "pk::correctly_rounded_polynomial(",
            "xtce_pk_correctly_rounded_polynomial(",
            "pk.correctly_rounded_polynomial(",
        ),
    ] {
        let doc = calibrated_doc(cal);
        let why = refused(&doc, "calibration-precision:reject");
        assert!(why.contains(what), "{why}");
        assert!(why.contains("calibration-precision:reject"), "{why}");
        for (flags, chosen) in [("", false), (cr, true)] {
            let g = generated(&doc, flags);
            let rs = rust::emit(&g, "test.xtce", true);
            let cs = c::emit(&g, "test.xtce", None).unwrap();
            let ps = python::emit(&g, "test.xtce").unwrap();
            assert_eq!(rs.contains(rust), chosen, "{flags} {rust}");
            assert_eq!(cs.contains(c), chosen, "{flags} {c}");
            assert_eq!(ps.contains(py), chosen, "{flags} {py}");
            let req = "pk.require_correctly_rounded()";
            assert_eq!(ps.contains(req), chosen, "{flags}");
            if support::have_cc() {
                support::assert_compiles(&cs, &["c", "c++"]);
            }
        }
    }
    for cal in [line, abs] {
        let doc = calibrated_doc(cal);
        for flags in ["calibration-precision:reject", cr] {
            let g = generated(&doc, flags);
            let rs = rust::emit(&g, "test.xtce", true);
            assert!(!rs.contains("correctly_rounded"), "{flags} {cal}");
        }
    }
}

#[test]
fn modulo_sign() {
    // Contradictory 30: % floored takes the divisor's sign, truncated, as
    // C's fmod, the dividend's: raw 7 % -3 is -2 floored and 1 truncated.
    // Under reject, an unsigned raw value and a negative divisor differ.
    let cal = r#"<MathOperationCalibrator><ThisParameterOperand/>
        <ValueOperand>-3</ValueOperand><Operator>%</Operator>
        </MathOperationCalibrator>"#;
    let doc = calibrated_doc(cal);
    let why = refused(&doc, "modulo-sign:reject");
    assert!(why.contains("(contradictory 30)"), "{why}");
    assert!(why.contains("modulo-sign:reject rejects it"), "{why}");
    assert_default_rejects(&doc, "modulo-sign");
    for (flags, want, rs, cs) in [
        (
            "modulo-sign:floored",
            "-2",
            "MathOperator::Mod",
            "XTCE_PK_OP_MOD",
        ),
        (
            "modulo-sign:truncated",
            "1",
            "MathOperator::Rem",
            "XTCE_PK_OP_REM",
        ),
    ] {
        let script = "print(int(sat.P.decode(bytes([7])).x))\n";
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, [want], "{flags}");
        }
        let g = generated(&doc, flags);
        assert!(rust::emit(&g, "test.xtce", true).contains(rs), "{flags}");
        let code = c::emit(&g, "test.xtce", None).unwrap();
        assert!(code.contains(cs), "{flags}");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
        let m = runtime(&doc, flags);
        let x = ["/Sat/X".to_string()];
        let got = unpacked(&m, "/Sat/P", &[7], &x, debug).unwrap();
        assert_eq!(got, [format!("Float({want}.0)")], "{flags}");
    }
}

#[test]
fn complement() {
    // Contradictory 30: ~ is a "Bitwise not operation" whose result "can
    // only be 0 or 1". bitwise gives the 64-bit complement, logical 1 for
    // 0 and 0 otherwise: raw 0 is -1 or 1, raw 5 is -6 or 0.
    let cal = r#"<MathOperationCalibrator><ThisParameterOperand/>
        <Operator>~</Operator></MathOperationCalibrator>"#;
    let doc = calibrated_doc(cal);
    let why = refused(&doc, "complement:reject");
    assert!(why.contains("(contradictory 30)"), "{why}");
    assert!(why.contains("complement:reject rejects it"), "{why}");
    assert_default_rejects(&doc, "complement");
    for (flags, want, rs, cs) in [
        (
            "complement:bitwise",
            ["-1", "-6"],
            "MathOperator::BitNot",
            "XTCE_PK_OP_BIT_NOT",
        ),
        (
            "complement:logical",
            ["1", "0"],
            "MathOperator::Not",
            "XTCE_PK_OP_NOT,",
        ),
    ] {
        let script = "for r in (0, 5):\n    \
                      print(int(sat.P.decode(bytes([r])).x))\n";
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let g = generated(&doc, flags);
        assert!(rust::emit(&g, "test.xtce", true).contains(rs), "{flags}");
        let code = c::emit(&g, "test.xtce", None).unwrap();
        assert!(code.contains(cs), "{flags}");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
        let m = runtime(&doc, flags);
        let x = ["/Sat/X".to_string()];
        for (raw, want) in [0u8, 5].into_iter().zip(want) {
            let got = unpacked(&m, "/Sat/P", &[raw], &x, debug).unwrap();
            assert_eq!(got, [format!("Float({want}.0)")], "{flags}");
        }
    }
}

#[test]
fn bitwise_signed() {
    // Undefined 47: the schema says to use the bitwise operators only on
    // unsigned operands. twos-complement takes them as 64-bit two's
    // complement integers: raw 55 & -16 is 48. reject refuses a bitwise
    // operator an operand of which may be negative, and leaves one whose
    // operands are at least zero alone.
    let negative = r#"<MathOperationCalibrator><ThisParameterOperand/>
        <ValueOperand>-16</ValueOperand><Operator>&amp;</Operator>
        </MathOperationCalibrator>"#;
    let doc = calibrated_doc(negative);
    let why = refused(&doc, "bitwise-signed:reject");
    assert!(why.contains("(undefined 47)"), "{why}");
    assert!(why.contains("operator & with an operand"), "{why}");
    assert!(why.contains("bitwise-signed:reject rejects it"), "{why}");
    assert_default_rejects(&doc, "bitwise-signed");
    let unsigned = negative.replace("-16", "240");
    let ok = calibrated_doc(&unsigned);
    for flags in ["bitwise-signed:reject", "bitwise-signed:twos-complement"] {
        let m = runtime(&ok, flags);
        let x = ["/Sat/X".to_string()];
        let got = unpacked(&m, "/Sat/P", &[55], &x, debug).unwrap();
        assert_eq!(got, ["Float(48.0)"], "{flags}");
    }
    for flags in ["bitwise-signed:twos-complement", "bitwise-signed:tcsxtce-0"]
    {
        let script = "print(int(sat.P.decode(bytes([55])).x))\n";
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["48"], "{flags}");
        }
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("MathOperator::BitAnd"), "{flags}");
        let code = c::emit(&g, "test.xtce", None).unwrap();
        assert!(code.contains("XTCE_PK_OP_BIT_AND"), "{flags}");
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
        let m = runtime(&doc, flags);
        let x = ["/Sat/X".to_string()];
        let got = unpacked(&m, "/Sat/P", &[55], &x, debug).unwrap();
        assert_eq!(got, ["Float(48.0)"], "{flags}");
    }
}

/// Builds a document whose FixedFrameStream S carries container F, with
/// a SyncPattern.
///
/// # Arguments
///
/// * `pattern` - The SyncPattern's attributes.
///
/// # Returns
///
/// The document.
fn sync_doc(pattern: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet><Parameter name="A" parameterTypeRef="U8"/>
            </ParameterSet><ContainerSet><SequenceContainer name="F">
            <EntryList><ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer></ContainerSet><StreamSet>
            <FixedFrameStream name="S" frameLengthInBits="64">
            <ContainerRef containerRef="F"/><SyncStrategy>
            <SyncPattern {pattern}/></SyncStrategy></FixedFrameStream>
            </StreamSet>"#,
            u(8)
        ),
        "",
    )
}

#[test]
fn sync_pattern_length() {
    // Contradictory 43: 1ACFFC1D with a patternLengthInBits of 8. Refused
    // by default; truncate-left, as the schema says, keeps 1D in the
    // generated Rust, C and Python and in the run-time codec.
    let doc = sync_doc(r#"pattern="1ACFFC1D" patternLengthInBits="8""#);
    let why = refused(&doc, "sync-pattern-length:reject");
    assert!(why.contains("(contradictory 43)"), "{why}");
    assert_default_rejects(&doc, "sync-pattern-length");
    for flags in [
        "sync-pattern-length:truncate-left",
        "sync-pattern-length:tcsxtce-0",
    ] {
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("pattern_bits: 8,"), "{flags}");
        assert!(!rs.to_lowercase().contains("0x1a"), "{flags}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let low = cs.to_lowercase();
        assert!(low.contains("_pattern[1] = {0x1d}"), "{flags}\n{cs}");
        if have_cc() {
            assert_compiles(&cs, &["c", "c++"]);
        }
        let ps = python::emit(&g, "test.xtce").unwrap();
        assert!(
            ps.contains("super().__init__(64, 0x1d, 0xff, 8,"),
            "{flags}"
        );
        runtime(&doc, flags);
    }
}

/// A container P of an aggregate H, whose member Len starts at 2, and
/// binary data D, whose size in bytes Len gives, starting with a longer
/// value: Len is read through a member, so it stays a field rather than
/// one encoding computes from D's length.
///
/// # Returns
///
/// The document.
fn initial_size_doc() -> String {
    container(
        &(u(8)
            + r#"<AggregateParameterType name="HT"><MemberList>
                 <Member name="Len" typeRef="U8"/></MemberList>
                 </AggregateParameterType>
                 <BinaryParameterType name="T"><BinaryDataEncoding>
                 <SizeInBits><DynamicValue><ParameterInstanceRef
                 parameterRef="H.Len"/><LinearAdjustment slope="8"/>
                 </DynamicValue></SizeInBits></BinaryDataEncoding>
                 </BinaryParameterType>"#),
        r#"<Parameter name="H" parameterTypeRef="HT"
             initialValue='{"Len": 2}'/>
           <Parameter name="D" parameterTypeRef="T" initialValue="ABCDEF"/>"#,
        r#"<ParameterRefEntry parameterRef="H"/>
           <ParameterRefEntry parameterRef="D"/>"#,
        "",
    )
}

/// A container P of a count N, starting at 2, and X, starting at 7,
/// repeated as many times as a Count gives.
///
/// # Arguments
///
/// * `count` - The Count's content.
///
/// # Returns
///
/// The document.
fn repeat_initial_doc(count: &str) -> String {
    container(
        &u(8),
        r#"<Parameter name="N" parameterTypeRef="U8" initialValue="2"/>
           <Parameter name="X" parameterTypeRef="U8" initialValue="7"/>"#,
        &format!(
            r#"<ParameterRefEntry parameterRef="N"/><ParameterRefEntry
                parameterRef="X"><RepeatEntry><Count>{count}</Count>
                </RepeatEntry></ParameterRefEntry>"#
        ),
        "",
    )
}

/// A container P of a count N, starting at 2, and elements from index 1
/// of X, an array of 4 8-bit elements.
///
/// # Arguments
///
/// * `x_init` - X's attributes after its type, such as its initialValue.
/// * `last`   - The content of the entry's EndingIndex.
///
/// # Returns
///
/// The document.
fn subset_initial_doc(x_init: &str, last: &str) -> String {
    container(
        &(u(8)
            + r#"<ArrayParameterType name="A" arrayTypeRef="U8">
                 <DimensionList><Dimension><StartingIndex><FixedValue>0
                 </FixedValue></StartingIndex><EndingIndex><FixedValue>3
                 </FixedValue></EndingIndex></Dimension></DimensionList>
                 </ArrayParameterType>"#),
        &format!(
            r#"<Parameter name="N" parameterTypeRef="U8" initialValue="2"/>
               <Parameter name="X" parameterTypeRef="A"{x_init}/>"#
        ),
        &format!(
            r#"<ParameterRefEntry parameterRef="N"/>
               <ArrayParameterRefEntry parameterRef="X"><DimensionList>
               <Dimension><StartingIndex><FixedValue>1</FixedValue>
               </StartingIndex><EndingIndex>{last}</EndingIndex>
               </Dimension></DimensionList></ArrayParameterRefEntry>"#
        ),
        "",
    )
}

#[test]
fn subset_initial() {
    // XTCE doesn't say which elements an entry holding part of an array
    // starts with (undefined 66). The generated C wrote all of the
    // initialValue's elements into the part's smaller storage before it
    // was refused.
    let two = "<FixedValue>2</FixedValue>";
    let from_n = r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>
        </DynamicValue>"#;
    let init = r#" initialValue="[1, 2, 3, 4]""#;
    let doc = subset_initial_doc(init, two);
    for flags in ["", "repeat-initial:each"] {
        let got = refused(&doc, flags);
        assert!(got.contains("undefined 66"), "{flags}: {got}");
        assert!(
            got.contains("subset-initial:reject rejects it"),
            "{flags}: {got}"
        );
        assert!(got.contains("other resolution, indices"), "{got}");
    }
    // The run-time codec refuses it too.
    let o = options("");
    let r = Resolutions::parse(o.resolve).unwrap();
    match dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r) {
        Err(e) => assert!(
            e.render(Spelling::CommandLine).contains("undefined 66"),
            "{e}"
        ),
        Ok(_) => panic!("the run-time codec read it"),
    }
    // With indices, the part starts with elements 1 and 2, [2, 3], in
    // two elements' storage; with a size from N, N's initial value 2.
    let dynamic = subset_initial_doc(init, from_n);
    for (doc, flags, len) in [
        (&doc, "subset-initial:indices", None),
        (
            &dynamic,
            "subset-initial:indices,initial-array-count:current",
            Some("p->x.len = 2;"),
        ),
    ] {
        let m = generated(doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        assert!(rs.contains("x: vec![2, 3]"), "{flags}: {rs}");
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        assert!(cs.contains("p->x.data[0] = UINT64_C(2);"), "{flags}: {cs}");
        assert!(cs.contains("p->x.data[1] = UINT64_C(3);"), "{flags}: {cs}");
        assert!(!cs.contains("p->x.data[2] ="), "{flags}: {cs}");
        if let Some(len) = len {
            assert!(cs.contains(len), "{flags}: {cs}");
        }
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
        if let Some(got) = in_python(doc, flags, "print(sat.P().x)\n") {
            assert_eq!(got, ["[2, 3]"], "{flags}");
        }
        // The run-time codec's part starts the same.
        let rm = runtime(doc, flags);
        let store = rm.store();
        let p = rm.container(rm.top(), "/Sat/P").unwrap();
        for (i, want) in [(1, "Int(2)"), (2, "Int(3)")] {
            let e = rm.entry(p, &format!("X[{i}]")).unwrap();
            let got = store.get(e).map(|v| debug(&v));
            assert_eq!(got.as_deref(), Some(want), "{flags}: X[{i}]");
        }
    }
    // Without an initialValue, the part generates as before: two
    // elements, which start unset.
    let doc = subset_initial_doc("", two);
    let m = generated(&doc, "");
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("pub x: Vec<u8>,"), "{rs}");
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    assert!(cs.contains("uint8_t data[2];"), "{cs}");
    assert!(!cs.contains("p->x.data[0] ="), "{cs}");
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
    let script = "print(sat.P.decode(bytes([2, 5, 6])).x)\n";
    if let Some(got) = in_python(&doc, "", script) {
        assert_eq!(got, ["[5, 6]"]);
    }
}

#[test]
fn repeat_initial() {
    // XTCE doesn't say what the copies of a repeated parameter with an
    // initialValue start with (undefined 64). Every language crashed on
    // it before it was refused.
    let fixed = repeat_initial_doc("<FixedValue>3</FixedValue>");
    let dynamic = repeat_initial_doc(
        r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>
           </DynamicValue>"#,
    );
    for doc in [&fixed, &dynamic] {
        let got = refused(doc, "");
        assert!(got.contains("repeat-initial:reject rejects it"), "{got}");
        assert!(got.contains("other resolution, each"), "{got}");
    }
    // With each and a count from N, the count is refused as
    // initial-array-count:reject says, or is N's initial value under its
    // current.
    let got = refused(&dynamic, "repeat-initial:each");
    assert!(
        got.contains("initial-array-count:reject rejects it"),
        "{got}"
    );
    for (doc, flags, rust_x, c_len, py_x, n) in [
        (
            &fixed,
            "repeat-initial:each",
            "vec![7, 7, 7]",
            None,
            "[7, 7, 7]",
            3,
        ),
        (
            &dynamic,
            "repeat-initial:each,initial-array-count:current",
            "vec![7, 7]",
            Some("p->x.len = 2;"),
            "[7, 7]",
            2,
        ),
    ] {
        let m = generated(doc, flags);
        let rs = rust::emit(&m, "test.xtce", true);
        assert!(rs.contains(&format!("x: {rust_x}")), "{flags}: {rs}");
        let cs = c::emit(&m, "test.xtce", None).unwrap();
        for i in 0..n {
            let set = format!("p->x.data[{i}] = UINT64_C(7);");
            assert!(cs.contains(&set), "{flags}: {cs}");
        }
        assert!(!cs.contains(&format!("p->x.data[{n}]")), "{flags}: {cs}");
        if let Some(len) = c_len {
            assert!(cs.contains(len), "{flags}: {cs}");
        }
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
        if let Some(got) = in_python(doc, flags, "print(sat.P().x)\n") {
            assert_eq!(got, [py_x], "{flags}");
        }
        // The run-time codec's copies of X start the same.
        let rm = runtime(doc, flags);
        let store = rm.store();
        let p = rm.container(rm.top(), "/Sat/P").unwrap();
        for i in 0..n {
            let e = rm.entry(p, &format!("X[{i}]")).unwrap();
            let got = store.get(e).map(|v| debug(&v));
            assert_eq!(got.as_deref(), Some("Int(7)"), "{flags}: X[{i}]");
        }
    }
}

#[test]
fn initial_binary_size() {
    // XTCE doesn't say what size a binary initialValue is fitted to when
    // another value gives it (incomplete 1).
    let doc = initial_size_doc();
    let got = refused(&doc, "");
    assert!(
        got.contains("initial-binary-size:reject rejects it"),
        "{got}"
    );
    // With current, fitted to Len's initial value: its last 2 bytes.
    let m = generated(&doc, "initial-binary-size:current");
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("[0xcd, 0xef]"), "the Rust starts D with cd ef");
    assert!(!rs.contains("0xab, 0xcd, 0xef"), "the Rust keeps D whole");
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    // The C sets the length of binary data whose size varies, too.
    assert!(cs.contains("p->d.len = 2;"), "{cs}");
    assert!(
        cs.contains(r#"memcpy(p->d.data, "\xcd""\xef""", 2);"#),
        "{cs}"
    );
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
    let script = "print(sat.P().d.hex())\n";
    let flags = "initial-binary-size:current";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["cdef"]);
    }
    // The run-time codec's D starts the same.
    let rm = runtime(&doc, flags);
    let store = rm.store();
    let d = store.get(rm.parameter(rm.top(), "/Sat/D").unwrap());
    assert_eq!(
        d.map(|x| debug(&x)),
        Some(debug(&Datum::Binary(b"\xcd\xef")))
    );
}

#[test]
fn restriction_pattern_search_in_generated_code() {
    // Under search, a part of the string matching is enough: "xAB1y"
    // passes and "ab1" doesn't, in generated Python, and the C compiles.
    let text = container(
        r#"<StringParameterType name="T" restrictionPattern="[A-Z]{2}\d">
           <StringDataEncoding><Variable maxSizeInBits="64"><LeadingSize
           sizeInBitsOfSizeTag="8"/></Variable></StringDataEncoding>
           </StringParameterType>"#,
        r#"<Parameter name="S" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    );
    let flags = "restriction-pattern:search";
    let script = r#"print(sat.P(s="xAB1y").to_bytes().hex())
print(sat.P.decode(bytes.fromhex("0578414231 79".replace(" ", ""))).s)
print(attempt(lambda: sat.P(s="ab1").to_bytes()))
print(attempt(lambda: sat.P.decode(bytes.fromhex("03616231"))))
"#;
    if let Some(got) = in_python(&text, flags, script) {
        assert_eq!(
            got,
            [
                "057841423179",
                "xAB1y",
                "error OutOfRange",
                "error OutOfRange"
            ]
        );
    }
    let m = generated(&text, flags);
    let code = rust::emit(&m, "test.xtce", false);
    assert!(code.contains("pk::dfa_match(&PATTERN0"), "{code}");
    if have_cc() {
        let code = c::emit(&m, "test.xtce", None).unwrap();
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn lsb_partial_whole_value() {
    // A 12-bit integer and a string with a 12-bit size tag, both least
    // significant bit first, most significant byte first. As one string of
    // bits, 0x123 is 1100 0100 1000 and the tag 1 is 1000 0000 0000; "A",
    // 0100 0001, is sent reversed, 1000 0010.
    let doc = container(
        r#"<IntegerParameterType name="L" signed="false">
            <IntegerDataEncoding sizeInBits="12"
            bitOrder="leastSignificantBitFirst"/></IntegerParameterType>
            <StringParameterType name="S"><StringDataEncoding
            bitOrder="leastSignificantBitFirst"><Variable maxSizeInBits="32">
            <LeadingSize sizeInBitsOfSizeTag="12"/></Variable>
            </StringDataEncoding></StringParameterType>"#,
        r#"<Parameter name="A" parameterTypeRef="L"/>
            <Parameter name="B" parameterTypeRef="S"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/>"#,
        "",
    );
    let flags = "partial-bit-order:whole-value";
    let hex = "c4880082";
    let script = format!(
        r#"p = sat.P.decode(bytes.fromhex("{hex}"))
print(vals(p))
print(p.to_bytes().hex())
"#
    );
    if let Some(got) = in_python(&doc, flags, &script) {
        assert_eq!(got, ["[291, 'A']", hex]);
    }
    let m = runtime(&doc, flags);
    let names = ["/Sat/A".to_string(), "/Sat/B".to_string()];
    let got = unpacked(&m, "/Sat/P", &unhex(hex), &names, debug);
    assert_eq!(got, Ok(vec!["Int(291)".into(), r#"Str("A")"#.into()]));
}

#[test]
fn bit_order_scope_whole_value() {
    // Ambiguous 2: a 16-bit integer and a string with a 16-bit size tag,
    // both least significant bit first, most significant byte first. As
    // one string of bits, 0x1234 is 0010 1100 0100 1000 and the tag 1 is
    // 1000 0000 0000 0000; "A", 0100 0001, is sent reversed, 1000 0010.
    let doc = container(
        r#"<IntegerParameterType name="L" signed="false">
            <IntegerDataEncoding sizeInBits="16"
            bitOrder="leastSignificantBitFirst"/></IntegerParameterType>
            <StringParameterType name="S"><StringDataEncoding
            bitOrder="leastSignificantBitFirst"><Variable maxSizeInBits="32">
            <LeadingSize sizeInBitsOfSizeTag="16"/></Variable>
            </StringDataEncoding></StringParameterType>"#,
        r#"<Parameter name="A" parameterTypeRef="L"/>
            <Parameter name="B" parameterTypeRef="S"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/>"#,
        "",
    );
    let flags = "bit-order-scope:whole-value";
    let hex = "2c48800082";
    let script = format!(
        r#"p = sat.P.decode(bytes.fromhex("{hex}"))
print(vals(p))
print(p.to_bytes().hex())
"#
    );
    if let Some(got) = in_python(&doc, flags, &script) {
        assert_eq!(got, ["[4660, 'A']", hex]);
    }
    let m = runtime(&doc, flags);
    let names = ["/Sat/A".to_string(), "/Sat/B".to_string()];
    let got = unpacked(&m, "/Sat/P", &unhex(hex), &names, debug);
    assert_eq!(got, Ok(vec!["Int(4660)".into(), r#"Str("A")"#.into()]));
    // The generated Rust and C read the integer as little endian, and the
    // tag's groups least significant first, through the runtimes that
    // the Python and the run-time codec use.
    let m = generated(&doc, flags);
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("16, true, pk::ByteOrder::Little"), "{rs}");
    assert!(rs.contains("tag_little: true"), "{rs}");
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    assert!(cs.contains("true, XTCE_PK_LITTLE, NULL"), "{cs}");
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
}

/// A document whose container P holds parameter B, a string with a size
/// tag.
///
/// # Arguments
///
/// * `attrs` - The StringDataEncoding's attributes.
/// * `tag`   - The size tag's bits.
///
/// # Returns
///
/// The document.
fn tagged(attrs: &str, tag: u32) -> String {
    container(
        &format!(
            r#"<StringParameterType name="S"><StringDataEncoding {attrs}>
            <Variable maxSizeInBits="64"><LeadingSize
            sizeInBitsOfSizeTag="{tag}"/></Variable></StringDataEncoding>
            </StringParameterType>"#
        ),
        r#"<Parameter name="B" parameterTypeRef="S"/>"#,
        r#"<ParameterRefEntry parameterRef="B"/>"#,
        "",
    )
}

/// Decodes a packet with the generated Python and encodes it again, and
/// decodes it with the run-time codec, checking that each gives "A".
///
/// # Arguments
///
/// * `doc`   - The document, as [`tagged`] makes it.
/// * `flags` - A `--resolve-open` value.
/// * `hex`   - The packet, as hex.
fn reads_a(doc: &str, flags: &'static str, hex: &str) {
    let script = format!(
        r#"p = sat.P.decode(bytes.fromhex("{hex}"))
print(vals(p))
print(p.to_bytes().hex())
"#
    );
    if let Some(got) = in_python(doc, flags, &script) {
        assert_eq!(got, ["['A']", hex], "{flags}");
    }
    let m = runtime(doc, flags);
    let names = ["/Sat/B".to_string()];
    let got = unpacked(&m, "/Sat/P", &unhex(hex), &names, debug);
    assert_eq!(got, Ok(vec![r#"Str("A")"#.into()]), "{flags}");
}

#[test]
fn size_tag_byte_order() {
    // Undefined 4: whether a string's byteOrder lays out its size tag.
    // "A" after a 16-bit tag of 1, its bytes least significant first.
    let le = r#"byteOrder="leastSignificantByteFirst""#;
    let doc = tagged(le, 16);
    let m = refused(&doc, "size-tag-byte-order:reject");
    assert!(m.contains("a 16-bit size tag"), "{m}");
    assert!(m.contains("(undefined 4)"), "{m}");
    assert!(m.contains("most-significant-first, as-declared"), "{m}");
    // The readings agree on a tag of a byte, and without the byte order.
    generated(&tagged(le, 8), "size-tag-byte-order:reject");
    let msb = r#"byteOrder="mostSignificantByteFirst""#;
    generated(&tagged(msb, 16), "size-tag-byte-order:reject");
    // most-significant-first, tcs-xtce 0's reading, and as-declared.
    reads_a(&doc, "size-tag-byte-order:most-significant-first", "000141");
    reads_a(&doc, "size-tag-byte-order:as-declared", "010041");
    // Least significant bit first too, the tag's bits are one string,
    // least significant first, whatever bit-order-scope says, and "A",
    // 0100 0001, is sent reversed, 1000 0010.
    let lsb = format!(r#"{le} bitOrder="leastSignificantBitFirst""#);
    let doc_lsb = tagged(&lsb, 16);
    reads_a(
        &doc_lsb,
        "size-tag-byte-order:as-declared,bit-order-scope:reject",
        "800082",
    );
    // The generated Rust and C read the tag through the runtimes that
    // the Python and the run-time codec use.
    let m = generated(&doc, "size-tag-byte-order:as-declared");
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("tag_little: true"), "{rs}");
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
    // A tag not whole bytes, most significant bit first, isn't laid out.
    let m = refused(&tagged(le, 12), "size-tag-byte-order:as-declared");
    assert!(m.contains("not whole bytes"), "{m}");
}

#[test]
fn checksum_input_received() {
    // Undefined 88: checksum field B is the input of its own custom
    // checksum, Echo, which gives it back. Decoding gives Echo the value
    // received; encoding, which computes B only once the packet is
    // written, fails with Missing, naming B.
    let doc = container(
        &u(8),
        r#"<Parameter name="A" parameterTypeRef="U8"/>
            <Parameter name="B" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/>"#,
        r#"<BinaryEncoding><ErrorDetectCorrect>
            <Checksum name="custom" parameterRef="B">
            <InputAlgorithm name="Echo"><InputSet>
            <InputParameterInstanceRef parameterRef="B" inputName="b"/>
            </InputSet></InputAlgorithm></Checksum>
            </ErrorDetectCorrect></BinaryEncoding>"#,
    );
    let m = refused(&doc, "checksum-input:reject");
    assert!(m.contains("(undefined 88)"), "{m}");
    let flags = "checksum-input:received";
    let script = r#"sat.HOOKS.update(echo=lambda d, start, end, b: b)
p = sat.P.decode(bytes.fromhex("0509"))
print(vals(p))
print(attempt(lambda: p.to_bytes()))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["[5]", "error Missing"]);
    }
    let m = generated(&doc, flags);
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(
        rs.contains(r#"Err(PacketError::Missing { field: "B" })"#),
        "{rs}"
    );
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    assert!(
        cs.contains(r#"return xtce_pk_fail(w->err, XTCE_PK_MISSING, "B""#),
        "{cs}"
    );
    if have_cc() {
        assert_compiles(&cs, &["c", "c++"]);
    }
}

/// A container P of A, a 16-bit integer held as text after an 8-bit size
/// tag, which gives the size in bits of the binary data D after it; and
/// C, a float held as text, ended by a zero byte, present when A is more
/// than 3.
///
/// # Arguments
///
/// * `cal` - The Comparison's useCalibratedValue.
///
/// # Returns
///
/// The document.
fn text_sized_doc(cal: &str) -> String {
    container(
        r#"<IntegerParameterType name="I" sizeInBits="16" signed="true">
            <StringDataEncoding><Variable maxSizeInBits="64"><LeadingSize
            sizeInBitsOfSizeTag="8"/></Variable></StringDataEncoding>
            </IntegerParameterType>
            <FloatParameterType name="F"><StringDataEncoding><Variable
            maxSizeInBits="128"><TerminationChar>00</TerminationChar>
            </Variable></StringDataEncoding></FloatParameterType>
            <BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>
            <DynamicValue><ParameterInstanceRef parameterRef="A"/>
            </DynamicValue></SizeInBits></BinaryDataEncoding>
            </BinaryParameterType>"#,
        r#"<Parameter name="A" parameterTypeRef="I"/>
            <Parameter name="C" parameterTypeRef="F"/>
            <Parameter name="D" parameterTypeRef="B"/>"#,
        &format!(
            r#"<ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="C"><IncludeCondition>
            <Comparison parameterRef="A" value="3" comparisonOperator="&gt;"
            useCalibratedValue="{cal}"/></IncludeCondition>
            </ParameterRefEntry>
            <ParameterRefEntry parameterRef="D"/>"#
        ),
        "",
    )
}

#[test]
fn a_number_held_as_text_gives_a_size_and_a_condition() {
    // A, 40 as text, gives D 5 bytes, and makes C present; C, 6.25, is
    // written back in canonical form. A is a field of P: as a size in bits
    // it need not be whole bytes, which D's bytes don't tell (the user's
    // decision Q-bs-1, 2026-12-31).
    let doc = text_sized_doc("true");
    let flags = "number-text:decimal-text";
    let data = b"\x0240\x36.25\0\x00\x01\x02\x03\x04";
    let back = "023430362e32354530000001020304";
    let script = format!(
        "p = sat.P.decode(bytes.fromhex(\"{}\"))\nprint(vals(p))\n\
         print(p.to_bytes().hex())\n",
        hex(data)
    );
    if let Some(got) = in_python(&doc, flags, &script) {
        let vals = "[40, 6.25, b'\\x00\\x01\\x02\\x03\\x04']";
        assert_eq!(got, [vals, back]);
    }
    let m = generated(&doc, flags);
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("pk::int_from_text("), "{rs}");
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
    let rm = runtime(&doc, flags);
    let names = ["/Sat/A".to_string(), "/Sat/C".to_string()];
    let got = unpacked(&rm, "/Sat/P", data, &names, debug);
    assert_eq!(got, Ok(vec!["Int(40)".into(), "Float(6.25)".into()]));
}

#[test]
fn the_raw_value_of_a_number_held_as_text_is_refused() {
    // Nothing says whether it is the text or the number (undefined 19).
    let got = refused(&text_sized_doc("false"), "number-text:decimal-text");
    assert!(got.contains("a number held as text"), "{got}");
    assert!(got.contains("(undefined 19)"), "{got}");
    assert!(got.contains("--resolve-open raw-text:reject"), "{got}");
    assert!(got.contains("its other resolution, number"), "{got}");
}

#[test]
fn the_raw_value_of_a_number_held_as_text_is_the_number_on_request() {
    // Undefined 19: raw-text:number reads A's raw value as the number its
    // text spells, so A > 3 holds for the text 40, as with its calibrated
    // value, in the run-time codec and the generated code.
    let doc = text_sized_doc("false");
    let flags = "number-text:decimal-text,raw-text:number";
    let data = b"\x0240\x36.25\0\x00\x01\x02\x03\x04";
    let rm = runtime(&doc, flags);
    let names = ["/Sat/A".to_string(), "/Sat/C".to_string()];
    let got = unpacked(&rm, "/Sat/P", data, &names, debug);
    assert_eq!(got, Ok(vec!["Int(40)".into(), "Float(6.25)".into()]));
    let script = format!(
        "p = sat.P.decode(bytes.fromhex(\"{}\"))\nprint(vals(p))\n",
        hex(data)
    );
    if let Some(got) = in_python(&doc, flags, &script) {
        assert_eq!(got, ["[40, 6.25, b'\\x00\\x01\\x02\\x03\\x04']"]);
    }
}

/// Writes bytes as hexadecimal.
///
/// # Arguments
///
/// * `b` - The bytes.
///
/// # Returns
///
/// Two lowercase digits for each byte.
fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// An 8-bit unsigned integer type, `U8`, and parameter `L` of a type `N`
/// without a data encoding, whose dataSource is local.
const NO_ENCODING: (&str, &str) = (
    r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        <IntegerParameterType name="N"/>
        <AbsoluteTimeParameterType name="T"/>"#,
    r#"<Parameter name="A" parameterTypeRef="U8"/>
        <Parameter name="L" parameterTypeRef="N"><ParameterProperties
        dataSource="local"/></Parameter>
        <Parameter name="Tl" parameterTypeRef="T"><ParameterProperties
        dataSource="local"/></Parameter>"#,
);

#[test]
fn a_type_without_a_data_encoding() {
    // Local values need no encoding, as BaseDataType says.
    let (types, params) = NO_ENCODING;
    let a = r#"<ParameterRefEntry parameterRef="A"/>"#;
    let doc = container(types, params, a, "");
    generated(&doc, "");
    runtime(&doc, "");
    // Laid out in a packet, XTCE says nothing of its bits (incomplete 3).
    let l = r#"<ParameterRefEntry parameterRef="L"/>"#;
    let got = refused(&container(types, params, l, ""), "");
    assert!(
        got.contains("a type without a data encoding, laid out in a packet")
            && got.contains("(incomplete 3)"),
        "{got}"
    );
    xtce::assert_reject_only(&got, "no-encoding");
    // A time type without an Encoding is refused there (contradictory 12).
    let t = r#"<ParameterRefEntry parameterRef="Tl"/>"#;
    let got = refused(&container(types, params, t, ""), "");
    assert!(
        got.contains("(contradictory 12)")
            && got
                .contains("--resolve-open time-no-encoding:reject rejects it")
            && got.contains("its other resolution, invalid"),
        "{got}"
    );
    for flags in ["time-no-encoding:tcsxtce-0", "all:tcsxtce-0"] {
        let again = refused(&container(types, params, t, ""), flags);
        assert!(again.contains("(contradictory 12)"), "{again}");
    }
}

#[test]
fn time_no_encoding_invalid_refuses_every_such_type() {
    // The schema's annotation says a time type must have an Encoding even
    // when it isn't telemetered (contradictory 12): time-no-encoding:invalid
    // makes one an issue in the document, laid out in a packet or local.
    let (types, params) = NO_ENCODING;
    let a = r#"<ParameterRefEntry parameterRef="A"/>"#;
    let t = r#"<ParameterRefEntry parameterRef="Tl"/>"#;
    for entries in [a, t] {
        let doc = container(types, params, entries, "");
        let got = invalid_under(&doc, "time-no-encoding:invalid");
        assert!(
            got.contains("a time type without an Encoding")
                && got.contains("time-no-encoding:invalid")
                && got.contains("(contradictory 12)"),
            "{got}"
        );
    }
    // A time type with an Encoding is read alike.
    let encoded = types.replace(
        r#"<AbsoluteTimeParameterType name="T"/>"#,
        r#"<AbsoluteTimeParameterType name="T"><Encoding>
        <IntegerDataEncoding sizeInBits="32"/></Encoding>
        <ReferenceTime><Epoch>TAI</Epoch></ReferenceTime>
        </AbsoluteTimeParameterType>"#,
    );
    generated(
        &container(&encoded, params, a, ""),
        "time-no-encoding:invalid",
    );
}

/// A container P of T, a time held as one byte that algorithms Untick and
/// Tick transform, scaled by 2 and offset by 10 minutes.
///
/// # Arguments
///
/// * `enc` - The time's data encoding.
///
/// # Returns
///
/// The document.
fn scaled_time_doc(enc: &str) -> String {
    container(
        &format!(
            r#"<AbsoluteTimeParameterType name="T"><Encoding units="minutes"
            scale="2" offset="10">{enc}</Encoding>
            </AbsoluteTimeParameterType>"#
        ),
        r#"<Parameter name="T" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="T"/>"#,
        "",
    )
}

/// A one-byte BinaryDataEncoding that Untick decodes and Tick encodes.
const TICKED: &str = r#"<BinaryDataEncoding><SizeInBits><FixedValue>8
    </FixedValue></SizeInBits><FromBinaryTransformAlgorithm name="Untick"/>
    <ToBinaryTransformAlgorithm name="Tick"/></BinaryDataEncoding>"#;

#[test]
fn time_scale_order() {
    let doc = scaled_time_doc(TICKED);
    let got = refused(&doc, "");
    assert!(
        got.contains("--resolve-open time-scale-order:reject")
            && got.contains("(undefined 15)"),
        "{got}"
    );
    // after-transform: byte 5 is 5 minutes, then (5 * 2 + 10) minutes,
    // 1200 seconds; and back.
    let flags = "time-scale-order:after-transform";
    let script = r#"sat.HOOKS.update(untick=lambda b: (1, float(b[0])),
                 tick=lambda t: bytes([int(t)]))
p = sat.P.decode(bytes([5]))
print(vals(p))
print(p.to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["[1200.0]", "05"]);
    }
    let m = generated(&doc, flags);
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("* 120.0 + 600.0)"), "{rs}");
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
    let mut rm = runtime(&doc, flags);
    rm.set_algorithm(
        "Untick",
        dynxtce::Algorithm::time_from(|b| Some((1, f64::from(b[0])))),
    )
    .unwrap();
    rm.set_algorithm(
        "Tick",
        dynxtce::Algorithm::time_to(|t, out| {
            out[0] = t as u8;
            Some(1)
        }),
    )
    .unwrap();
    let names = ["/Sat/T".to_string()];
    let got = unpacked(&rm, "/Sat/P", &[5], &names, debug);
    assert_eq!(got, Ok(vec!["Time(1200.0)".into()]));
    // A time held as text has no number to scale (undefined 19).
    let text = scaled_time_doc(
        r#"<StringDataEncoding><Variable maxSizeInBits="64">
        <TerminationChar>00</TerminationChar></Variable>
        </StringDataEncoding>"#,
    );
    let got = refused(&text, flags);
    assert!(got.contains("(undefined 15 and undefined 19)"), "{got}");
}

/// A container P of S, an 8-bit unsigned integer, then each array type's
/// parameter, as `entries` names them: A1, from StartingIndex S to 7; A2,
/// of three dimensions, 0 to N - 1, 1 to 2 and 0 to M - 1; and A3, from S
/// to E.
///
/// # Arguments
///
/// * `entries` - The container's entries after S, E, N and M.
///
/// # Returns
///
/// The document.
fn dims_doc(entries: &str) -> String {
    let dynamic = |p: &str, adj: &str| {
        format!(
            r#"<DynamicValue><ParameterInstanceRef parameterRef="{p}"/>{adj}
            </DynamicValue>"#
        )
    };
    let fixed = |v: i64| format!("<FixedValue>{v}</FixedValue>");
    let dim = |s: &str, e: &str| {
        format!(
            "<Dimension><StartingIndex>{s}</StartingIndex>\
             <EndingIndex>{e}</EndingIndex></Dimension>"
        )
    };
    let less = r#"<LinearAdjustment intercept="-1"/>"#;
    let array = |name: &str, dims: &str| {
        format!(
            r#"<ArrayParameterType name="{name}" arrayTypeRef="U8">
            <DimensionList>{dims}</DimensionList></ArrayParameterType>"#
        )
    };
    let types = format!(
        r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/><ValidRange minInclusive="0"
        maxInclusive="7"/></IntegerParameterType>{}{}{}"#,
        array("A1T", &dim(&dynamic("S", ""), &fixed(7))),
        array(
            "A2T",
            &(dim(&fixed(0), &dynamic("N", less))
                + &dim(&fixed(1), &fixed(2))
                + &dim(&fixed(0), &dynamic("M", less)))
        ),
        array("A3T", &dim(&dynamic("S", ""), &dynamic("E", ""))),
    );
    let params: String = ["S:U8", "E:U8", "N:U8", "M:U8", "A1:A1T", "A2:A2T"]
        .iter()
        .chain(&["A3:A3T"])
        .map(|p| {
            let (n, t) = p.split_once(':').unwrap();
            format!(r#"<Parameter name="{n}" parameterTypeRef="{t}"/>"#)
        })
        .collect();
    let head: String = ["S", "E", "N", "M"]
        .iter()
        .map(|p| format!(r#"<ParameterRefEntry parameterRef="{p}"/>"#))
        .collect();
    container(&types, &params, &(head + entries), "")
}

#[test]
fn dynamic_starting_indexes_and_dimensions() {
    let doc = dims_doc(
        r#"<ArrayParameterRefEntry parameterRef="A1"/>
        <ArrayParameterRefEntry parameterRef="A2"/>
        <ArrayParameterRefEntry parameterRef="A3"/>"#,
    );
    // S 2, E 4, N 2, M 1: A1 has elements 2 to 7, 6 of them; A2 2 x 2 x 1,
    // 4; A3 2 to 4, 3.
    let hex = "02040201010203040506070605040302 01".replace(' ', "");
    let script = format!(
        r#"p = sat.P.decode(bytes.fromhex("{hex}"))
print(vals(p)[4:])
print(p.to_bytes().hex())
print(attempt(lambda: sat.P.decode(bytes([5, 4, 0, 0, 1, 2, 3]))))
print(attempt(lambda: sat.P.decode(bytes([5, 3, 0, 0, 1, 2, 3]))))
"#
    );
    if let Some(got) = in_python(&doc, "", &script) {
        assert_eq!(
            got,
            [
                "[[1, 2, 3, 4, 5, 6], [7, 6, 5, 4], [3, 2, 1]]",
                hex.as_str(),
                // S 5 to E 4 is no elements; to E 3, a count of -1.
                "P{s=5, e=4, n=0, m=0, a1=[1, 2, 3], a2=[], a3=[]}",
                "error BadSize",
            ]
        );
    }
    let m = generated(&doc, "");
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("(1.0 * "), "{rs}");
    let rm = runtime(&doc, "");
    // Such arrays' elements are numbered from 0, as one dimension.
    let names = ["/Sat/A1[5]", "/Sat/A2[3]", "/Sat/A3[2]"].map(String::from);
    let got = unpacked(&rm, "/Sat/P", &unhex(&hex), &names, debug);
    assert_eq!(
        got,
        Ok(vec!["Int(6)".into(), "Int(4)".into(), "Int(1)".into()])
    );
    let bad = unpacked(&rm, "/Sat/P", &[5, 3, 0, 0, 1, 2, 3], &names, debug);
    assert!(bad.is_err(), "{bad:?}");
    // Where an element of A1 lies depends on S, so an index into it is
    // refused.
    let indexed = dims_doc(
        r#"<ArrayParameterRefEntry parameterRef="A1"/>
        <ParameterRefEntry parameterRef="S"><IncludeCondition><Comparison
        parameterRef="A1[3]" value="1"/></IncludeCondition>
        </ParameterRefEntry>"#,
    );
    let got = refused(&indexed, "");
    assert!(got.contains("refer to a value outside the array"), "{got}");
}

/// A container P of an aggregate H whose member V is an array of two
/// 8-bit integers, after an 8-bit member K.
const AGGREGATE_ARRAY: (&str, &str, &str) = (
    r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        <ArrayParameterType name="Pair" arrayTypeRef="U8"><DimensionList>
        <Dimension><StartingIndex><FixedValue>0</FixedValue></StartingIndex>
        <EndingIndex><FixedValue>1</FixedValue></EndingIndex></Dimension>
        </DimensionList></ArrayParameterType>
        <AggregateParameterType name="H"><MemberList>
        <Member name="K" typeRef="U8"/><Member name="V" typeRef="Pair"/>
        </MemberList></AggregateParameterType>"#,
    r#"<Parameter name="Hdr" parameterTypeRef="H"/>"#,
    r#"<ParameterRefEntry parameterRef="Hdr"/>"#,
);

#[test]
fn aggregate_array() {
    let (types, params, entries) = AGGREGATE_ARRAY;
    let doc = container(types, params, entries, "");
    let got = refused(&doc, "");
    assert!(
        got.contains("(contradictory 77)")
            && got.contains("--resolve-open aggregate-array:allow")
            && got.contains("--match-implementation aggregate-array:yamcs"),
        "{got}"
    );
    assert!(got.contains("its other resolution, allow"), "{got}");
    // aggregate-array:reject given with the departure is refused; allow,
    // which agrees with it, is not.
    let both = |flag: &str| {
        let mut r = Resolutions::parse([flag]).unwrap();
        r.match_implementations(["aggregate-array:yamcs"])
            .map_err(|e| e.render(Spelling::CommandLine))
    };
    let got = both("aggregate-array:reject").unwrap_err();
    assert!(got.contains("given to --resolve-open too"), "{got}");
    both("aggregate-array:allow").unwrap();
    // Packed, as Yamcs lays it out, under either or both.
    for flags in [
        "aggregate-array:yamcs",
        "aggregate-array:allow",
        "aggregate-array:allow,aggregate-array:yamcs",
    ] {
        let script = r#"p = sat.P.decode(bytes([1, 2, 3]))
print(p.hdr.k, p.hdr.v)
print(p.to_bytes().hex())
"#;
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["1 [2, 3]", "010203"], "{flags}");
        }
        let m = generated(&doc, flags);
        if have_cc() {
            assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
        }
        rust::emit(&m, "test.xtce", true);
        let rm = runtime(&doc, flags);
        let names = ["/Sat/Hdr.V[1]".to_string()];
        let got = unpacked(&rm, "/Sat/P", &[1, 2, 3], &names, debug);
        assert_eq!(got, Ok(vec!["Int(3)".into()]), "{flags}");
    }
}

/// Yamcs's test document array-in-array-arg.xml, in XTCE 1.3's namespace:
/// command cmd1 of outer_array_length and outer_array, an array of
/// aggr_type, whose member inner_array is counted by its member
/// inner_array_length.
///
/// # Arguments
///
/// * `cal`     - The inner count's ArgumentInstanceRef's
///               useCalibratedValue attribute, or "".
/// * `members` - aggr_type's members, in order.
///
/// # Returns
///
/// The document.
fn array_in_array(cal: &str, members: &str) -> String {
    let dim = |arg: &str, cal: &str| {
        format!(
            r#"<DimensionList><Dimension><StartingIndex><FixedValue>0
            </FixedValue></StartingIndex><EndingIndex><DynamicValue>
            <ArgumentInstanceRef argumentRef="{arg}"{cal}/>
            <LinearAdjustment intercept="-1"/></DynamicValue></EndingIndex>
            </Dimension></DimensionList>"#
        )
    };
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet>
            <IntegerArgumentType name="uint8"><IntegerDataEncoding
            sizeInBits="8"/></IntegerArgumentType>
            <IntegerArgumentType name="uint16"><IntegerDataEncoding
            sizeInBits="16"/></IntegerArgumentType>
            <ArrayArgumentType name="inner_array" arrayTypeRef="uint16">{}
            </ArrayArgumentType>
            <AggregateArgumentType name="aggr_type"><MemberList>{members}
            </MemberList></AggregateArgumentType>
            <ArrayArgumentType name="outer_array_type"
            arrayTypeRef="aggr_type">{}</ArrayArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="cmd1">
            <ArgumentList><Argument name="outer_array_length"
            argumentTypeRef="uint16"/><Argument name="outer_array"
            argumentTypeRef="outer_array_type"/></ArgumentList>
            <CommandContainer name="cmd1_container"><EntryList>
            <ArgumentRefEntry argumentRef="outer_array_length"/>
            <ArgumentRefEntry argumentRef="outer_array"/></EntryList>
            </CommandContainer></MetaCommand></MetaCommandSet>"#,
            dim("inner_array_length", cal),
            dim("outer_array_length", ""),
        ),
    )
}

/// aggr_type's members as Yamcs's document has them.
const LENGTH_FIRST: &str = r#"<Member name="inner_array_length"
    typeRef="uint8"/><Member name="inner_array" typeRef="inner_array"/>"#;

#[test]
fn member_reference() {
    let doc = array_in_array("", LENGTH_FIRST);
    // XTCE's reference names an argument, and cmd1 has none of that name:
    // the refusal names the option that reads it as Yamcs does.
    let got = refused(&doc, "aggregate-array:yamcs");
    assert!(
        got.contains(
            "an array in aggregate type /Sat/aggr_type is counted by \
             ArgumentInstanceRef 'inner_array_length', which names no \
             argument of the command"
        ) && got.contains("--match-implementation member-reference:yamcs"),
        "{got}"
    );
    // Yamcs reads it as the member; its test's packet.
    let flags = "aggregate-array:yamcs,member-reference:yamcs";
    let script = r#"c = sat.Cmd1(outer_array=[
    sat.AggrType(2, [0xAB, 0xCD]), sat.AggrType(1, [0x88])])
print(c.to_bytes().hex())
print(sat.Cmd1.decode(c.to_bytes()) == c)
print(attempt(lambda: sat.Cmd1(outer_array=[
    sat.AggrType(5, [0xAB, 0xCD])]).to_bytes()))
print(sat.Cmd1(outer_array=[sat.AggrType(2, [0xAB, 0xCD]),
    sat.AggrType(inner_array=[0x88])]).to_bytes().hex())
print(sat.Cmd1(outer_array=[sat.AggrType(inner_array=[0xAB, 0xCD]),
    sat.AggrType(inner_array=[0x88])]).to_bytes().hex())
"#;
    // As Yamcs's test: the same bytes when a count is left out, and
    // ErrorInCommand when one doesn't match its array.
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(
            got,
            [
                "00020200ab00cd010088",
                "True",
                "error BadSize",
                "00020200ab00cd010088",
                "00020200ab00cd010088"
            ]
        );
    }
    let m = generated(&doc, flags);
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
    rust::emit(&m, "test.xtce", true);
    runtime(&doc, flags);
    // Yamcs refuses a raw value's count; a later member can't be decoded
    // before the array.
    let raw = array_in_array(r#" useCalibratedValue="false""#, LENGTH_FIRST);
    let got = refused(&raw, flags);
    assert!(got.contains("useCalibratedValue=\"false\""), "{got}");
    let later = array_in_array(
        "",
        r#"<Member name="inner_array" typeRef="inner_array"/>
        <Member name="inner_array_length" typeRef="uint8"/>"#,
    );
    let got = refused(&later, flags);
    assert!(got.contains("which isn't before it"), "{got}");
}

/// A command Go of argument A, of aggregate type Outer: its member N,
/// then its member In, of aggregate type Inner: Tag, then Cells, an
/// array of 16-bit integers counted by ArgumentInstanceRef N.
///
/// # Arguments
///
/// * `outer` - Outer's members, in order.
///
/// # Returns
///
/// The document.
fn nested_count(outer: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ArgumentTypeSet>
            <IntegerArgumentType name="U8"><IntegerDataEncoding
            sizeInBits="8"/></IntegerArgumentType>
            <IntegerArgumentType name="U16"><IntegerDataEncoding
            sizeInBits="16"/></IntegerArgumentType>
            <ArrayArgumentType name="Cells" arrayTypeRef="U16">
            <DimensionList><Dimension><StartingIndex><FixedValue>0
            </FixedValue></StartingIndex><EndingIndex><DynamicValue>
            <ArgumentInstanceRef argumentRef="N"/>
            <LinearAdjustment intercept="-1"/></DynamicValue></EndingIndex>
            </Dimension></DimensionList></ArrayArgumentType>
            <AggregateArgumentType name="Inner"><MemberList>
            <Member name="Tag" typeRef="U8"/>
            <Member name="Cells" typeRef="Cells"/></MemberList>
            </AggregateArgumentType>
            <AggregateArgumentType name="Outer"><MemberList>{outer}
            </MemberList></AggregateArgumentType>
            </ArgumentTypeSet><MetaCommandSet><MetaCommand name="Go">
            <ArgumentList><Argument name="A" argumentTypeRef="Outer"/>
            </ArgumentList><CommandContainer name="GoContainer"><EntryList>
            <ArgumentRefEntry argumentRef="A"/></EntryList>
            </CommandContainer></MetaCommand></MetaCommandSet>"#
        ),
    )
}

#[test]
fn member_reference_searches_enclosing_aggregates() {
    let flags = "aggregate-array:yamcs,member-reference:yamcs";
    let doc = nested_count(
        r#"<Member name="N" typeRef="U8"/>
        <Member name="In" typeRef="Inner"/>"#,
    );
    // Not a member of Inner, so Yamcs looks in Outer, around it.
    let got = refused(&doc, "aggregate-array:yamcs");
    assert!(
        got.contains("aggregate type /Sat/Outer")
            && got.contains("member-reference:yamcs"),
        "{got}"
    );
    let script = r#"c = sat.Go(a=sat.Outer(2, sat.Inner(7, [0xAB, 0xCD])))
print(c.to_bytes().hex())
print(sat.Go.decode(c.to_bytes()) == c)
print(attempt(lambda: sat.Go(a=sat.Outer(3, sat.Inner(7, [1]))).to_bytes()))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["020700ab00cd", "True", "error BadSize"]);
    }
    let m = generated(&doc, flags);
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
    rust::emit(&m, "test.xtce", true);
    runtime(&doc, flags);
    // N after In: decoding can't know the count before it reads Cells.
    let later = nested_count(
        r#"<Member name="In" typeRef="Inner"/>
        <Member name="N" typeRef="U8"/>"#,
    );
    let got = refused(&later, flags);
    assert!(
        got.contains(
            "member In holds an array counted by member N, which \
             isn't before it"
        ) && got.contains("Limitations"),
        "{got}"
    );
}

/// A container P of N, a value of type `ty`, then D, binary data of N
/// bytes.
///
/// # Arguments
///
/// * `ty` - N's type, named NT.
///
/// # Returns
///
/// The document.
fn sized_by(ty: &str) -> String {
    container(
        &format!(
            r#"{ty}<BinaryParameterType name="B"><BinaryDataEncoding>
            <SizeInBits><DynamicValue><ParameterInstanceRef
            parameterRef="N"/><LinearAdjustment slope="8"/></DynamicValue>
            </SizeInBits></BinaryDataEncoding></BinaryParameterType>"#
        ),
        r#"<Parameter name="N" parameterTypeRef="NT"/>
            <Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/>
            <ParameterRefEntry parameterRef="D"/>"#,
        "",
    )
}

#[test]
fn size_value() {
    // A 32-bit float, at most 4.
    let doc = sized_by(
        r#"<FloatParameterType name="NT"><FloatDataEncoding
        sizeInBits="32"/><ValidRange minInclusive="0"
        maxInclusive="4"/></FloatParameterType>"#,
    );
    let got = refused(&doc, "");
    assert!(
        got.contains("(undefined 71)")
            && got.contains("--resolve-open size-value:reject"),
        "{got}"
    );
    // 2.0 is 2 bytes; 2.5 isn't a size.
    let flags = "size-value:whole-number";
    let script = r#"p = sat.P.decode(bytes.fromhex("400000000102"))
print(vals(p))
print(p.to_bytes().hex())
print(attempt(lambda: sat.P.decode(bytes.fromhex("402000000102"))))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(
            got,
            ["[2.0, b'\\x01\\x02']", "400000000102", "error BadSize"]
        );
    }
    let m = generated(&doc, flags);
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
    // The float's ValidRange bounds the size: at most 4 bytes.
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("8.0, 0.0, 8, 4, \"D\")"), "{rs}");
    let rm = runtime(&doc, flags);
    let names = ["/Sat/D".to_string()];
    let got = unpacked(&rm, "/Sat/P", &unhex("400000000102"), &names, debug);
    assert!(got.is_ok(), "{got:?}");
    let bad = unpacked(&rm, "/Sat/P", &unhex("402000000102"), &names, debug);
    assert!(bad.is_err(), "{bad:?}");
    // An enumeration gives its integer value.
    let doc = sized_by(
        r#"<EnumeratedParameterType name="NT"><IntegerDataEncoding
        sizeInBits="8"/><EnumerationList><Enumeration value="1"
        label="ONE"/><Enumeration value="2" label="TWO"/></EnumerationList>
        </EnumeratedParameterType>"#,
    );
    let script = r#"p = sat.P.decode(bytes.fromhex("020102"))
print(p.to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["020102"]);
    }
}

#[test]
fn size_absent() {
    // N is there only when K is 1.
    let doc = container(
        r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        <BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>
        <DynamicValue><ParameterInstanceRef parameterRef="N"/>
        <LinearAdjustment slope="8"/></DynamicValue></SizeInBits>
        </BinaryDataEncoding></BinaryParameterType>"#,
        r#"<Parameter name="K" parameterTypeRef="U8"/>
        <Parameter name="N" parameterTypeRef="U8"/>
        <Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="K"/>
        <ParameterRefEntry parameterRef="N"><IncludeCondition><Comparison
        parameterRef="K" value="1"/></IncludeCondition></ParameterRefEntry>
        <ParameterRefEntry parameterRef="D"/>"#,
        "",
    );
    let got = refused(&doc, "");
    assert!(
        got.contains("(undefined 72)")
            && got.contains("--resolve-open size-absent:reject"),
        "{got}"
    );
    let flags = "size-absent:runtime-error";
    let script = r#"print(sat.P.decode(bytes([1, 2, 7, 8])).to_bytes().hex())
print(attempt(lambda: sat.P.decode(bytes([0, 7]))))
print(attempt(lambda: sat.P(k=0, n=None, d=b"").to_bytes()))
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["01020708", "error Missing", "error Missing"]);
    }
    let m = generated(&doc, flags);
    if have_cc() {
        assert_compiles(&c::emit(&m, "test.xtce", None).unwrap(), &["c"]);
    }
    rust::emit(&m, "test.xtce", true);
    let rm = runtime(&doc, flags);
    let names = ["/Sat/D".to_string()];
    let ok = unpacked(&rm, "/Sat/P", &[1, 2, 7, 8], &names, debug);
    assert!(ok.is_ok(), "{ok:?}");
    let got = unpacked(&rm, "/Sat/P", &[0, 7], &names, debug);
    assert!(
        got.as_ref().is_err_and(|e| e.contains("has no value")),
        "{got:?}"
    );
}

#[test]
fn size_absent_through_a_lookups_criteria() {
    // D's size is 16 bits when N is 1, which is there only when K is 1:
    // neither reading of size-absent covers a lookup's criteria, so both
    // refuse it rather than compare an absent N.
    let doc = container(
        r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        <BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>
        <DiscreteLookupList defaultValue="8"><DiscreteLookup value="16">
        <Comparison parameterRef="N" value="1"/></DiscreteLookup>
        </DiscreteLookupList></SizeInBits></BinaryDataEncoding>
        </BinaryParameterType>"#,
        r#"<Parameter name="K" parameterTypeRef="U8"/>
        <Parameter name="N" parameterTypeRef="U8"/>
        <Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="K"/>
        <ParameterRefEntry parameterRef="N"><IncludeCondition><Comparison
        parameterRef="K" value="1"/></IncludeCondition></ParameterRefEntry>
        <ParameterRefEntry parameterRef="D"/>"#,
        "",
    );
    for flags in ["", "size-absent:reject", "size-absent:runtime-error"] {
        let got = refused(&doc, flags);
        assert!(
            got.contains("DiscreteLookupList whose criteria compare N")
                && got.contains("(undefined 72)")
                && got.contains("Limitations"),
            "{flags}: {got}"
        );
    }
}

#[test]
fn a_size_from_a_checksum_is_a_cycle() {
    let doc = container(
        r#"<IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        <BinaryParameterType name="B"><BinaryDataEncoding><SizeInBits>
        <DynamicValue><ParameterInstanceRef parameterRef="K"/>
        </DynamicValue></SizeInBits></BinaryDataEncoding>
        </BinaryParameterType>"#,
        r#"<Parameter name="K" parameterTypeRef="U8"/>
        <Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="K"/>
        <ParameterRefEntry parameterRef="D"/>"#,
        r#"<BinaryEncoding><ErrorDetectCorrect><Checksum name="sum8"
        parameterRef="K"/></ErrorDetectCorrect></BinaryEncoding>"#,
    );
    let got = refused(&doc, "");
    assert!(got.contains("from checksum field K, a cycle"), "{got}");
}

#[test]
fn binary_data_least_significant_bit_first() {
    // 12 bits, not whole bytes: no reading lays it out (undefined 3).
    let doc = container(
        r#"<BinaryParameterType name="B"><BinaryDataEncoding
        bitOrder="leastSignificantBitFirst"><SizeInBits><FixedValue>12
        </FixedValue></SizeInBits></BinaryDataEncoding>
        </BinaryParameterType>"#,
        r#"<Parameter name="D" parameterTypeRef="B"/>"#,
        r#"<ParameterRefEntry parameterRef="D"/>"#,
        "",
    );
    for flags in [
        "",
        "partial-bit-order:whole-value",
        "partial-bit-order:octet-groups",
    ] {
        let got = refused(&doc, flags);
        assert!(got.contains("(undefined 3)"), "{flags}: {got}");
    }
}

#[test]
fn absent_compare_optional() {
    // P holds F, B when F is 1, A, then L when B < A and D when B != A.
    // With absent-compare:absent-lowest an absent B is below any A and
    // differs from it; the demo checks absent-compare:false.
    let cond = |name: &str, op: &str| {
        format!(
            r#"<ParameterRefEntry parameterRef="{name}"><IncludeCondition>
            <BooleanExpression><Condition>
            <ParameterInstanceRef parameterRef="B"/>
            <ComparisonOperator>{op}</ComparisonOperator>
            <ParameterInstanceRef parameterRef="A"/>
            </Condition></BooleanExpression></IncludeCondition>
            </ParameterRefEntry>"#
        )
    };
    let params: String = ["F", "B", "A", "L", "D"]
        .iter()
        .map(|n| format!(r#"<Parameter name="{n}" parameterTypeRef="U8"/>"#))
        .collect();
    let doc = container(
        &u(8),
        &params,
        &(r#"<ParameterRefEntry parameterRef="F"/>
            <ParameterRefEntry parameterRef="B"><IncludeCondition>
            <Comparison parameterRef="F" value="1"/></IncludeCondition>
            </ParameterRefEntry><ParameterRefEntry parameterRef="A"/>"#
            .to_string()
            + &cond("L", "&lt;")
            + &cond("D", "!=")),
        "",
    );
    let flags = "absent-compare:absent-lowest";
    let script =
        "for h in [\"00050708\", \"0105050708\", \"0103050708\"]:\n    \
                  print(attempt(lambda: vals(sat.P.decode(\
                  bytes.fromhex(h)))))\n";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(
            got,
            [
                "[0, None, 5, 7, 8]",
                "[1, 5, 5, None, None]",
                "[1, 3, 5, 7, 8]",
            ]
        );
    }
    // The generated Rust is run in tests/assigned.rs.
    let m = generated(&doc, flags);
    if have_cc() {
        let code = c::emit(&m, "test.xtce", None).unwrap();
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn repeats_once_refused() {
    // A repeated IndirectParameterRefEntry, and a Count from a
    // DiscreteLookupList under repeat-count:count-extra, in the generated
    // Python, Rust and C.
    let enums = r#"<EnumeratedParameterType name="ET"><IntegerDataEncoding
        sizeInBits="8"/><EnumerationList><Enumeration value="0" label="A"/>
        <Enumeration value="1" label="C"/></EnumerationList>
        </EnumeratedParameterType>"#;
    let doc = container(
        &(u(8) + enums),
        r#"<Parameter name="N" parameterTypeRef="U8"/><Parameter name="E"
            parameterTypeRef="ET"/><Parameter name="A" parameterTypeRef="U8"/>
            <Parameter name="C" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="N"/><ParameterRefEntry
            parameterRef="E"/><IndirectParameterRefEntry><RepeatEntry><Count>
            <DiscreteLookupList defaultValue="1"><DiscreteLookup value="2">
            <Comparison parameterRef="N" value="0"/></DiscreteLookup>
            </DiscreteLookupList></Count></RepeatEntry><ParameterInstance
            parameterRef="E"/></IndirectParameterRefEntry>"#,
        "",
    );
    // N 0 gives 3 copies (the Green Book's count), N 1 gives 2; E
    // chooses A, then C.
    let script = r#"for h in ["0000010203", "01010708"]:
    p = sat.P.decode(bytes.fromhex(h))
    print(p.a, p.c, p.to_bytes().hex())
"#;
    let flags = "repeat-count:count-extra";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["[1, 2, 3] None 0000010203", "None [7, 8] 01010708"]);
    }
    let m = generated(&doc, flags);
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("pub a: Option<Vec<u8>>"), "{rs}");
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
}

/// A mission whose packet P holds M and X, bytes, X's alarm with
/// contexts on M and a default, as `context_alarms` tests them.
///
/// # Arguments
///
/// * `contexts` - The ContextAlarm elements' XML.
/// * `default`  - The DefaultAlarm's XML, or nothing for none.
///
/// # Returns
///
/// The document.
fn context_doc(contexts: &str, default: &str) -> String {
    container(
        &format!(
            r#"{}<IntegerParameterType name="A" signed="false">
            <IntegerDataEncoding sizeInBits="8"/>{default}
            <ContextAlarmList>{contexts}</ContextAlarmList>
            </IntegerParameterType>"#,
            u(8)
        ),
        r#"<Parameter name="M" parameterTypeRef="U8"/>
           <Parameter name="X" parameterTypeRef="A"/>"#,
        r#"<ParameterRefEntry parameterRef="M"/>
           <ParameterRefEntry parameterRef="X"/>"#,
        "",
    )
}

/// A ContextAlarm raising a level for X inside a range, when M compares
/// with 1 as an operator says.
///
/// # Arguments
///
/// * `op`    - The comparison operator, as XML writes it.
/// * `attrs` - The ContextAlarm's attributes.
/// * `level` - The range's element, such as `WarningRange`.
/// * `lo`    - The range's minimum.
/// * `hi`    - Its maximum.
///
/// # Returns
///
/// The XML.
fn context_alarm(op: &str, attrs: &str, level: &str, lo: u8, hi: u8) -> String {
    format!(
        r#"<ContextAlarm {attrs}><StaticAlarmRanges rangeForm="inside">
        <{level} minInclusive="{lo}" maxInclusive="{hi}"/>
        </StaticAlarmRanges><ContextMatch><Comparison parameterRef="M"
        comparisonOperator="{op}" value="1"/></ContextMatch>
        </ContextAlarm>"#
    )
}

/// Gives the level of X in each of some packets of a [`context_doc`]
/// mission, with the run-time codec.
///
/// # Arguments
///
/// * `m`       - The mission.
/// * `packets` - Each packet's M and X.
/// * `live`    - Whether a monitor counting earlier samples gives them.
///
/// # Returns
///
/// Each level, as text.
fn context_levels(
    m: &dynxtce::Mission,
    packets: &[[u8; 2]],
    live: bool,
) -> Vec<String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut monitor = m.monitor();
    let mut out = Vec::new();
    for (t, data) in packets.iter().enumerate() {
        let mut scratch = m.scratch();
        m.unpack(p, data, &mut scratch).unwrap();
        let put = |_: &str, _: &[u32], l| out.push(format!("{l:?}"));
        if live {
            m.monitor_alarms(&scratch, &mut monitor, t as f64, put)
        } else {
            m.alarms(&scratch, put)
        }
        .unwrap();
    }
    out
}

#[test]
fn context_alarms() {
    // Contradictory 82: a warning when M == 1 and X is 10 to 20, a
    // critical when M >= 1 and X is 15 to 30, and a watch by default
    // when X is 0 to 5.
    let both = context_alarm("==", "", "WarningRange", 10, 20)
        + &context_alarm("&gt;=", "", "CriticalRange", 15, 30);
    let watch = r#"<DefaultAlarm><StaticAlarmRanges rangeForm="inside">
        <WatchRange minInclusive="0" maxInclusive="5"/>
        </StaticAlarmRanges></DefaultAlarm>"#;
    let doc = context_doc(&both, watch);
    let packets = [[1, 12], [1, 17], [1, 25], [1, 3], [0, 3], [0, 12]];
    let script = r#"for m, x in ((1, 12), (1, 17), (1, 25), (1, 3), (0, 3),
                     (0, 12)):
    (_, level), = sat.P.decode(bytes([m, x])).alarms()
    print(level.name)
"#;
    for (flags, want) in [
        (
            "context-alarms:first-active",
            ["WARNING", "WARNING", "NORMAL", "NORMAL", "WATCH", "NORMAL"],
        ),
        (
            "context-alarms:most-severe",
            [
                "WARNING", "CRITICAL", "CRITICAL", "NORMAL", "WATCH", "NORMAL",
            ],
        ),
        (
            "context-alarms:fall-through",
            ["WARNING", "WARNING", "CRITICAL", "WATCH", "WATCH", "NORMAL"],
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let cap = |s: &str| {
            let (a, b) = s.split_at(1);
            a.to_string() + &b.to_lowercase()
        };
        let want: Vec<String> =
            want.iter().map(|w| format!("Some({})", cap(w))).collect();
        let m = runtime(&doc, flags);
        assert_eq!(context_levels(&m, &packets, false), want, "{flags}");
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        let folds = flags.ends_with("most-severe");
        assert_eq!(rs.contains("lv = lv.max(o);"), folds, "{flags}");
        let falls = flags.ends_with("fall-through");
        assert_eq!(rs.contains("if lv == 0 && ("), falls, "{flags}");
        if have_cc() {
            let cs = c::emit(&g, "test.xtce", None).unwrap();
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
    // The readings differ on both a context and a default, and on two
    // contexts whose criteria may hold at once.
    let why = refused(&doc, "context-alarms:reject");
    assert!(why.contains("(contradictory 82)"), "{why}");
    assert_default_rejects(&doc, "context-alarms");
    let one = context_alarm("==", "", "WarningRange", 10, 20);
    let why = refused(&context_doc(&one, watch), "context-alarms:reject");
    assert!(why.contains("a ContextAlarm and a DefaultAlarm"), "{why}");
    let why = refused(&context_doc(&both, ""), "context-alarms:reject");
    assert!(why.contains("context alarms 1 and 2 may hold"), "{why}");
    // Contexts on M == 1 and M == 2, or M == 1 and M != 1, can't both
    // hold, and a context alone has no default to go on to.
    let two = context_alarm("==", "", "WarningRange", 10, 20)
        + &context_alarm("==", "", "CriticalRange", 15, 30)
            .replace(r#"value="1""#, r#"value="2""#);
    let not = context_alarm("==", "", "WarningRange", 10, 20)
        + &context_alarm("!=", "", "CriticalRange", 15, 30);
    for ok in [two, not, one] {
        generated(&context_doc(&ok, ""), "context-alarms:reject");
    }
}

#[test]
fn context_alarms_keep_the_persistence_of_the_level_given() {
    // Contradictory 82, monitored: under most-severe, the first context's
    // warning needs two samples in a row, though the second context's,
    // which raises nothing, would need one; under fall-through the
    // first context raises nothing and the default's warning needs one,
    // though the first's would need two.
    let most =
        context_alarm("==", r#"minViolations="2""#, "WarningRange", 10, 20)
            + &context_alarm("&gt;=", "", "CriticalRange", 30, 40);
    let doc = context_doc(&most, "");
    let m = runtime(&doc, "context-alarms:most-severe");
    let want = ["Some(Normal)", "Some(Warning)"];
    assert_eq!(context_levels(&m, &[[1, 12], [1, 12]], true), want);
    let fall =
        context_alarm("==", r#"minViolations="2""#, "WarningRange", 10, 20);
    let warn = r#"<DefaultAlarm><StaticAlarmRanges rangeForm="inside">
        <WarningRange minInclusive="0" maxInclusive="5"/>
        </StaticAlarmRanges></DefaultAlarm>"#;
    let doc = context_doc(&fall, warn);
    let m = runtime(&doc, "context-alarms:fall-through");
    let want = ["Some(Warning)", "Some(Warning)"];
    assert_eq!(context_levels(&m, &[[1, 3], [1, 3]], true), want);
    let script = r#"m = sat.AlarmMonitor()
for t in range(2):
    (_, level), = sat.P.decode(bytes([1, 3])).monitor(m, float(t))
    print(level.name)
"#;
    if let Some(got) = in_python(&doc, "context-alarms:fall-through", script) {
        assert_eq!(got, ["WARNING", "WARNING"]);
    }
    let doc = context_doc(&most, "");
    let script = r#"m = sat.AlarmMonitor()
for t in range(2):
    (_, level), = sat.P.decode(bytes([1, 12])).monitor(m, float(t))
    print(level.name)
"#;
    if let Some(got) = in_python(&doc, "context-alarms:most-severe", script) {
        assert_eq!(got, ["NORMAL", "WARNING"]);
    }
    if have_cc() {
        for flags in
            ["context-alarms:most-severe", "context-alarms:fall-through"]
        {
            let g = generated(&doc, flags);
            let cs = c::emit(&g, "test.xtce", None).unwrap();
            assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

/// A mission whose alarm on X has a context, M == 1, warning for X from
/// 10 to 20 with a minConformance of 3, and a default watching X from 0
/// to 5: incomplete 34's case, where the context has raised the alarm and
/// a sample in its limits comes.
///
/// # Returns
///
/// The document.
fn held_doc() -> String {
    let warn =
        context_alarm("==", r#"minConformance="3""#, "WarningRange", 10, 20);
    let watch = r#"<DefaultAlarm><StaticAlarmRanges rangeForm="inside">
        <WatchRange minInclusive="0" maxInclusive="5"/>
        </StaticAlarmRanges></DefaultAlarm>"#;
    context_doc(&warn, watch)
}

/// The packets [`held_doc`]'s tests send, each M and X: a warning in the
/// context, then three samples in its limits that the default watches.
const HELD_PACKETS: [[u8; 2]; 4] = [[1, 12], [1, 3], [1, 3], [1, 3]];

/// The `--resolve-open` values that reach incomplete 34, with a reading of
/// it.
///
/// # Arguments
///
/// * `reading` - The reading of context-held-alarm.
///
/// # Returns
///
/// The value.
fn held_flags(reading: &str) -> &'static str {
    Box::leak(
        format!(
            "context-alarms:fall-through,alarm-context-count:one-count,\
             context-held-alarm:{reading}"
        )
        .into(),
    )
}

#[test]
fn context_held_alarm_reject_refuses_where_the_readings_differ() {
    // Incomplete 34: refused by default, and by tcsxtce-0, which tcs-xtce
    // 0 had no fall-through to differ on.
    let doc = held_doc();
    for flags in [
        "context-alarms:fall-through,alarm-context-count:one-count",
        held_flags("reject"),
        held_flags("tcsxtce-0"),
    ] {
        let why = refused(&doc, flags);
        assert!(why.contains("(incomplete 34)"), "{flags}: {why}");
        assert!(why.contains("context alarm 1"), "{flags}: {why}");
        assert!(why.contains(r#"minConformance="3""#), "{flags}: {why}");
        assert!(why.contains("context-held-alarm:reject"), "{flags}: {why}");
    }
    let why = refused(&doc, held_flags("reject"));
    let msg = "one of its other resolutions, sample, alarm-state";
    assert!(why.contains(msg), "{why}");
    // The readings agree where a context can't hold the alarm past one
    // sample in limits, where nothing follows it, and where contexts
    // don't fall through.
    let once =
        context_alarm("==", r#"minConformance="1""#, "WarningRange", 10, 20);
    let last =
        context_alarm("==", r#"minConformance="3""#, "WarningRange", 10, 20);
    let off = context_alarm(
        "==",
        r#"minConformance="3" disabled="true""#,
        "WarningRange",
        10,
        20,
    );
    for doc in [context_doc(&once, WARN_0_5), context_doc(&last, "")] {
        generated(&doc, held_flags("reject"));
    }
    generated(
        &context_doc(&off, WARN_0_5),
        "context-alarms:fall-through,alarm-context-count:one-count,\
         alarm-disabled:chosen,context-held-alarm:reject",
    );
    let first = "context-alarms:first-active,alarm-context-count:one-count";
    generated(&doc, first);
    // A later context counts as following it, as a default does.
    let two = last.clone() + &context_alarm("!=", "", "WatchRange", 0, 5);
    let why = refused(&context_doc(&two, ""), held_flags("reject"));
    assert!(why.contains("(incomplete 34)"), "{why}");
}

#[test]
fn context_held_alarm_readings_in_the_run_time_codec() {
    // Under sample, each in-limits sample falls through to the default's
    // watch; under alarm-state the context's warning stands until its
    // third sample in limits, which then falls through. Unmonitored, a
    // sample's own level is the same under both.
    let doc = held_doc();
    for (reading, want) in [
        ("sample", ["Warning", "Watch", "Watch", "Watch"]),
        ("alarm-state", ["Warning", "Warning", "Warning", "Watch"]),
    ] {
        let flags = held_flags(reading);
        let m = runtime(&doc, flags);
        let want: Vec<String> =
            want.iter().map(|w| format!("Some({w})")).collect();
        assert_eq!(context_levels(&m, &HELD_PACKETS, true), want, "{flags}");
        let own =
            ["Some(Warning)", "Some(Watch)", "Some(Watch)", "Some(Watch)"];
        assert_eq!(context_levels(&m, &HELD_PACKETS, false), own, "{flags}");
    }
    // A sample out of the context's limits while it holds the alarm
    // falls through under neither reading, and the context's level is
    // the sample's own: a sample out of every range clears it at once
    // under sample, and only after three under alarm-state.
    let packets = [[1, 12], [1, 8], [1, 8], [1, 8]];
    for (reading, want) in [
        ("sample", ["Warning", "Normal", "Normal", "Normal"]),
        ("alarm-state", ["Warning", "Warning", "Warning", "Normal"]),
    ] {
        let flags = held_flags(reading);
        let m = runtime(&doc, flags);
        let want: Vec<String> =
            want.iter().map(|w| format!("Some({w})")).collect();
        assert_eq!(context_levels(&m, &packets, true), want, "{flags}");
    }
    // Held only while the context's criteria hold: with M != 1 the
    // default judges the sample whatever the context raised.
    let packets = [[1, 12], [0, 3]];
    let m = runtime(&doc, held_flags("alarm-state"));
    let want = ["Some(Warning)", "Some(Watch)"];
    assert_eq!(context_levels(&m, &packets, true), want);
}

#[test]
fn context_held_alarm_readings_in_generated_code() {
    let doc = held_doc();
    let script = r#"m = sat.AlarmMonitor()
for t, (mm, x) in enumerate(((1, 12), (1, 3), (1, 3), (1, 3))):
    (_, level), = sat.P.decode(bytes([mm, x])).monitor(m, float(t))
    print(level.name)
"#;
    let main = r#"#include <stdio.h>

static const char* const names[] = {
	"NORMAL", "WATCH", "WARNING", "DISTRESS", "CRITICAL", "SEVERE"
};

int main(void) {
	static const sat_P ps[] = {{1, 12}, {1, 3}, {1, 3}, {1, 3}};
	sat_AlarmMonitor m;
	sat_AlarmMonitor_init(&m);
	for (size_t i = 0; i < sizeof ps / sizeof ps[0]; i++) {
		xtce_pk_alarm out[sat_P_ALARMS];
		xtce_pk_error err;
		size_t n = 0;
		if (sat_P_monitor(&ps[i], &m, (double)i, out, &n, &err) != 0)
			return 1;
		printf("%s\n", names[out[0].level]);
	}
	return 0;
}
"#;
    for (reading, want) in [
        ("sample", ["WARNING", "WATCH", "WATCH", "WATCH"]),
        ("alarm-state", ["WARNING", "WARNING", "WARNING", "WATCH"]),
    ] {
        let flags = held_flags(reading);
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, want, "{flags}");
        }
        let g = generated(&doc, flags);
        let held = reading == "alarm-state";
        let rs = rust::emit(&g, "test.xtce", true);
        assert_eq!(rs.contains("stop = s.holds(0, 3);"), held, "{flags}");
        assert_eq!(rs.contains("s.update_from(lv, mv, mc, arm)"), held);
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let hold = "stop = xtce_pk_alarm_holds(s, 0, 3);";
        assert_eq!(cs.contains(hold), held, "{flags}");
        if let Some(out) = run_c(&cs, main) {
            let got: Vec<&str> = out.lines().collect();
            assert_eq!(got, want, "{flags}");
        }
    }
}

/// A DefaultAlarm raising a warning for X from 0 to 5.
const WARN_0_5: &str = r#"<DefaultAlarm><StaticAlarmRanges rangeForm="inside">
    <WarningRange minInclusive="0" maxInclusive="5"/>
    </StaticAlarmRanges></DefaultAlarm>"#;

/// Checks the level of X in each of some packets of a [`context_doc`]
/// mission under some resolutions, with the run-time codec, its monitor,
/// the generated Python and the generated C, run; and that the
/// generated Rust and C say where a disabled definition gives no alarm.
///
/// # Arguments
///
/// * `doc`     - The mission.
/// * `flags`   - The resolutions.
/// * `packets` - Each packet's M and X.
/// * `want`    - Each level's name, such as `NORMAL`.
///
/// # Panics
///
/// If any of them gives another level.
fn assert_context_levels(
    doc: &str,
    flags: &'static str,
    packets: &[[u8; 2]],
    want: &[&str],
) {
    let cap = |s: &str| {
        let (a, b) = s.split_at(1);
        format!("Some({a}{})", b.to_lowercase())
    };
    let some: Vec<String> = want.iter().map(|w| cap(w)).collect();
    let m = runtime(doc, flags);
    assert_eq!(context_levels(&m, packets, false), some, "{flags}");
    // Monitored alone, each packet's level is the same.
    for (p, w) in packets.iter().zip(&some) {
        assert_eq!(
            context_levels(&m, &[*p], true),
            std::slice::from_ref(w),
            "{flags}"
        );
    }
    let list: Vec<String> =
        packets.iter().map(|[m, x]| format!("({m}, {x})")).collect();
    let script = format!(
        "for m, x in ({},):\n    (_, level), = \
         sat.P.decode(bytes([m, x])).alarms()\n    print(level.name)\n",
        list.join(", ")
    );
    if let Some(got) = in_python(doc, flags, &script) {
        assert_eq!(got, want, "{flags}");
    }
    let g = generated(doc, flags);
    let rs = rust::emit(&g, "test.xtce", true);
    assert!(rs.contains("// Disabled: no alarm is active."), "{flags}");
    if have_cc() {
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        assert!(cs.contains("/* Disabled: no alarm is active. */"));
        assert_compiles(&cs, &["c", "c++"]);
        let levels: Vec<String> =
            want.iter().map(|w| format!("XTCE_PK_{w}")).collect();
        assert_eq!(c_levels(&cs, packets), levels, "{flags}");
    }
}

/// Builds a generated header's packet P from each of some M and X
/// values, compiled as C, linked with `cpp/build/libtcsxtce.a` and run,
/// and gives the level its alarms give X.
///
/// # Arguments
///
/// * `code`    - The header, of a [`context_doc`] mission.
/// * `packets` - Each packet's M and X.
///
/// # Returns
///
/// Each level, as the name of its constant, such as `XTCE_PK_NORMAL`.
///
/// # Panics
///
/// If the program doesn't build or run.
fn c_levels(code: &str, packets: &[[u8; 2]]) -> Vec<String> {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("sat.h"), code).unwrap();
    let rows: Vec<String> = packets
        .iter()
        .map(|[m, x]| format!("{{{m}, {x}}}"))
        .collect();
    let main = format!(
        r#"#include <stdio.h>
#include "sat.h"

static const char* const names[] = {{
	"XTCE_PK_NORMAL", "XTCE_PK_WATCH", "XTCE_PK_WARNING",
	"XTCE_PK_DISTRESS", "XTCE_PK_CRITICAL", "XTCE_PK_SEVERE"
}};

int main(void) {{
	static const sat_P ps[] = {{{}}};
	for (size_t i = 0; i < sizeof ps / sizeof ps[0]; i++) {{
		xtce_pk_alarm out[sat_P_ALARMS];
		size_t n = 0;
		if (sat_P_alarms(&ps[i], out, &n, NULL) != 0 || n != 1)
			return 1;
		printf("%s\n", names[out[0].level]);
	}}
	return 0;
}}
"#,
        rows.join(", ")
    );
    std::fs::write(d.path().join("main.c"), main).unwrap();
    let exe = d.path().join("levels");
    let include = format!("-I{}", support::top().join("cpp/include").display());
    // libtcsxtce, the packet runtime the header's functions call.
    let lib = support::top().join("cpp/build/libtcsxtce.a");
    assert!(
        lib.exists(),
        "{} is missing: run `make -C cpp tcsxtce-lib` first",
        lib.display()
    );
    let out = std::process::Command::new("cc")
        .args(["-std=c11", "-Wall", "-Wextra", "-Werror", &include, "-o"])
        .arg(&exe)
        .arg(d.path().join("main.c"))
        .arg(&lib)
        .arg("-lm")
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    let out = std::process::Command::new(&exe).output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn a_disabled_context_whose_match_holds_gives_no_alarm() {
    // The XTCE 1.3 schema's annotation of disabled: once a disabled
    // alarm matches, neither the later contexts nor the default are
    // tried, and the parameter has no alarm. M == 1 (SAFE) is disabled,
    // and the default warns for X from 0 to 5: X = 3 in SAFE gives no
    // alarm under every reading of contradictory 82, and a warning
    // otherwise. fall-through went on to the default.
    let off = context_alarm("==", r#"disabled="true""#, "WarningRange", 9, 9);
    let doc = context_doc(&off, WARN_0_5);
    let packets = [[1, 3], [0, 3], [1, 12]];
    let want = ["NORMAL", "WARNING", "NORMAL"];
    for flags in [
        "context-alarms:first-active,alarm-disabled:chosen",
        "context-alarms:most-severe,alarm-disabled:chosen",
        "context-alarms:fall-through,alarm-disabled:chosen",
    ] {
        assert_context_levels(&doc, flags, &packets, &want);
    }
    // Under reached, the search reaches the disabled context first, so
    // no alarm is active even outside SAFE.
    let want = ["NORMAL", "NORMAL", "NORMAL"];
    for flags in [
        "context-alarms:first-active,alarm-disabled:reached",
        "context-alarms:most-severe,alarm-disabled:reached",
        "context-alarms:fall-through,alarm-disabled:reached",
    ] {
        assert_context_levels(&doc, flags, &packets, &want);
    }
    // So the readings of contradictory 82 agree, and reject takes it.
    generated(&doc, "context-alarms:reject,alarm-disabled:chosen");
    // A disabled context before another that may hold at once is read
    // alike too, but not after it.
    let crit = context_alarm("&gt;=", "", "CriticalRange", 0, 30);
    generated(
        &context_doc(&(off.clone() + &crit), ""),
        "context-alarms:reject,alarm-disabled:chosen",
    );
    let why = refused(
        &context_doc(&(crit + &off), ""),
        "context-alarms:reject,alarm-disabled:chosen",
    );
    assert!(why.contains("(contradictory 82)"), "{why}");
}

/// The ways of reading an alarm's contexts (contradictory 82) that
/// [`context_none_active`]'s tests read each case with, with a reading of
/// incomplete 42 added by [`none_flags`].
const CONTEXT_MODES: [&str; 4] = [
    "context-alarms:first-active",
    "context-alarms:most-severe",
    "context-alarms:fall-through",
    "context-alarms:fall-through,context-held-alarm:alarm-state",
];

/// The `--resolve-open` values of a way of reading an alarm's contexts,
/// with a reading of context-none-active and alarm-disabled:chosen, so
/// that a disabled context applies only where its criteria hold.
///
/// # Arguments
///
/// * `mode`    - One of [`CONTEXT_MODES`].
/// * `reading` - The reading of context-none-active.
///
/// # Returns
///
/// The value.
fn none_flags(mode: &str, reading: &str) -> &'static str {
    Box::leak(
        format!("{mode},alarm-disabled:chosen,context-none-active:{reading}")
            .into(),
    )
}

/// Checks the level of X in each of a run of packets of a
/// [`context_doc`] mission, each judged alone and monitored over the run,
/// with the run-time codec, the generated Python and the generated C,
/// run.
///
/// # Arguments
///
/// * `doc`     - The mission.
/// * `flags`   - The resolutions.
/// * `packets` - Each packet's M and X.
/// * `alone`   - Each level judged alone: a name such as `NORMAL`, or
///               `NONE` for no level.
/// * `live`    - Each level as a monitor gives it.
///
/// # Panics
///
/// If any of them gives another level.
fn assert_none_levels(
    doc: &str,
    flags: &'static str,
    packets: &[[u8; 2]],
    alone: &[&str],
    live: &[&str],
) {
    let debug = |w: &[&str]| -> Vec<String> {
        w.iter()
            .map(|s| match *s {
                "NONE" => "None".to_string(),
                s => {
                    let (a, b) = s.split_at(1);
                    format!("Some({a}{})", b.to_lowercase())
                }
            })
            .collect()
    };
    let m = runtime(doc, flags);
    assert_eq!(context_levels(&m, packets, false), debug(alone), "{flags}");
    assert_eq!(context_levels(&m, packets, true), debug(live), "{flags}");
    let list: Vec<String> =
        packets.iter().map(|[m, x]| format!("({m}, {x})")).collect();
    let script = format!(
        "def name(level):\n    return 'NONE' if level is None else \
         level.name\nmon = sat.AlarmMonitor()\nfor t, (m, x) in \
         enumerate(({},)):\n    p = sat.P.decode(bytes([m, x]))\n    \
         (_, a), = p.alarms()\n    (_, b), = p.monitor(mon, float(t))\n    \
         print(name(a), name(b))\n",
        list.join(", ")
    );
    let want: Vec<String> = alone
        .iter()
        .zip(live)
        .map(|(a, b)| format!("{a} {b}"))
        .collect();
    if let Some(got) = in_python(doc, flags, &script) {
        assert_eq!(got, want, "{flags}");
    }
    let g = generated(doc, flags);
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    let rows: Vec<String> = packets
        .iter()
        .map(|[m, x]| format!("{{{m}, {x}}}"))
        .collect();
    let main = format!(
        r#"static const char* name(int level) {{
	static const char* const names[] = {{
		"NORMAL", "WATCH", "WARNING", "DISTRESS", "CRITICAL", "SEVERE"
	}};
	return level < 0 ? "NONE" : names[level];
}}

int main(void) {{
	static const sat_P ps[] = {{{}}};
	sat_AlarmMonitor m;
	sat_AlarmMonitor_init(&m);
	for (size_t i = 0; i < sizeof ps / sizeof ps[0]; i++) {{
		xtce_pk_alarm a[sat_P_ALARMS];
		xtce_pk_alarm b[sat_P_ALARMS];
		xtce_pk_error err;
		size_t n = 0;
		if (sat_P_alarms(&ps[i], a, &n, &err) != 0 || n != 1)
			return 1;
		n = 0;
		if (sat_P_monitor(&ps[i], &m, (double)i, b, &n, &err) != 0
				|| n != 1)
			return 1;
		printf("%s %s\n", name(a[0].level), name(b[0].level));
	}}
	return 0;
}}
"#,
        rows.join(", ")
    );
    if let Some(out) = run_c(&cs, &main) {
        let got: Vec<&str> = out.lines().collect();
        assert_eq!(got, want, "{flags}");
    }
}

#[test]
fn context_none_active_reject_refuses_where_the_readings_differ() {
    // Incomplete 42: a context alarm and no DefaultAlarm, where the
    // context's criteria may fail, is refused by default, and taken by
    // tcsxtce-0, which gave the level normal.
    let one =
        context_alarm("==", r#"minConformance="2""#, "WarningRange", 10, 20);
    let doc = context_doc(&one, "");
    let why = refused(&doc, "context-none-active:reject");
    assert!(why.contains("(incomplete 42)"), "{why}");
    assert!(why.contains("no DefaultAlarm"), "{why}");
    let msg = "one of its other resolutions, normal, no-level";
    assert!(why.contains(msg), "{why}");
    assert_default_rejects(&doc, "context-none-active");
    // Contexts that compare M with 1 by == and by != always match, so
    // the readings agree; ranges that cover every value aren't found.
    let not = one.clone() + &context_alarm("!=", "", "CriticalRange", 15, 30);
    generated(&context_doc(&not, ""), "context-none-active:reject");
    let ranges = context_alarm("&lt;", "", "WarningRange", 10, 20)
        + &context_alarm("&gt;=", "", "CriticalRange", 15, 30);
    let why = refused(&context_doc(&ranges, ""), "context-none-active:reject");
    assert!(why.contains("(incomplete 42)"), "{why}");
    // A DefaultAlarm applies where no context does, and under
    // alarm-disabled:reached a disabled context stands for one.
    generated(&context_doc(&one, WARN_0_5), "context-none-active:reject");
    let off = context_alarm("==", r#"disabled="true""#, "WarningRange", 9, 9);
    generated(
        &context_doc(&off, ""),
        "alarm-disabled:reached,context-none-active:reject",
    );
}

#[test]
fn context_none_active_readings() {
    // Incomplete 42, under every reading of contradictory 82, in the
    // run-time codec and the generated Python and C: a warning in the
    // context, M == 1, whose minConformance is 2; a sample no context
    // judges, M == 0; and two samples in the context's limits. Under
    // normal the sample no context judges is normal, and clears the
    // warning at once; under no-level it has no level and isn't
    // counted, so the context's two samples in its limits clear it.
    let one =
        context_alarm("==", r#"minConformance="2""#, "WarningRange", 10, 20);
    let doc = context_doc(&one, "");
    let packets = [[1, 12], [0, 3], [1, 3], [1, 3]];
    for mode in CONTEXT_MODES {
        assert_none_levels(
            &doc,
            none_flags(mode, "normal"),
            &packets,
            &["WARNING", "NORMAL", "NORMAL", "NORMAL"],
            &["WARNING", "NORMAL", "NORMAL", "NORMAL"],
        );
        assert_none_levels(
            &doc,
            none_flags(mode, "no-level"),
            &packets,
            &["WARNING", "NONE", "NORMAL", "NORMAL"],
            &["WARNING", "NONE", "WARNING", "NORMAL"],
        );
    }
    // A context whose criteria hold is in effect whatever it gives:
    // under no-level, a disabled one, M == 1, gives no alarm, the level
    // normal, and one that raises nothing, M == 2, normal too; only
    // M == 0 meets no context.
    let off = context_alarm("==", r#"disabled="true""#, "WarningRange", 9, 9)
        + &context_alarm("==", "", "WarningRange", 10, 20)
            .replace(r#"value="1""#, r#"value="2""#);
    let doc = context_doc(&off, "");
    let packets = [[1, 12], [2, 12], [2, 3], [0, 12]];
    let want = ["NORMAL", "WARNING", "NORMAL", "NONE"];
    for mode in CONTEXT_MODES {
        let flags = none_flags(mode, "no-level");
        assert_none_levels(&doc, flags, &packets, &want, &want);
    }
}

#[test]
fn under_most_severe_a_disabled_context_whose_match_holds_wins() {
    // A critical when M >= 1 and X is 0 to 30, and M == 1 disabled: in
    // SAFE (M = 1) both match and there is no alarm, though the other
    // raises a critical; with M = 2 only the critical one matches.
    // most-severe took the critical.
    let crit = context_alarm("&gt;=", "", "CriticalRange", 0, 30);
    let off = context_alarm("==", r#"disabled="true""#, "WarningRange", 9, 9);
    let packets = [[1, 3], [2, 3], [0, 3]];
    for list in [crit.clone() + &off, off.clone() + &crit] {
        let doc = context_doc(&list, "");
        let flags = "context-alarms:most-severe,alarm-disabled:chosen";
        let want = ["NORMAL", "CRITICAL", "NORMAL"];
        assert_context_levels(&doc, flags, &packets, &want);
        // Under reached, the search reaches every context, so the
        // disabled one disables the alarm whether or not it holds.
        let flags = "context-alarms:most-severe,alarm-disabled:reached";
        let want = ["NORMAL", "NORMAL", "NORMAL"];
        assert_context_levels(&doc, flags, &packets, &want);
        // reject refuses it, as the two differ.
        let why =
            refused(&doc, "context-alarms:most-severe,alarm-disabled:reject");
        assert!(why.contains("(ambiguous 14)"), "{why}");
        let offer = "give alarm-disabled one of its other resolutions";
        assert!(why.contains(offer), "{why}");
    }
}

#[test]
fn a_disabled_context_clears_a_monitored_alarm_at_once() {
    // No alarm is active where a disabled definition applies, so its
    // minConformance doesn't hold a level raised before: the default's
    // warning clears with the first sample in SAFE. It took three.
    let off = context_alarm(
        "==",
        r#"disabled="true" minConformance="3""#,
        "WarningRange",
        9,
        9,
    );
    let doc = context_doc(&off, WARN_0_5);
    let flags = "context-alarms:first-active,alarm-disabled:chosen,\
                 alarm-context-count:one-count";
    let m = runtime(&doc, flags);
    let got = context_levels(&m, &[[0, 3], [1, 3], [1, 3]], true);
    assert_eq!(got, ["Some(Warning)", "Some(Normal)", "Some(Normal)"]);
    let script = r#"m = sat.AlarmMonitor()
for t, mode in enumerate((0, 1, 1)):
    (_, level), = sat.P.decode(bytes([mode, 3])).monitor(m, float(t))
    print(level.name)
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["WARNING", "NORMAL", "NORMAL"]);
    }
}

#[test]
fn alarm_context_counts() {
    // Contradictory 83: whether a run of samples counted towards
    // minViolations or minConformance carries across a change of
    // context. The readings differ only where an alarm has more than one
    // definition and one of them counts more than one sample.
    let flags = "context-alarms:first-active,alarm-context-count:reject";
    let kept = "context-alarms:first-active,alarm-context-count:one-count";
    let counted =
        context_alarm("==", r#"minViolations="2""#, "WarningRange", 10, 20);
    let conform =
        context_alarm("==", r#"minConformance="3""#, "WarningRange", 10, 20);
    let plain = context_alarm("==", "", "WarningRange", 10, 20);
    let other = context_alarm("!=", "", "CriticalRange", 15, 30);
    let warn = r#"<DefaultAlarm><StaticAlarmRanges rangeForm="inside">
        <WarningRange minInclusive="0" maxInclusive="5"/>
        </StaticAlarmRanges></DefaultAlarm>"#;
    let counted_default =
        warn.replace("<DefaultAlarm>", r#"<DefaultAlarm minViolations="2">"#);
    for doc in [
        context_doc(&(counted.clone() + &other), ""),
        context_doc(&counted, warn),
        context_doc(&(plain.clone() + &conform), ""),
        context_doc(&plain, &counted_default),
    ] {
        let why = refused(&doc, flags);
        assert!(why.contains("(contradictory 83)"), "{why}");
        let offer = "give alarm-context-count its other resolution, one-count";
        assert!(why.contains(offer), "{why}");
        generated(&doc, kept);
        assert_default_rejects(&doc, "alarm-context-count");
    }
    // One definition, or several that each count one sample, are read
    // alike.
    for ok in [
        context_doc(&counted, ""),
        context_doc(&(plain.clone() + &other), ""),
        context_doc(&plain, warn),
    ] {
        generated(&ok, flags);
    }
}

/// Builds a document whose container P holds one float, V, calibrated by
/// a spline of order 1 through (0, 0) and (10, 20) that may extrapolate:
/// y = 2x between its points.
///
/// # Returns
///
/// The document.
fn spline_doc() -> String {
    container(
        r#"<FloatParameterType name="Line" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8" encoding="twosComplement">
            <DefaultCalibrator><SplineCalibrator order="1"
            extrapolate="true"><SplinePoint raw="0" calibrated="0"/>
            <SplinePoint raw="10" calibrated="20"/></SplineCalibrator>
            </DefaultCalibrator></IntegerDataEncoding>
            </FloatParameterType>"#,
        r#"<Parameter name="V" parameterTypeRef="Line"/>"#,
        r#"<ParameterRefEntry parameterRef="V"/>"#,
        "",
    )
}

#[test]
fn spline_extrapolate() {
    // Raw 5 is inside the points; -5 and 15 are outside them, where
    // end-segment extends y = 2x and clamp gives the end point's value.
    // Encoding 30, above the last point's 20, finds raw 15 by extending
    // the line, and is refused under clamp, as no raw value gives it.
    let doc = spline_doc();
    let why = refused(&doc, "spline-extrapolate:reject");
    assert!(
        why.contains("spline-extrapolate:reject rejects it"),
        "{why}"
    );
    assert!(why.contains("(incomplete 8)"), "{why}");
    assert_default_rejects(&doc, "spline-extrapolate");
    // A spline whose end segments are flat gives the same under both, so
    // it isn't refused.
    let flat = doc.replace(r#"order="1""#, r#"order="0""#);
    generated(&flat, "spline-extrapolate:reject");
    let script = r#"for h in ("05", "fb", "0f"):
    print(attempt(lambda: vals(sat.P.decode(bytes.fromhex(h)))[0]))
print(attempt(lambda: sat.P(v=30.0).to_bytes().hex()))
"#;
    // Encoding 30 needs the spline inverted (undefined 158).
    for (flags, below, above, encoded) in [
        (
            "spline-extrapolate:end-segment,calibrator-inverse:invert",
            "-10.0",
            "30.0",
            "0f",
        ),
        (
            "spline-extrapolate:clamp,calibrator-inverse:invert",
            "0.0",
            "20.0",
            "error Calibration",
        ),
    ] {
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["10.0", below, above, encoded], "{flags}");
        }
        let m = runtime(&doc, flags);
        let ps = ["/Sat/V".to_string()];
        let show = |h: &str| unpacked(&m, "/Sat/P", &unhex(h), &ps, debug);
        assert_eq!(show("05").unwrap(), ["Float(10.0)"], "{flags}");
        assert_eq!(show("fb").unwrap(), [format!("Float({below})")]);
        assert_eq!(show("0f").unwrap(), [format!("Float({above})")]);
        // The generated Rust and C clamp under clamp alone, and the C
        // compiles.
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let clamp = flags.contains(":clamp");
        assert_eq!(rs.contains("clamp(0.0_f64, 10.0_f64)"), clamp, "{flags}");
        assert_eq!(cs.contains("< 0.0 ? 0.0 :"), clamp, "{flags}");
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

/// Builds a document whose container P holds an 8-bit Mode, then V,
/// calibrated by y = 2x while Mode is 1, with no default calibrator, and
/// any further cases given.
///
/// # Arguments
///
/// * `more` - Further ContextCalibrator elements.
///
/// # Returns
///
/// The document.
fn no_default_doc(more: &str) -> String {
    container(
        &format!(
            r#"{}<FloatParameterType name="ByMode" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8"><ContextCalibratorList>
            <ContextCalibrator><ContextMatch><Comparison
            parameterRef="Mode" value="1"/></ContextMatch><Calibrator>
            <PolynomialCalibrator><Term coefficient="2" exponent="1"/>
            </PolynomialCalibrator></Calibrator></ContextCalibrator>{more}
            </ContextCalibratorList></IntegerDataEncoding>
            </FloatParameterType>"#,
            u(8)
        ),
        r#"<Parameter name="Mode" parameterTypeRef="U8"/><Parameter
            name="V" parameterTypeRef="ByMode"/>"#,
        r#"<ParameterRefEntry parameterRef="Mode"/><ParameterRefEntry
            parameterRef="V"/>"#,
        "",
    )
}

#[test]
fn context_no_match() {
    // With Mode 1 the context gives 2 x 3 = 6; with Mode 0 none matches,
    // and V is its raw value, 3, or refused. Encoding 3 with Mode 0 is
    // likewise sent as 3 or refused.
    let doc = no_default_doc("");
    let why = refused(&doc, "context-no-match:reject");
    assert!(why.contains("context-no-match:reject rejects it"), "{why}");
    assert!(why.contains("(undefined 94)"), "{why}");
    assert_default_rejects(&doc, "context-no-match");
    // Contexts for Mode == 1 and Mode != 1 always match, so the readings
    // agree.
    let ne = r#"<ContextCalibrator><ContextMatch><Comparison
        parameterRef="Mode" value="1" comparisonOperator="!="/>
        </ContextMatch><Calibrator><PolynomialCalibrator><Term
        coefficient="1" exponent="1"/></PolynomialCalibrator></Calibrator>
        </ContextCalibrator>"#;
    generated(&no_default_doc(ne), "context-no-match:reject");
    let script = r#"for h in ("0103", "0003"):
    print(attempt(lambda: vals(sat.P.decode(bytes.fromhex(h)))[1]))
print(attempt(lambda: sat.P(mode=0, v=3.0).to_bytes().hex()))
"#;
    for (flags, unmatched, encoded) in [
        ("context-no-match:raw", "3.0", "0003"),
        ("context-no-match:runtime-error", "error Calibration", ""),
    ] {
        let encoded = if encoded.is_empty() {
            unmatched
        } else {
            encoded
        };
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["6.0", unmatched, encoded], "{flags}");
        }
        let m = runtime(&doc, flags);
        let ps = ["/Sat/V".to_string()];
        let show = |h: &str| unpacked(&m, "/Sat/P", &unhex(h), &ps, debug);
        assert_eq!(show("0103").unwrap(), ["Float(6.0)"], "{flags}");
        match show("0003") {
            Ok(v) => assert_eq!(v, ["Float(3.0)"], "{flags}"),
            Err(e) => {
                assert!(unmatched.starts_with("error"), "{flags}: {e}");
                assert!(e.contains("calibration range"), "{flags}: {e}");
            }
        }
        // The generated Rust and C refuse it under runtime-error alone,
        // and the C compiles.
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let refuse = flags.ends_with("runtime-error");
        assert_eq!(rs.contains("PacketError::Calibration"), refuse, "{flags}");
        assert_eq!(cs.contains("XTCE_PK_CALIBRATION"), refuse, "{flags}");
        if support::have_cc() {
            support::assert_compiles(&cs, &["c", "c++"]);
        }
    }
}

/// Builds a document whose container P holds one boolean, S, in an
/// integer of a size, named ON and OFF.
///
/// # Arguments
///
/// * `bits` - The integer's size in bits.
///
/// # Returns
///
/// The document.
fn boolean_doc(bits: u32) -> String {
    container(
        &format!(
            r#"<BooleanParameterType name="Switch" oneStringValue="ON"
            zeroStringValue="OFF"><IntegerDataEncoding sizeInBits="{bits}"/>
            </BooleanParameterType>"#
        ),
        r#"<Parameter name="S" parameterTypeRef="Switch"/>"#,
        r#"<ParameterRefEntry parameterRef="S"/>"#,
        "",
    )
}

#[test]
fn unlisted_boolean_values() {
    // An 8-bit boolean can hold raw values other than 0 and 1, which
    // unlisted-enum:reject refuses: tcs-xtce before it covered booleans
    // took the document, and read a raw 2 as true.
    let doc = boolean_doc(8);
    let why = refused(&doc, "unlisted-enum:reject");
    assert!(why.contains("unlisted-enum:reject rejects it"), "{why}");
    assert!(why.contains("integer of 8 bits"), "{why}");
    assert!(why.contains("(undefined 13)"), "{why}");
    // A 1-bit boolean holds only 0 and 1.
    generated(&boolean_doc(1), "unlisted-enum:reject");
    // Raw 0 and 1 are false and true; raw 2 is refused under
    // runtime-error.
    let script = r#"for h in ("00", "01", "02"):
    print(attempt(lambda: vals(sat.P.decode(bytes.fromhex(h)))[0]))
"#;
    let flags = "unlisted-enum:runtime-error";
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, ["False", "True", "error InvalidValue"]);
    }
    let m = runtime(&doc, flags);
    let ps = ["/Sat/S".to_string()];
    let show = |h: &str| unpacked(&m, "/Sat/P", &unhex(h), &ps, debug);
    assert_eq!(show("00").unwrap(), ["Bool(false)"]);
    assert_eq!(show("01").unwrap(), ["Bool(true)"]);
    let e = show("02").unwrap_err();
    assert!(e.contains("not a value of its encoding"), "{e}");
    // The generated Rust and C refuse it, and the C compiles.
    let g = generated(&doc, flags);
    let rs = rust::emit(&g, "test.xtce", true);
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    assert!(rs.contains("1 => true"));
    assert!(cs.contains("XTCE_PK_INVALID_VALUE"));
    if support::have_cc() {
        support::assert_compiles(&cs, &["c", "c++"]);
    }
    // Under accept the run-time codec keeps a raw value other than 0 and
    // 1 as that integer, and encodes it back unchanged.
    let flags = "unlisted-enum:accept";
    for (bits, data) in [(8, "02"), (72, "000000000000000005")] {
        let doc = boolean_doc(bits);
        let m = runtime(&doc, flags);
        let slot = m.parameter(m.top(), "/Sat/S").unwrap();
        let node = m.container(m.top(), "/Sat/P").unwrap();
        let bytes = unhex(data);
        let mut scratch = m.scratch();
        m.unpack(node, &bytes, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let raw = if bits == 8 { 2 } else { 5 };
        assert_eq!(store.get(slot), Some(Datum::Int(raw)), "{bits}");
        let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(16);
        assert_eq!(m.pack(node, &store, &mut out).unwrap(), &bytes[..]);
        // A program may set one too, if the encoding holds it; 0 and 1 are
        // false and true.
        let mut store = m.store();
        store.set(slot, Datum::Int(1)).unwrap();
        assert_eq!(store.get(slot), Some(Datum::Bool(true)), "{bits}");
        store.set(slot, Datum::Int(7)).unwrap();
        assert_eq!(store.get(slot), Some(Datum::Int(7)), "{bits}");
        assert!(store.set(slot, Datum::Int(-1)).is_err(), "{bits}");
        // The generators refuse it, naming the flags, in the stable form
        // a tool may match, in each front end's terms.
        for lang in ["rust", "c", "python"] {
            let e = tcs_xtce::emit::generate(
                &generated(&doc, flags),
                "test.xtce",
                lang,
                false,
                None,
            )
            .unwrap_err();
            assert_generated_refusal(
                &e,
                "unlisted-enum:accept",
                "unlisted-enum:runtime-error",
            );
        }
    }
    let m = runtime(&boolean_doc(8), flags);
    let slot = m.parameter(m.top(), "/Sat/S").unwrap();
    assert!(m.store().set(slot, Datum::Int(256)).is_err());
    // A 1-bit boolean under accept holds only true and false, and its code
    // is generated.
    tcs_xtce::emit::generate(
        &generated(&boolean_doc(1), flags),
        "test.xtce",
        "rust",
        false,
        None,
    )
    .unwrap();
    // A boolean of more than 64 bits is checked too.
    let g = generated(&boolean_doc(72), "unlisted-enum:runtime-error");
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    assert!(cs.contains("raw.hi != 0 || raw.lo > 1u"));
    assert!(rust::emit(&g, "test.xtce", true).contains("1 => true"));
}

/// Checks that a generator's refusal of a reading only the run-time
/// codec reads has the stable form the manual gives, in the program's
/// terms and the library's.
///
/// # Arguments
///
/// * `e`       - The refusal.
/// * `reading` - The reading in force that the generated code doesn't
///               hold, as `P:R`.
/// * `relaxes` - The reading the refusal offers instead.
fn assert_generated_refusal(
    e: &tcs_xtce::emit::Error,
    reading: &str,
    relaxes: &str,
) {
    // The phrase is spelled out, not taken from the generator, as tools
    // match these words: changing them breaks this test.
    let cli = e.render(Spelling::CommandLine);
    let want =
        format!("--resolve-open {reading} isn't supported in generated code");
    assert!(cli.contains(&want), "{cli}");
    assert!(
        cli.contains(&format!("give --resolve-open {relaxes}")),
        "{cli}"
    );
    let lib = e.to_string();
    assert_eq!(lib, e.render(Spelling::Library));
    let want = format!(
        "Resolutions::parse([\"{reading}\"]) isn't supported in generated \
         code"
    );
    assert!(lib.contains(&want), "{lib}");
    assert!(
        lib.contains(&format!("give Resolutions::parse([\"{relaxes}\"])")),
        "{lib}"
    );
}

#[test]
fn boolean_value() {
    // A boolean's value is true or false, or the text ON or OFF; reject
    // refuses every boolean type.
    let doc = boolean_doc(1);
    let why = refused(&doc, "boolean-value:reject");
    assert!(why.contains("boolean-value:reject rejects it"), "{why}");
    assert!(why.contains("(ambiguous 22)"), "{why}");
    assert_default_rejects(&doc, "boolean-value");
    let node_of =
        |m: &dynxtce::Mission| m.container(m.top(), "/Sat/P").unwrap();
    for (flags, one, zero) in [
        (
            "boolean-value:boolean",
            Datum::Bool(true),
            Datum::Bool(false),
        ),
        ("boolean-value:string", Datum::Str("ON"), Datum::Str("OFF")),
    ] {
        let m = runtime(&doc, flags);
        let slot = m.parameter(m.top(), "/Sat/S").unwrap();
        let node = node_of(&m);
        for (h, want) in [("80", &one), ("00", &zero)] {
            let mut scratch = m.scratch();
            m.unpack(node, &unhex(h), &mut scratch).unwrap();
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            assert_eq!(store.get(slot).as_ref(), Some(want), "{flags} {h}");
            // What it decodes to packs back to the same bits.
            let mut store = m.store();
            store.set(slot, *want).unwrap();
            let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(4);
            assert_eq!(m.pack(node, &store, &mut out).unwrap(), &unhex(h)[..]);
        }
        let generated_ok = tcs_xtce::emit::generate(
            &generated(&doc, flags),
            "test.xtce",
            "rust",
            false,
            None,
        );
        if flags.ends_with("string") {
            let mut store = m.store();
            // Only the type's two strings are its values.
            assert!(store.set(slot, Datum::Str("on")).is_err());
            let e = store.set(slot, Datum::Bool(true)).unwrap_err();
            assert!(e.to_string().contains("string values"), "{e}");
            // A value of the type alone isn't decoded as text yet.
            let ty = m.slot_type(slot);
            let mut space = m.value_space(&ty);
            let mut out = [Datum::Int(0)];
            let e = m.decode(&ty, &[0x80], &mut space, &mut out).unwrap_err();
            let e = m.describe(&e);
            assert!(e.contains("boolean-value:boolean"), "{e}");
            // Nor do the generators write it yet.
            assert_generated_refusal(
                &generated_ok.unwrap_err(),
                "boolean-value:string",
                "boolean-value:boolean",
            );
        } else {
            assert!(generated_ok.is_ok(), "{flags}");
        }
    }
}

/// The numbers that overflow a double, each with the infinity
/// `double-overflow:infinity` reads it as: `1.8E308` is past the largest
/// double, about 1.797E308, by more than half a unit in its last place.
const OVERFLOWING: [(&str, f64); 3] = [
    ("1E400", f64::INFINITY),
    ("-1E400", f64::NEG_INFINITY),
    ("1.8E308", f64::INFINITY),
];

/// Numbers that don't overflow a double, each with its value: read so
/// under every resolution of `double-overflow`.
const NOT_OVERFLOWING: [(&str, f64); 3] = [
    ("1.7E308", 1.7E308),
    ("INF", f64::INFINITY),
    ("-INF", f64::NEG_INFINITY),
];

/// Builds a document whose packet P holds R, an 8-bit raw value that a
/// polynomial calibrator multiplies by a coefficient, as an attribute.
///
/// # Arguments
///
/// * `coefficient` - The coefficient, as written.
///
/// # Returns
///
/// The document.
fn overflow_attribute(coefficient: &str) -> String {
    container(
        &format!(
            r#"<FloatParameterType name="F"><IntegerDataEncoding
            sizeInBits="8"><DefaultCalibrator><PolynomialCalibrator><Term
            coefficient="{coefficient}" exponent="1"/></PolynomialCalibrator>
            </DefaultCalibrator></IntegerDataEncoding></FloatParameterType>"#
        ),
        r#"<Parameter name="R" parameterTypeRef="F"/>"#,
        r#"<ParameterRefEntry parameterRef="R"/>"#,
        "",
    )
}

/// Builds a document whose packet P holds F, a 64-bit float, and then G,
/// an 8-bit integer there only when F equals a value, a literal.
///
/// # Arguments
///
/// * `value` - The value, as written.
///
/// # Returns
///
/// The document.
fn overflow_literal(value: &str) -> String {
    container(
        &format!(
            r#"<FloatParameterType name="D"><FloatDataEncoding
            sizeInBits="64"/></FloatParameterType>{}"#,
            u(8)
        ),
        r#"<Parameter name="F" parameterTypeRef="D"/>
        <Parameter name="G" parameterTypeRef="U8"/>"#,
        &format!(
            r#"<ParameterRefEntry parameterRef="F"/>
            <ParameterRefEntry parameterRef="G"><IncludeCondition><Comparison
            parameterRef="F" value="{value}"/></IncludeCondition>
            </ParameterRefEntry>"#
        ),
        "",
    )
}

/// Reads a document into the run-time codec, with resolutions, where it
/// must be refused.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - A `--resolve-open` value.
///
/// # Returns
///
/// Why it is refused.
///
/// # Panics
///
/// If it is read.
fn runtime_refused(text: &str, flags: &'static str) -> String {
    let given = std::iter::once(xtce::TCSXTCE_0).chain(options(flags).resolve);
    let r = Resolutions::parse(given).unwrap();
    match dynxtce::Mission::read_from_with(numbered([text.as_bytes()]), &r) {
        Ok(_) => panic!("{flags}: read, but should be refused"),
        Err(e) => e.render(Spelling::CommandLine),
    }
}

/// Checks that a refusal of an overflowing number says what it is, that
/// it is too large, and the resolution that reads it.
///
/// # Arguments
///
/// * `got`  - The refusal.
/// * `text` - The number, as written.
fn says_overflow(got: &str, text: &str) {
    assert!(
        got.contains(&format!("'{text}'"))
            && got.contains("beyond the largest 64-bit float (about 1.8E308)")
            && got.contains("(undefined 99)")
            && got.contains("--resolve-open double-overflow:reject")
            && got.contains("its other resolution, infinity"),
        "{got}"
    );
}

/// Generates a document's code in every language, with resolutions,
/// and checks that the C compiles as C and C++, and the Python runs a
/// script; the generators once panicked on an infinite constant
/// ("non-finite constant inf") rather than naming it.
///
/// # Arguments
///
/// * `text`   - The document.
/// * `flags`  - A `--resolve-open` value.
/// * `script` - What the Python runs after the prelude.
///
/// # Returns
///
/// What the script printed, a line an item, or `None` if there is no
/// Python to run it.
fn emitted_everywhere(
    text: &str,
    flags: &'static str,
    script: &str,
) -> Option<Vec<String>> {
    let m = generated(text, flags);
    rust::emit(&m, "test.xtce", true);
    rust::emit(&m, "test.xtce", false);
    let code = c::emit(&m, "test.xtce", None).unwrap();
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
    in_python(text, flags, script)
}

#[test]
fn double_overflow_in_an_attribute() {
    let names = ["/Sat/R".to_string()];
    for (text, inf) in OVERFLOWING {
        let doc = overflow_attribute(text);
        // Refused by default, as the document is read.
        let e = Document::read_at(doc.as_bytes(), None, &Default::default())
            .map(|_| ())
            .unwrap_err()
            .render(Spelling::CommandLine);
        says_overflow(&e, text);
        assert!(e.contains("attribute coefficient on <Term>"), "{e}");
        let got = runtime_refused(&doc, "double-overflow:reject");
        says_overflow(&got, text);
        // Read as an infinity of its sign.
        let rm = runtime(&doc, "double-overflow:infinity");
        let got = unpacked(&rm, "/Sat/P", &[1], &names, debug).unwrap();
        assert_eq!(got, [debug(&Datum::Float(inf))], "{text}");
        let script = "print(sat.P.decode(bytes([1])).r_)\n";
        let got = emitted_everywhere(&doc, "double-overflow:infinity", script);
        if let Some(got) = got {
            assert_eq!(got, [format!("{inf}")], "{text}");
        }
    }
    for (text, x) in NOT_OVERFLOWING {
        let doc = overflow_attribute(text);
        for flags in ["double-overflow:reject", "double-overflow:infinity"] {
            let rm = runtime(&doc, flags);
            let got = unpacked(&rm, "/Sat/P", &[1], &names, debug).unwrap();
            assert_eq!(got, [debug(&Datum::Float(x))], "{text} {flags}");
            emitted_everywhere(&doc, flags, "");
        }
    }
}

#[test]
fn double_overflow_in_a_comparison() {
    let names = ["/Sat/G".to_string()];
    for (text, inf) in OVERFLOWING {
        let doc = overflow_literal(text);
        let got = refused(&doc, "double-overflow:reject");
        says_overflow(&got, text);
        let got = runtime_refused(&doc, "double-overflow:reject");
        says_overflow(&got, text);
        // Read as an infinity of its sign, which F equals.
        let rm = runtime(&doc, "double-overflow:infinity");
        let mut packet = inf.to_be_bytes().to_vec();
        packet.push(5);
        let got = unpacked(&rm, "/Sat/P", &packet, &names, debug).unwrap();
        assert_eq!(got, [debug(&Datum::Int(5))], "{text}");
        let script = format!(
            "print(sat.P.decode(bytes.fromhex(\"{}05\")).g)\n",
            hex(&inf.to_be_bytes())
        );
        let got = emitted_everywhere(&doc, "double-overflow:infinity", &script);
        if let Some(got) = got {
            assert_eq!(got, ["5"], "{text}");
        }
    }
    for (text, x) in NOT_OVERFLOWING {
        let doc = overflow_literal(text);
        for flags in ["double-overflow:reject", "double-overflow:infinity"] {
            let rm = runtime(&doc, flags);
            let mut packet = x.to_be_bytes().to_vec();
            packet.push(5);
            let got = unpacked(&rm, "/Sat/P", &packet, &names, debug);
            assert_eq!(got.unwrap(), [debug(&Datum::Int(5))], "{text}");
            emitted_everywhere(&doc, flags, "");
        }
    }
}

/// A container P of three 8-bit entries, A, B and C, listed in that
/// order, each placed from the container's start: A at bit `a`, B at bit
/// `b` and C at bit `c`.
///
/// # Arguments
///
/// * `a` - A's location in bits.
/// * `b` - B's.
/// * `c` - C's.
///
/// # Returns
///
/// The document.
fn placed(a: u32, b: u32, c: u32) -> String {
    let entry = |n: &str, at: u32| {
        format!(
            r#"<ParameterRefEntry parameterRef="{n}">
            <LocationInContainerInBits referenceLocation="containerStart">
            <FixedValue>{at}</FixedValue></LocationInContainerInBits>
            </ParameterRefEntry>"#
        )
    };
    container(
        &u(8),
        r#"<Parameter name="A" parameterTypeRef="U8"/>
           <Parameter name="B" parameterTypeRef="U8"/>
           <Parameter name="C" parameterTypeRef="U8"/>"#,
        &(entry("A", a) + &entry("B", b) + &entry("C", c)),
        "",
    )
}

#[test]
fn unused_bits_lets_a_later_entry_fill_a_gap() {
    // A at 0, B at 16 and C back at 8, then B at 8, A at 0 and C at 16:
    // every bit belongs to an entry, whatever their order, so neither
    // reject nor must-be-zero finds unused bits.
    for doc in [placed(0, 16, 8), placed(8, 0, 16)] {
        let reject = "overlap:overwrite,unused-bits:reject";
        generated(&doc, reject);
        let zero = "overlap:overwrite,unused-bits:must-be-zero";
        let m = runtime(&doc, zero);
        let none: [String; 0] = [];
        unpacked(&m, "/Sat/P", &[0x11, 0x22, 0x33], &none, debug).unwrap();
        let script = r#"print(vals(sat.P.decode(bytes.fromhex("112233"))))
"#;
        if let Some(got) = in_python(&doc, zero, script) {
            assert_eq!(got.len(), 1, "{got:?}");
            assert!(!got[0].contains("error"), "{got:?}");
        }
    }
    // A gap no entry fills is still found: A at 0, B at 16, C at 24.
    let gap = placed(0, 16, 24);
    let got = refused(&gap, "overlap:overwrite,unused-bits:reject");
    assert!(got.contains("unused-bits"), "{got}");
    let zero = "overlap:overwrite,unused-bits:must-be-zero";
    let m = runtime(&gap, zero);
    let none: [String; 0] = [];
    let e = unpacked(&m, "/Sat/P", &[1, 0x22, 2, 3], &none, debug);
    assert!(e.unwrap_err().contains("aren't zero"));
    unpacked(&m, "/Sat/P", &[1, 0, 2, 3], &none, debug).unwrap();
}

#[test]
fn unused_bits_lets_an_included_container_fill_a_gap() {
    // Inner, X and Y, brought in at bit 0 by a ContainerRefEntry listed
    // after H, which is placed at bit 16: no bit is left over.
    let doc = mission(
        &format!(
            r#"<ParameterTypeSet>{}</ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="U8"/>
            <Parameter name="Y" parameterTypeRef="U8"/>
            <Parameter name="H" parameterTypeRef="U8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="Inner"><EntryList>
            <ParameterRefEntry parameterRef="X"/>
            <ParameterRefEntry parameterRef="Y"/></EntryList>
            </SequenceContainer><SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="H">
            <LocationInContainerInBits referenceLocation="containerStart">
            <FixedValue>16</FixedValue></LocationInContainerInBits>
            </ParameterRefEntry><ContainerRefEntry containerRef="Inner">
            <LocationInContainerInBits referenceLocation="containerStart">
            <FixedValue>0</FixedValue></LocationInContainerInBits>
            </ContainerRefEntry></EntryList></SequenceContainer>
            </ContainerSet>"#,
            u(8)
        ),
        "",
    );
    generated(&doc, "overlap:overwrite,unused-bits:reject");
    let m = runtime(&doc, "overlap:overwrite,unused-bits:must-be-zero");
    let none: [String; 0] = [];
    unpacked(&m, "/Sat/P", &[0x11, 0x22, 0x33], &none, debug).unwrap();
}

#[test]
fn unused_bits_takes_whole_byte_repeats_as_aligned() {
    // N, then A5 repeated N times with no offset: every entry is whole
    // bytes, however many repeats there are, so no bits follow the last
    // in its byte.
    let doc = repeated_fixed()
        .replace("<Offset><FixedValue>4</FixedValue></Offset>", "");
    assert!(!doc.contains("<Offset>"));
    generated(&doc, "unused-bits:reject");
    // With repeats 4 bits apart, bits may follow the last in its byte.
    let got = refused(&repeated_fixed(), "unused-bits:reject");
    assert!(got.contains("unused-bits"), "{got}");
}

/// Builds a document whose container P holds V, an 8-bit raw value
/// calibrated by a spline whose points are given as written.
///
/// # Arguments
///
/// * `attrs`  - The SplineCalibrator's attributes, such as `order="0"`.
/// * `points` - Each point's (raw, calibrated), in document order.
///
/// # Returns
///
/// The document.
fn point_order_doc(attrs: &str, points: &[(i32, i32)]) -> String {
    let pts: String = points
        .iter()
        .map(|(r, c)| format!(r#"<SplinePoint raw="{r}" calibrated="{c}"/>"#))
        .collect();
    container(
        &format!(
            r#"<FloatParameterType name="T" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><SplineCalibrator {attrs}>{pts}
            </SplineCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>"#
        ),
        r#"<Parameter name="V" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="V"/>"#,
        "",
    )
}

/// Decodes one-byte packets of a [`point_order_doc`] or [`term_doc`]
/// with the run-time codec, the generated Python run and the generated C
/// run, and checks that all give the values wanted.
///
/// # Arguments
///
/// * `doc`   - The document.
/// * `flags` - A `--resolve-open` value.
/// * `raws`  - The raw values decoded.
/// * `want`  - The engineering value of each, as Python prints it.
fn spline_values(doc: &str, flags: &'static str, raws: &[u8], want: &[&str]) {
    let m = runtime(doc, flags);
    let ps = ["/Sat/V".to_string()];
    for (r, w) in raws.iter().zip(want) {
        let got = unpacked(&m, "/Sat/P", &[*r], &ps, debug).unwrap();
        assert_eq!(got, [format!("Float({w})")], "{flags}: raw {r}");
    }
    let script = format!(
        "for r in {raws:?}:\n    print(attempt(lambda: \
         sat.P.decode(bytes([r])).v))\n"
    );
    if let Some(got) = in_python(doc, flags, &script) {
        assert_eq!(got, want, "{flags}");
    }
    let g = generated(doc, flags);
    let cs = c::emit(&g, "test.xtce", None).unwrap();
    let list: Vec<String> = raws.iter().map(u8::to_string).collect();
    let main = format!(
        "int main(void) {{\n\tstatic const uint8_t r[] = {{{}}};\n\
         \tfor (size_t i = 0; i < sizeof r; ++i) {{\n\t\tsat_P p;\n\
         \t\tif (sat_P_decode(&p, &r[i], 1, NULL) != 0)\n\t\t\treturn 1;\n\
         \t\tprintf(\"%.1f\\n\", p.v);\n\t}}\n\treturn 0;\n}}\n",
        list.join(", ")
    );
    if let Some(got) = run_c(&cs, &main) {
        let got: Vec<&str> = got.lines().collect();
        assert_eq!(got, want, "{flags}");
    }
    rust::emit(&g, "test.xtce", true);
}

#[test]
fn spline_point_order() {
    // Undefined 118: points out of increasing raw order, or two at one
    // raw value. Out of order alone, sort and step agree, and reject
    // refuses.
    let back = point_order_doc("", &[(10, 20), (0, 0)]);
    let why = refused(&back, "spline-point-order:reject");
    assert!(why.contains("SplinePoint 2 (raw value 0)"), "{why}");
    assert!(why.contains("(undefined 118)"), "{why}");
    assert!(why.contains("sort, step"), "{why}");
    assert_default_rejects(&back, "spline-point-order");
    for flags in ["spline-point-order:sort", "spline-point-order:step"] {
        spline_values(&back, flags, &[0, 5, 10], &["0.0", "10.0", "20.0"]);
    }
    // In order, every reading agrees, reject too.
    let fwd = point_order_doc("", &[(0, 0), (10, 20)]);
    spline_values(&fwd, "spline-point-order:reject", &[5], &["10.0"]);
    // Two points at raw value 10: refused by reject, and by sort, which
    // names step; step takes the later from 10 on, linear and flat.
    let pts = [(0, 0), (10, 5), (10, 20), (20, 30)];
    let step = point_order_doc("", &pts);
    let why = refused(&step, "spline-point-order:reject");
    assert!(why.contains("SplinePoints 2 and 3 are both at raw value 10"));
    // The default, outside the tcs-xtce 0 pins these tests start from.
    match try_compile_with(&[&step], &Options::current("")) {
        Err(Error::Unsupported(m)) => {
            let why = m.render(Spelling::CommandLine);
            assert!(why.contains("spline-point-order:reject rejects it"));
        }
        other => panic!("by default {:?}", other.err()),
    }
    let why = refused(&step, "spline-point-order:sort");
    assert!(why.contains("spline-point-order:step"), "{why}");
    let why = refused(&step, "spline-point-order:tcsxtce-0");
    assert!(why.contains("spline-point-order:step"), "{why}");
    let flags = "spline-point-order:step";
    spline_values(
        &step,
        flags,
        &[5, 9, 10, 15, 20],
        &["2.5", "4.5", "20.0", "25.0", "30.0"],
    );
    let flat = point_order_doc(r#"order="0""#, &pts);
    spline_values(
        &flat,
        flags,
        &[5, 10, 15, 20],
        &["0.0", "20.0", "20.0", "30.0"],
    );
    // The later in the document, even when the points are out of order
    // too.
    let mixed = point_order_doc("", &[(10, 20), (0, 0), (10, 5), (20, 30)]);
    spline_values(&mixed, flags, &[5, 10, 15], &["10.0", "5.0", "17.5"]);
    // A step can't be inverted, so encoding is refused.
    let script = "print(attempt(lambda: sat.P(v=25.0).to_bytes().hex()))\n";
    if let Some(got) = in_python(&step, flags, script) {
        assert_eq!(got, ["error NotInvertible"]);
    }
    // What step doesn't read: a step in a spline whose segments' orders
    // differ, and one at an end with a value outside the points.
    let orders = step.replace(
        r#"raw="10" calibrated="20""#,
        r#"raw="10" calibrated="20" order="0""#,
    );
    let why =
        refused(&orders, "spline-point-order:step,spline-order:per-segment");
    assert!(why.contains("all of order 0 or all of order 1"), "{why}");
    let end =
        point_order_doc(r#"extrapolate="true""#, &[(0, 0), (10, 5), (10, 20)]);
    for more in [
        "spline-point-order:step,spline-extrapolate:end-segment",
        "spline-point-order:step,spline-extrapolate:clamp",
    ] {
        let why = refused(&end, more);
        assert!(why.contains("at an end of the spline"), "{more}: {why}");
    }
    let end = point_order_doc("", &[(0, 0), (10, 5), (10, 20)]);
    let why = refused(&end, "spline-point-order:step,spline-outside:clamp");
    assert!(why.contains("at an end of the spline"), "{why}");
    spline_values(&end, flags, &[5, 10], &["2.5", "20.0"]);
    let script = "print(attempt(lambda: sat.P.decode(bytes([11])).v))\n";
    if let Some(got) = in_python(&end, flags, script) {
        assert_eq!(got, ["error Calibration"]);
    }
}

#[test]
fn spline_point_order_step_above() {
    // Undefined 118 under step-above, Yamcs's reading: of points at one
    // raw value, the earlier in the document gives the value there and the
    // later applies only above it. --match-implementation
    // spline-point-order:yamcs gives the same.
    for flags in [
        "spline-point-order:step-above",
        "spline-point-order:yamcs",
        "spline-point-order:step-above,spline-point-order:yamcs",
    ] {
        // Out of order alone: sorted, as sort and step do.
        let back = point_order_doc("", &[(10, 20), (0, 0)]);
        spline_values(&back, flags, &[0, 5, 10], &["0.0", "10.0", "20.0"]);
        // Two at raw value 10, linear: the earlier at 10, the later above.
        let pts = [(0, 0), (10, 5), (10, 20), (20, 30)];
        let step = point_order_doc("", &pts);
        spline_values(
            &step,
            flags,
            &[5, 9, 10, 11, 15, 20],
            &["2.5", "4.5", "5.0", "21.0", "25.0", "30.0"],
        );
        // Flat, of order 0: the earlier's value at 10 alone.
        let flat = point_order_doc(r#"order="0""#, &pts);
        spline_values(
            &flat,
            flags,
            &[5, 10, 11, 20],
            &["0.0", "5.0", "20.0", "30.0"],
        );
        // The earlier in the document, even when the points are out of
        // order too.
        let mixed = point_order_doc("", &[(10, 20), (0, 0), (10, 5), (20, 30)]);
        spline_values(&mixed, flags, &[5, 10, 15], &["10.0", "20.0", "17.5"]);
        // A step can't be inverted, so encoding is refused.
        let script = "print(attempt(lambda: sat.P(v=25.0).to_bytes().hex()))\n";
        if let Some(got) = in_python(&step, flags, script) {
            assert_eq!(got, ["error NotInvertible"], "{flags}");
        }
        // Two at the highest raw value, with no value above them: the
        // earlier at 10, and nothing above.
        let end = point_order_doc("", &[(0, 0), (10, 5), (10, 20)]);
        spline_values(&end, flags, &[5, 10], &["2.5", "5.0"]);
        let script = "print(attempt(lambda: sat.P.decode(bytes([11])).v))\n";
        if let Some(got) = in_python(&end, flags, script) {
            assert_eq!(got, ["error Calibration"], "{flags}");
        }
    }
    let flags = "spline-point-order:step-above";
    // step's limits: orders that differ, and a value outside the points
    // at an end where two share a raw value.
    let pts = [(0, 0), (10, 5), (10, 20), (20, 30)];
    let orders = point_order_doc("", &pts).replace(
        r#"raw="10" calibrated="20""#,
        r#"raw="10" calibrated="20" order="0""#,
    );
    let why = refused(
        &orders,
        "spline-point-order:step-above,spline-order:per-segment",
    );
    assert!(why.contains("spline-point-order:step-above only"), "{why}");
    assert!(why.contains("all of order 0 or all of order 1"), "{why}");
    let end =
        point_order_doc(r#"extrapolate="true""#, &[(0, 0), (10, 5), (10, 20)]);
    let why = refused(
        &end,
        "spline-point-order:step-above,spline-extrapolate:end-segment",
    );
    assert!(why.contains("at an end of the spline"), "{why}");
    let end = point_order_doc("", &[(0, 0), (10, 5), (10, 20)]);
    let why =
        refused(&end, "spline-point-order:step-above,spline-outside:clamp");
    assert!(why.contains("at an end of the spline"), "{why}");
    // Two at the lowest raw value, where Yamcs gives NaN: refused even
    // with no value outside the points, naming the setting given and step.
    let low = point_order_doc("", &[(10, 5), (10, 20), (20, 30)]);
    let why = refused(&low, flags);
    assert!(why.contains("two lowest SplinePoints"), "{why}");
    assert!(why.contains("raw value 10"), "{why}");
    assert!(
        why.contains("--resolve-open spline-point-order:step-above doesn't"),
        "{why}"
    );
    assert!(why.contains("spline-point-order:step,"), "{why}");
    assert!(why.contains("(undefined 118)"), "{why}");
    let why = refused(&low, "spline-point-order:yamcs");
    assert!(
        why.contains("--match-implementation spline-point-order:yamcs"),
        "{why}"
    );
    // step reads it.
    spline_values(
        &low,
        "spline-point-order:step",
        &[10, 15],
        &["20.0", "25.0"],
    );
    // The default's refusal names both settings.
    let step = point_order_doc("", &pts);
    let why = refused(&step, "spline-point-order:reject");
    assert!(why.contains("step-above"), "{why}");
    assert!(
        why.contains("--match-implementation spline-point-order:yamcs"),
        "{why}"
    );
}

#[test]
fn spline_point_order_match_agrees_only_with_step_above() {
    // --match-implementation spline-point-order:yamcs may be given with
    // --resolve-open spline-point-order:step-above, which agrees with it,
    // and with no other reading.
    let both = |flag: &str| {
        let mut r = Resolutions::parse([flag]).unwrap();
        r.match_implementations(["spline-point-order:yamcs"])
            .map_err(|e| e.render(Spelling::CommandLine))
    };
    both("spline-point-order:step-above").unwrap();
    for other in ["reject", "sort", "step"] {
        let got = both(&format!("spline-point-order:{other}")).unwrap_err();
        assert!(
            got.contains("given to --resolve-open too"),
            "{other}: {got}"
        );
    }
    let mut r = Resolutions::default();
    r.match_implementations(["spline-point-order:yamcs"])
        .unwrap();
    assert_eq!(r.departs("spline-point-order"), Some("step-above"));
}

/// Builds a document whose container P holds V, an 8-bit raw value
/// calibrated by a polynomial whose terms are given as written.
///
/// # Arguments
///
/// * `terms` - Each term's (coefficient, exponent), in document order.
///
/// # Returns
///
/// The document.
fn term_doc(terms: &[(f64, u32)]) -> String {
    let terms: String = terms
        .iter()
        .map(|(c, e)| format!(r#"<Term coefficient="{c}" exponent="{e}"/>"#))
        .collect();
    container(
        &format!(
            r#"<FloatParameterType name="T" sizeInBits="64">
            <IntegerDataEncoding sizeInBits="8">
            <DefaultCalibrator><PolynomialCalibrator>{terms}
            </PolynomialCalibrator></DefaultCalibrator>
            </IntegerDataEncoding></FloatParameterType>"#
        ),
        r#"<Parameter name="V" parameterTypeRef="T"/>"#,
        r#"<ParameterRefEntry parameterRef="V"/>"#,
        "",
    )
}

/// Checks that the generated Rust of a [`term_doc`] evaluates the
/// polynomial with the terms wanted.
///
/// # Arguments
///
/// * `doc`   - The document.
/// * `flags` - A `--resolve-open` value.
/// * `want`  - The terms' list, as the generated Rust writes it.
fn rust_terms(doc: &str, flags: &'static str, want: &str) {
    let code = rust::emit(&generated(doc, flags), "test.xtce", true);
    assert!(code.contains(want), "{flags}: no {want} in\n{code}");
}

#[test]
fn polynomial_terms() {
    // A term's power is its exponent, whatever its place: a lone term of
    // exponent 1, exponents 0 and 2 with none of 1, and terms out of
    // order are read so under every reading, reject too.
    for flags in [
        "polynomial-terms:reject",
        "polynomial-terms:accumulate",
        "polynomial-terms:override",
    ] {
        let lone = term_doc(&[(0.5, 1)]);
        spline_values(&lone, flags, &[4, 9], &["2.0", "4.5"]);
        let gap = term_doc(&[(1.0, 0), (1.0, 2)]);
        spline_values(&gap, flags, &[0, 3], &["1.0", "10.0"]);
        let mixed = term_doc(&[(2.0, 2), (3.0, 0), (1.0, 1)]);
        spline_values(&mixed, flags, &[0, 2], &["3.0", "13.0"]);
    }
    let lone = term_doc(&[(0.5, 1)]);
    generated(&lone, "");
    // Contradictory 86: terms 1 and 3 both of exponent 1. Refused by
    // default, naming the terms, the exponent and the readings.
    let twice = term_doc(&[(1.0, 1), (2.0, 0), (3.0, 1)]);
    let why = refused(&twice, "polynomial-terms:reject");
    assert!(why.contains("Terms 1 and 3 both have exponent 1"), "{why}");
    assert!(why.contains("(contradictory 86)"), "{why}");
    assert!(why.contains("accumulate, override"), "{why}");
    assert_default_rejects(&twice, "polynomial-terms");
    match try_compile_with(&[&twice], &Options::current("")) {
        Err(Error::Unsupported(m)) => {
            let why = m.render(Spelling::CommandLine);
            assert!(why.contains("polynomial-terms:reject rejects it"));
        }
        other => panic!("by default {:?}", other.err()),
    }
    // accumulate, tcs-xtce 0's reading: 2 + (1 + 3)x; override:
    // 2 + 3x.
    for (flags, want) in [
        ("polynomial-terms:accumulate", ["2.0", "10.0"]),
        ("polynomial-terms:tcsxtce-0", ["2.0", "10.0"]),
        ("polynomial-terms:override", ["2.0", "8.0"]),
    ] {
        spline_values(&twice, flags, &[0, 2], &want);
    }
    rust_terms(
        &twice,
        "polynomial-terms:accumulate",
        "(1.0, 1), (2.0, 0), (3.0, 1)",
    );
    rust_terms(&twice, "polynomial-terms:override", "(2.0, 0), (3.0, 1)");
    // The refusal names the departure that copies Yamcs too.
    let why = refused(&twice, "polynomial-terms:reject");
    assert!(
        why.contains("--match-implementation polynomial-terms:yamcs"),
        "{why}"
    );
    // --match-implementation polynomial-terms:yamcs reads them as
    // override, as Yamcs 5.14.2 does, alone or with override, which
    // agrees with it.
    for flags in [
        "polynomial-terms:yamcs",
        "polynomial-terms:override,polynomial-terms:yamcs",
    ] {
        spline_values(&twice, flags, &[0, 2], &["2.0", "8.0"]);
        rust_terms(&twice, flags, "(2.0, 0), (3.0, 1)");
    }
    // It takes precedence over all:tcsxtce-0, which pins every issue at
    // once, but a resolution given to polynomial-terms itself that
    // disagrees with it is refused as giving the issue twice.
    spline_values(
        &twice,
        "all:tcsxtce-0,polynomial-terms:yamcs",
        &[0, 2],
        &["2.0", "8.0"],
    );
    for flag in [
        "polynomial-terms:reject",
        "polynomial-terms:accumulate",
        "polynomial-terms:tcsxtce-0",
    ] {
        let mut r = Resolutions::parse([flag]).unwrap();
        let got = r
            .match_implementations(["polynomial-terms:yamcs"])
            .unwrap_err()
            .render(Spelling::CommandLine);
        assert!(got.contains("given to --resolve-open too"), "{flag}: {got}");
    }
    // Each reading inverts its own line in encoding, where
    // calibrator-inverse:invert inverts it (undefined 158).
    for (flags, v) in [
        (
            "polynomial-terms:accumulate,calibrator-inverse:invert",
            "10.0",
        ),
        ("polynomial-terms:override,calibrator-inverse:invert", "8.0"),
    ] {
        let script =
            format!("print(attempt(lambda: sat.P(v={v}).to_bytes().hex()))\n");
        if let Some(got) = in_python(&twice, flags, &script) {
            assert_eq!(got, ["02"], "{flags}");
        }
    }
    // Three of one exponent: the last alone under override.
    let thrice = term_doc(&[(1.0, 1), (5.0, 1), (3.0, 1)]);
    let why = refused(&thrice, "polynomial-terms:reject");
    assert!(why.contains("Terms 1 and 2 both have exponent 1"), "{why}");
    spline_values(&thrice, "polynomial-terms:accumulate", &[2], &["18.0"]);
    spline_values(&thrice, "polynomial-terms:override", &[2], &["6.0"]);
}

/// Builds a document whose container P holds M, an 8-bit unsigned
/// integer, then X, a float with a warning range of -5 to 5 that is
/// valid only while M is 1.
///
/// # Returns
///
/// The document.
fn validity_doc() -> String {
    container(
        &format!(
            r#"{}<FloatParameterType name="F">
            <FloatDataEncoding sizeInBits="32"/>
            <DefaultAlarm><StaticAlarmRanges><WarningRange
            minInclusive="-5" maxInclusive="5"/></StaticAlarmRanges>
            </DefaultAlarm></FloatParameterType>"#,
            u(8)
        ),
        r#"<Parameter name="M" parameterTypeRef="U8"/>
            <Parameter name="X" parameterTypeRef="F"><ParameterProperties>
            <ValidityCondition><Comparison parameterRef="M" value="1"/>
            </ValidityCondition></ParameterProperties></Parameter>"#,
        r#"<ParameterRefEntry parameterRef="M"/>
            <ParameterRefEntry parameterRef="X"/>"#,
        "",
    )
}

#[test]
fn validity_effect() {
    // Undefined 119: X is 10, outside its warning range; with M 0 its
    // ValidityCondition doesn't hold. Refused by default, as X has an
    // alarm; no level under no-alarm and the withhold readings, a warning
    // under mark-only. rust/tests/validity_withhold.rs tries the other
    // places a ValidityCondition's value goes.
    let doc = validity_doc();
    let why = refused(&doc, "validity-effect:reject");
    assert!(why.contains("(undefined 119)"), "{why}");
    assert!(
        why.contains("parameter X, which feeds its own alarm"),
        "{why}"
    );
    assert!(why.contains("mark-only, no-alarm"), "{why}");
    assert_default_rejects(&doc, "validity-effect");
    let packets = ["0141200000", "0041200000"];
    let script = format!(
        "for h in {packets:?}:\n    (_, l), = \
         sat.P.decode(bytes.fromhex(h)).alarms()\n    print(l.name if l \
         else None)\n"
    );
    let main = r#"int main(void) {
	static const uint8_t a[] = {1, 0x41, 0x20, 0, 0};
	static const uint8_t b[] = {0, 0x41, 0x20, 0, 0};
	const uint8_t* ps[] = {a, b};
	for (int i = 0; i < 2; ++i) {
		sat_P p;
		xtce_pk_alarm out[sat_P_ALARMS];
		if (sat_P_decode(&p, ps[i], sizeof a, NULL) != 0)
			return 1;
		size_t n = 0;
		if (sat_P_alarms(&p, out, &n, NULL) != 0 || n != 1)
			return 2;
		int none = out[0].level == XTCE_PK_ABSENT;
		printf("%s\n", none ? "none" : "level");
	}
	return 0;
}
"#;
    for (flags, second, c_second) in [
        ("validity-effect:no-alarm", "None", "none"),
        ("validity-effect:tcsxtce-0", "None", "none"),
        ("validity-effect:mark-only", "WARNING", "level"),
        ("validity-effect:withhold", "None", "none"),
        ("validity-effect:withhold-calibration", "None", "none"),
    ] {
        let m = runtime(&doc, flags);
        for (h, want) in packets.iter().zip(["WARNING", second]) {
            let node = m.container(m.top(), "/Sat/P").unwrap();
            let mut scratch = m.scratch();
            m.unpack(node, &unhex(h), &mut scratch).unwrap();
            let mut got = Vec::new();
            m.alarms(&scratch, |_, _, l| got.push(format!("{l:?}")))
                .unwrap();
            let want = if want == "None" {
                "None".to_string()
            } else {
                "Some(Warning)".to_string()
            };
            assert_eq!(got, [want], "{flags}: {h}");
        }
        if let Some(got) = in_python(&doc, flags, &script) {
            assert_eq!(got, ["WARNING", second], "{flags}");
        }
        let g = generated(&doc, flags);
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        if let Some(got) = run_c(&cs, main) {
            assert_eq!(got, format!("level\n{c_second}\n"), "{flags}");
        }
        let rs = rust::emit(&g, "test.xtce", true);
        let checks = rs.contains("let valid = match self.valid_x() {");
        assert_eq!(checks, second == "None", "{flags}");
    }
    // Without an alarm on X, the readings agree, and reject reads it.
    let plain = doc.replace(
        r#"<DefaultAlarm><StaticAlarmRanges><WarningRange
            minInclusive="-5" maxInclusive="5"/></StaticAlarmRanges>
            </DefaultAlarm>"#,
        "",
    );
    assert_ne!(plain, doc);
    generated(&plain, "validity-effect:reject");
}

/// A command Go whose container includes the shared command container
/// Pair twice, by a ContainerRefEntry with a Count of 2: Pair holds A,
/// starting at 5, and B, whose type starts it at 6.
///
/// # Returns
///
/// The document.
fn repeat_included_doc() -> String {
    mission(
        "",
        r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
             <IntegerParameterType name="S6" signed="false"
               initialValue="6"><IntegerDataEncoding sizeInBits="8"/>
             </IntegerParameterType></ParameterTypeSet>
           <ParameterSet>
             <Parameter name="A" parameterTypeRef="U8" initialValue="5"/>
             <Parameter name="B" parameterTypeRef="S6"/></ParameterSet>
           <MetaCommandSet><MetaCommand name="Go">
             <CommandContainer name="GoC"><EntryList>
               <ContainerRefEntry containerRef="Pair"><RepeatEntry><Count>
               <FixedValue>2</FixedValue></Count></RepeatEntry>
               </ContainerRefEntry></EntryList></CommandContainer>
           </MetaCommand></MetaCommandSet>
           <CommandContainerSet><CommandContainer name="Pair"><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="B"/></EntryList>
           </CommandContainer></CommandContainerSet>"#,
    )
}

/// A C program that encodes command Go of [`repeat_included_doc`] as it
/// starts, and with copy 1's A set to 9, and prints each in hex.
const REPEAT_INCLUDED_MAIN: &str = r#"int main(void) {
	for (int set = 0; set < 2; ++set) {
		sat_Go g;
		uint8_t out[8];
		size_t len = 0;
		sat_Go_init(&g);
		if (set)
			g.pair.data[1].a = 9;
		if (sat_Go_encode(&g, out, sizeof out, &len, NULL) != 0)
			return 1;
		for (size_t i = 0; i < len; ++i)
			printf("%02x", out[i]);
		printf("\n");
	}
	return 0;
}
"#;

#[test]
fn repeat_initial_included_container() {
    // XTCE doesn't say what the copies of a repeated included container
    // start with either (undefined 64). Every language's copies started
    // empty, so encoding Go with none of a copy's values set failed with
    // "invalid size or count for field" under every reading.
    let doc = repeat_included_doc();
    let got = refused(&doc, "");
    assert!(
        got.contains("ContainerRefEntry to container /Sat/Pair"),
        "{got}"
    );
    assert!(got.contains("repeat-initial:reject rejects it"), "{got}");
    assert!(got.contains("other resolution, each"), "{got}");
    // The run-time codec refuses it too, with tcs-xtce 0's readings,
    // which leave this one as it is.
    let r = Resolutions::parse([xtce::TCSXTCE_0]).unwrap();
    match dynxtce::Mission::read_from_with(numbered([doc.as_bytes()]), &r) {
        Err(e) => assert!(
            e.render(Spelling::CommandLine)
                .contains("repeat-initial:reject rejects it"),
            "{e}"
        ),
        Ok(_) => panic!("the run-time codec read it"),
    }
    // Under each, each copy starts with A 5 and B 6; a value the program
    // sets replaces its copy's.
    let flags = "repeat-initial:each";
    let want = ["05060506", "05060906"];
    let rm = runtime(&doc, flags);
    let go = rm.meta_command(rm.top(), "/Sat/Go").unwrap();
    let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
    let mut store = rm.store();
    assert_eq!(rm.pack(go, &store, &mut out).unwrap(), unhex(want[0]));
    let a1 = rm.entry(go, "Pair[1].A").unwrap();
    store.set(a1, Datum::Int(9)).unwrap();
    assert_eq!(rm.pack(go, &store, &mut out).unwrap(), unhex(want[1]));
    let script = r#"g = sat.Go()
print(g.to_bytes().hex())
g.pair[1].a = 9
print(g.to_bytes().hex())
"#;
    if let Some(got) = in_python(&doc, flags, script) {
        assert_eq!(got, want);
    }
    let m = generated(&doc, flags);
    let rs = rust::emit(&m, "test.xtce", true);
    assert!(rs.contains("a: 5"), "{rs}");
    assert!(rs.contains("b: 6"), "{rs}");
    let cs = c::emit(&m, "test.xtce", None).unwrap();
    if let Some(got) = run_c(&cs, REPEAT_INCLUDED_MAIN) {
        assert_eq!(got.lines().collect::<Vec<_>>(), want);
    }
}

/// Builds a document whose container P holds A, an unsigned byte, and K,
/// the CRC-8 (polynomial 07) of A, with reflectData="true".
///
/// # Returns
///
/// The document.
fn reflected_crc_doc() -> String {
    container(
        &u(8),
        r#"<Parameter name="A" parameterTypeRef="U8"/>
           <Parameter name="K" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>
           <ParameterRefEntry parameterRef="K"/>"#,
        r#"<BinaryEncoding><ErrorDetectCorrect><CRC width="8"
           parameterRef="K" reflectData="true"><Polynomial>07</Polynomial>
           </CRC></ErrorDetectCorrect></BinaryEncoding>"#,
    )
}

#[test]
fn data_reflect() {
    // Ambiguous 11: reflectData="true" reverses the bits of each byte of
    // the data, or is the endianness of the data. Refused by default;
    // reflect-bits, tcs-xtce 0's reading, takes 01 as 80, whose CRC-8 is
    // 89, where unreflected it would be 07.
    let doc = reflected_crc_doc();
    let why = refused(&doc, "data-reflect:reject");
    assert!(why.contains("(ambiguous 11)"), "{why}");
    assert!(why.contains("reflectData=\"true\""), "{why}");
    assert!(why.contains("data-reflect:reject rejects it"), "{why}");
    assert_default_rejects(&doc, "data-reflect");
    // Without reflectData, or with it false, every reading agrees.
    for plain in [
        doc.replace(r#" reflectData="true""#, ""),
        doc.replace(r#"reflectData="true""#, r#"reflectData="false""#),
    ] {
        let m = runtime(&plain, "data-reflect:reject");
        let ka = ["/Sat/A".to_string(), "/Sat/K".to_string()];
        let got = unpacked(&m, "/Sat/P", &[1, 0x07], &ka, debug).unwrap();
        assert_eq!(got, ["Int(1)", "Int(7)"]);
    }
    for flags in ["data-reflect:reflect-bits", "data-reflect:tcsxtce-0"] {
        let m = runtime(&doc, flags);
        let ka = ["/Sat/A".to_string(), "/Sat/K".to_string()];
        let got = unpacked(&m, "/Sat/P", &[1, 0x89], &ka, debug).unwrap();
        assert_eq!(got, ["Int(1)", "Int(137)"], "{flags}");
        let bad = unpacked(&m, "/Sat/P", &[1, 0x07], &ka, debug);
        assert!(bad.is_err(), "{flags}: {bad:?}");
        // The Python packet gives A alone, its CRC field being computed.
        let script = "print(vals(sat.P.decode(bytes([1, 0x89]))))\n\
                      print(attempt(lambda: sat.P.decode(bytes([1, 7]))))\n";
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got[0], "[1]", "{flags}");
            assert!(got[1].contains("BadChecksum"), "{flags}: {got:?}");
        }
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("reflect_data: true"), "{flags}");
        let code = c::emit(&g, "test.xtce", None).unwrap();
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
    }
}

/// Builds a document whose container P holds X, an unsigned byte whose
/// alarm is the CustomAlarm Level, given X.
///
/// # Returns
///
/// The document.
fn custom_alarm_doc() -> String {
    container(
        r#"<IntegerParameterType name="XType" signed="false">
           <IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
           <CustomAlarm><InputAlgorithm name="Level"><InputSet>
           <InputParameterInstanceRef parameterRef="X" inputName="x"/>
           </InputSet></InputAlgorithm></CustomAlarm></DefaultAlarm>
           </IntegerParameterType>"#,
        r#"<Parameter name="X" parameterTypeRef="XType"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    )
}

#[test]
fn custom_alarm_level() {
    // Undefined 42: a CustomAlarm's algorithm returns a boolean, and no
    // level is given for true. Refused by default; hook-level, tcs-xtce
    // 0's reading, has the application's hook return the level.
    let doc = custom_alarm_doc();
    let why = refused(&doc, "custom-alarm-level:reject");
    assert!(why.contains("(undefined 42)"), "{why}");
    assert!(why.contains("CustomAlarm"), "{why}");
    assert!(
        why.contains("custom-alarm-level:reject rejects it"),
        "{why}"
    );
    assert_default_rejects(&doc, "custom-alarm-level");
    for flags in [
        "custom-alarm-level:hook-level",
        "custom-alarm-level:tcsxtce-0",
    ] {
        // The hook gives level 3, Distress, for every value.
        let mut m = runtime(&doc, flags);
        m.set_algorithm("Level", dynxtce::Algorithm::alarm(|_| Some(3)))
            .unwrap();
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        m.unpack(p, &[7], &mut scratch).unwrap();
        let mut got = Vec::new();
        m.alarms(&scratch, |_, _, l| got.push(format!("{l:?}")))
            .unwrap();
        assert_eq!(got, ["Some(Distress)"], "{flags}");
        let script = "sat.HOOKS.update(level=lambda x: 3)\n\
                      ((_, level),) = sat.P.decode(bytes([7])).alarms()\n\
                      print(level.name)\n";
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["DISTRESS"], "{flags}");
        }
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("fn(&LevelInputs) -> Option<u8>"), "{flags}");
        let code = c::emit(&g, "test.xtce", None).unwrap();
        if have_cc() {
            assert_compiles(&code, &["c", "c++"]);
        }
    }
}

/// CRC-16 of polynomial 1021 over bytes, by the direct algorithm, worked
/// out bit by bit apart from the runtime.
///
/// # Arguments
///
/// * `init`  - The value the direct register starts from.
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The CRC.
fn crc16_direct(init: u16, bytes: &[u8]) -> u16 {
    let mut reg = init;
    for &b in bytes {
        reg ^= u16::from(b) << 8;
        for _ in 0..8 {
            reg = if reg & 0x8000 != 0 {
                (reg << 1) ^ 0x1021
            } else {
                reg << 1
            };
        }
    }
    reg
}

/// CRC-16 of polynomial 1021 over bytes, by the augmented algorithm of
/// long division: the bytes, then 16 zero bits, shifted through the
/// register, worked out bit by bit apart from the runtime.
///
/// # Arguments
///
/// * `init`  - The value the augmented register starts from.
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The CRC.
fn crc16_augmented(init: u16, bytes: &[u8]) -> u16 {
    let mut reg = init;
    let bits = bytes
        .iter()
        .flat_map(|b| (0..8).rev().map(move |i| (b >> i) & 1))
        .chain(std::iter::repeat_n(0, 16));
    for bit in bits {
        let carry = reg & 0x8000 != 0;
        reg = (reg << 1) | u16::from(bit);
        if carry {
            reg ^= 0x1021;
        }
    }
    reg
}

/// A document whose container P holds A and B, 16-bit, and K, the
/// CRC-16 of polynomial 1021 of A and B from the InitRemainder FFFF.
const CRC_INIT: &str = r#"<SpaceSystem
 xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat"><TelemetryMetaData>
<ParameterTypeSet><IntegerParameterType name="U16" signed="false">
<IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
</ParameterTypeSet><ParameterSet>
<Parameter name="A" parameterTypeRef="U16"/>
<Parameter name="B" parameterTypeRef="U16"/>
<Parameter name="K" parameterTypeRef="U16"/></ParameterSet>
<ContainerSet><SequenceContainer name="P"><BinaryEncoding>
<ErrorDetectCorrect><CRC width="16" parameterRef="K">
<Polynomial>1021</Polynomial><InitRemainder>FFFF</InitRemainder></CRC>
</ErrorDetectCorrect></BinaryEncoding><EntryList>
<ParameterRefEntry parameterRef="A"/><ParameterRefEntry parameterRef="B"/>
<ParameterRefEntry parameterRef="K"/></EntryList></SequenceContainer>
</ContainerSet></TelemetryMetaData></SpaceSystem>"#;

/// What a C program prints for CRC_INIT: P with A "12" and B "34"
/// encoded.
const CRC_INIT_MAIN: &str = r#"int main(void)
{
	uint8_t out[sat_P_MAX_BYTES];
	size_t len = 0, i;
	xtce_pk_error err;
	sat_P p;
	sat_P_init(&p);
	p.a = 0x3132;
	p.b = 0x3334;
	if (sat_P_encode(&p, out, sizeof out, &len, &err) != 0)
		return 1;
	for (i = 0; i < len; i++)
		printf("%02x", out[i]);
	printf("\n");
	return 0;
}
"#;

#[test]
fn crc_init() {
    // A CRC from an InitRemainder that isn't zero: refused by default,
    // or the direct register's or the augmented one's, in the generated
    // Python run, the C run, the Rust emitted and the run-time codec
    // (ambiguous 21).
    assert_eq!(crc16_direct(0xffff, b"123456789"), 0x29b1);
    assert_eq!(crc16_augmented(0xffff, b"123456789"), 0xe5cc);
    assert_eq!(crc16_direct(0x1d0f, b"123456789"), 0xe5cc);
    let got = refused(CRC_INIT, "crc-init:reject");
    assert!(got.contains("the InitRemainder FFFF"), "{got}");
    assert!(got.contains("(ambiguous 21)"), "{got}");
    assert!(
        got.contains(
            "one of its other resolutions, direct-register, \
             augmented-register"
        ),
        "{got}"
    );
    assert_default_rejects(CRC_INIT, "crc-init");
    // From zero, the readings agree, and reject takes it.
    let zero = CRC_INIT.replace("FFFF", "0000");
    generated(&zero, "crc-init:reject");
    let direct = crc16_direct(0xffff, b"1234");
    let augmented = crc16_augmented(0xffff, b"1234");
    assert_ne!(direct, augmented);
    for (flags, sum, other, init) in [
        ("crc-init:direct-register", direct, augmented, "0xffff"),
        ("", direct, augmented, "0xffff"),
        ("crc-init:augmented-register", augmented, direct, "0x1d0f"),
    ] {
        let packet = format!("31323334{sum:04x}");
        let wrong = format!("31323334{other:04x}");
        let script = format!(
            r#"print(sat.P(a=0x3132, b=0x3334).to_bytes().hex())
print(attempt(lambda: vals(sat.P.decode(bytes.fromhex("{packet}")))))
print(attempt(lambda: vals(sat.P.decode(bytes.fromhex("{wrong}")))))
"#
        );
        if let Some(got) = in_python(CRC_INIT, flags, &script) {
            let want = [packet.as_str(), "[12594, 13108]", "error BadChecksum"];
            assert_eq!(got, want, "{flags}");
        }
        let g = generated(CRC_INIT, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(
            rs.contains(&format!("poly: 0x1021, init: {init},")),
            "{flags}: {rs}"
        );
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        if let Some(got) = run_c(&cs, CRC_INIT_MAIN) {
            assert_eq!(got, format!("{packet}\n"), "{flags}");
        }
        let m = runtime(CRC_INIT, flags);
        let a = ["/Sat/A".to_string()];
        let got = unpacked(&m, "/Sat/P", &unhex(&packet), &a, debug);
        assert_eq!(got, Ok(vec![format!("{:?}", Datum::Int(0x3132))]));
        let got = unpacked(&m, "/Sat/P", &unhex(&wrong), &a, debug);
        assert!(got.is_err(), "{flags}: {got:?}");
    }
}

/// A document whose container P holds A, 8-bit, for the readings of a
/// packet longer than its container (undefined 92).
const ONE_BYTE: &str = r#"<SpaceSystem
 xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat"><TelemetryMetaData>
<ParameterTypeSet><IntegerParameterType name="U8" signed="false">
<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
</ParameterTypeSet><ParameterSet>
<Parameter name="A" parameterTypeRef="U8"/></ParameterSet>
<ContainerSet><SequenceContainer name="P"><EntryList>
<ParameterRefEntry parameterRef="A"/></EntryList></SequenceContainer>
</ContainerSet></TelemetryMetaData></SpaceSystem>"#;

/// What a C program prints for ONE_BYTE: what decoding the packet alone
/// and with a byte after it returns, and its decode_prefix the second.
const ONE_BYTE_MAIN: &str = r#"int main(void)
{
	const uint8_t data[2] = {0x12, 0x34};
	xtce_pk_error err;
	size_t used = 0;
	sat_P p;
	int rc;
	rc = sat_P_decode(&p, data, 1, &err);
	printf("%d %02x\n", rc, p.a);
	rc = sat_P_decode(&p, data, 2, &err);
	printf("%s\n", rc ? xtce_pk_error_kind(rc) : "ok");
	rc = sat_P_decode_prefix(&p, data, 2, &used, &err);
	printf("%d %zu\n", rc, used);
	return 0;
}
"#;

#[test]
fn trailing_data() {
    // Bytes after a packet: refused by default when a whole packet is
    // decoded, or ignored, in the generated Python run, the C run, the
    // Rust emitted and the run-time codec; decode_prefix never refuses
    // them (undefined 92).
    let script = r#"print(vals(sat.P.decode(bytes.fromhex("12"))))
print(attempt(lambda: vals(sat.P.decode(bytes.fromhex("1234")))))
print(sat.P.decode_prefix(bytes.fromhex("1234"))[1])
"#;
    let a = ["/Sat/A".to_string()];
    for (flags, ignored) in [
        ("trailing-data:runtime-error", false),
        ("trailing-data:ignore-trailing", true),
        // tcs-xtce 0's reading, which these tests start from.
        ("", true),
    ] {
        let second = if ignored { "[18]" } else { "error Trailing" };
        if let Some(got) = in_python(ONE_BYTE, flags, script) {
            assert_eq!(got, ["[18]", second, "1"], "{flags}");
        }
        let g = generated(ONE_BYTE, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert_eq!(
            rs.contains("const IGNORE_TRAILING: bool = true;"),
            ignored,
            "{flags}"
        );
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let second = if ignored { "ok" } else { "Trailing" };
        if let Some(got) = run_c(&cs, ONE_BYTE_MAIN) {
            assert_eq!(got, format!("0 12\n{second}\n0 1\n"), "{flags}");
        }
        let m = runtime(ONE_BYTE, flags);
        let got = unpacked(&m, "/Sat/P", &[0x12], &a, debug);
        assert_eq!(got, Ok(vec![format!("{:?}", Datum::Int(0x12))]));
        let got = unpacked(&m, "/Sat/P", &[0x12, 0x34], &a, debug);
        if ignored {
            assert_eq!(got, Ok(vec![format!("{:?}", Datum::Int(0x12))]));
        } else {
            let e = got.unwrap_err();
            assert!(e.contains("go on after the packet of /Sat/P"), "{e}");
            assert!(e.contains("trailing-data:ignore-trailing"), "{e}");
        }
    }
    // This version's default is runtime-error.
    let r = Resolutions::default();
    assert_eq!(r.get("trailing-data"), "runtime-error");
    // Refusing the document isn't offered.
    let got = Resolutions::parse(["trailing-data:reject"]).unwrap_err();
    assert!(
        got.to_string()
            .contains("its resolutions are runtime-error, ignore-trailing"),
        "{got}"
    );
}

/// A tcsxtce packet type whose `decode` must refuse bytes after it: one
/// byte, its value.
#[derive(Debug)]
struct OneByte(u8);

impl tcsxtce::packet::Packet for OneByte {
    const NAME: &'static str = "/Sat/P";
    const MAX_BYTES: usize = 1;

    /// Decodes the byte.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes.
    ///
    /// # Returns
    ///
    /// The packet and the one byte it took.
    ///
    /// # Errors
    ///
    /// Truncated, for no bytes.
    fn decode_prefix(data: &[u8]) -> tcsxtce::packet::Result<(Self, usize)> {
        match data.first() {
            Some(b) => Ok((OneByte(*b), 1)),
            None => Err(tcsxtce::packet::PacketError::Truncated { field: "A" }),
        }
    }

    /// Writes nothing; not used.
    ///
    /// # Arguments
    ///
    /// * `_w` - The writer.
    fn encode_into(
        &self,
        _w: &mut tcsxtce::packet::BitWriter<'_>,
    ) -> tcsxtce::packet::Result<()> {
        Ok(())
    }
}

#[test]
fn the_rust_runtime_refuses_trailing_bytes_by_default() {
    // The Packet trait's decode, which generated Rust uses, unless the
    // type sets IGNORE_TRAILING (undefined 92).
    use tcsxtce::packet::Packet;
    assert_eq!(OneByte::decode(&[7]).unwrap().0, 7);
    let e = OneByte::decode(&[7, 8]).unwrap_err();
    assert_eq!(e.kind(), "Trailing");
    assert!(e.to_string().contains("packet of /Sat/P"), "{e}");
    assert_eq!(OneByte::decode_prefix(&[7, 8]).unwrap().1, 1);
}

/// A document whose type C derives from I, 8-bit, giving a 16-bit data
/// encoding of its own, for P's X; with `bare`, I has no data encoding.
///
/// # Arguments
///
/// * `bare` - Whether I has no data encoding.
///
/// # Returns
///
/// The document.
fn derived_encoding_doc(bare: bool) -> String {
    let base = if bare {
        r#"<IntegerParameterType name="I" signed="false"/>"#
    } else {
        r#"<IntegerParameterType name="I" signed="false">
            <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#
    };
    container(
        &format!(
            r#"{base}<IntegerParameterType name="C" baseType="I">
            <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
            {}"#,
            u(8)
        ),
        r#"<Parameter name="X" parameterTypeRef="C"/>
            <Parameter name="Y" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="X"/>"#,
        "",
    )
}

/// What a C program prints for derived_encoding_doc: P with X 3 encoded.
const DERIVED_ENCODING_MAIN: &str = r#"int main(void)
{
	uint8_t out[sat_P_MAX_BYTES];
	size_t len = 0, i;
	xtce_pk_error err;
	sat_P p;
	sat_P_init(&p);
	p.x = 3;
	if (sat_P_encode(&p, out, sizeof out, &len, &err) != 0)
		return 1;
	for (i = 0; i < len; i++)
		printf("%02x", out[i]);
	printf("\n");
	return 0;
}
"#;

#[test]
fn derived_encoding() {
    // Under base-type-merge:table-rules, a derived type's data encoding
    // that differs from its base type's: refused by default, or the base
    // type's used, in the generated Python run, the C run, the Rust
    // emitted and the run-time codec (contradictory 9).
    let doc = derived_encoding_doc(false);
    let got = refused(&doc, "derived-encoding:reject");
    assert!(got.contains("type /Sat/C"), "{got}");
    assert!(got.contains("(contradictory 9)"), "{got}");
    assert!(got.contains("its other resolution, keep-base"), "{got}");
    assert!(got.contains("derived-encoding:tcsxtce-0"), "{got}");
    let x = ["/Sat/X".to_string()];
    for flags in ["derived-encoding:keep-base", ""] {
        let script = r#"print(vals(sat.P.decode(bytes.fromhex("03"))))
print(sat.P(x=3).to_bytes().hex())
"#;
        if let Some(got) = in_python(&doc, flags, script) {
            assert_eq!(got, ["[3]", "03"], "{flags}");
        }
        let g = generated(&doc, flags);
        let w = g.warnings.join("\n");
        assert!(w.contains("its base type's is used"), "{flags}: {w}");
        let rs = rust::emit(&g, "test.xtce", true);
        assert!(rs.contains("pub x: u8,"), "{flags}: {rs}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        if let Some(got) = run_c(&cs, DERIVED_ENCODING_MAIN) {
            assert_eq!(got, "03\n", "{flags}");
        }
        let m = runtime(&doc, flags);
        let got = unpacked(&m, "/Sat/P", &[3], &x, debug);
        assert_eq!(got, Ok(vec![format!("{:?}", Datum::Int(3))]));
    }
    // A data encoding where the base type has none: refused, or none, as
    // the base type's; tcs-xtce 0 refused it, which its pin still does.
    let bare = derived_encoding_doc(true);
    let got = refused(&bare, "derived-encoding:reject");
    assert!(got.contains("its base type has none"), "{got}");
    assert!(got.contains("derived-encoding:reject rejects it"), "{got}");
    let got = refused(&bare, "");
    assert!(
        got.contains("derived-encoding:tcsxtce-0 rejects it"),
        "{got}"
    );
    // keep-base leaves X's type without one, which a packet can't lay out
    // (incomplete 3).
    let got = refused(&bare, "derived-encoding:keep-base");
    assert!(got.contains("a type without a data encoding"), "{got}");
    // Under base-type-merge:replace-or-merge the issue doesn't arise.
    generated(&doc, "base-type-merge:replace-or-merge");
    generated(&bare, "base-type-merge:replace-or-merge");
}

#[test]
fn context_run() {
    // A context's run of alarm samples while another context applies
    // (undefined 89): reject, the default, refuses nothing until
    // alarm-context-count:count-per-context is built, and pause and reset
    // are refused as not implemented, in every front end.
    for r in ["context-run:pause", "context-run:reset"] {
        let got = Resolutions::parse([r]).unwrap_err().to_string();
        assert!(got.contains("is not implemented yet"), "{r}: {got}");
    }
    let doc = container(
        &u(8),
        r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
        r#"<ParameterRefEntry parameterRef="A"/>"#,
        "",
    );
    generated(&doc, "context-run:reject");
    runtime(&doc, "context-run:reject");
}

/// Gives generated code without its header comment, which names the
/// `--resolve-open` readings it was generated with.
///
/// # Arguments
///
/// * `code` - The code.
///
/// # Returns
///
/// The code without those lines.
fn without_readings(code: &str) -> String {
    code.lines()
        .skip_while(|l| {
            let l = l.trim_start();
            l.is_empty()
                || l.starts_with("//")
                || l.starts_with('#')
                || l.starts_with("/*")
                || l.starts_with('*')
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn restriction_encode() {
    // The generated code writes a value a RestrictionCriteria fixes as a
    // constant, so no reading of restriction-encode (incomplete 7)
    // changes it: Rust, C and Python alike. The run-time codec's readings
    // are tested in tcsxtce-parse's tests/restriction_encode.rs, the C
    // bridge's in cpp/tests/dyn_test.c and the Python bridge's in
    // python/tests/test_dynxtce.py.
    let doc = mission(
        r#"<ParameterTypeSet>
        <IntegerParameterType name="U8" signed="false">
        <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet><ParameterSet>
        <Parameter name="Apid" parameterTypeRef="U8"/>
        <Parameter name="V" parameterTypeRef="U8"/></ParameterSet>
        <ContainerSet>
        <SequenceContainer name="Header" abstract="true"><EntryList>
        <ParameterRefEntry parameterRef="Apid"/></EntryList>
        </SequenceContainer>
        <SequenceContainer name="Hk"><EntryList>
        <ParameterRefEntry parameterRef="V"/></EntryList>
        <BaseContainer containerRef="Header"><RestrictionCriteria>
        <Comparison parameterRef="Apid" value="5"/></RestrictionCriteria>
        </BaseContainer></SequenceContainer></ContainerSet>"#,
        "",
    );
    let code = |flags: &'static str| {
        let m = generated(&doc, flags);
        [
            without_readings(&rust::emit(&m, "test.xtce", true)),
            without_readings(&c::emit(&m, "test.xtce", None).unwrap()),
            without_readings(&python::emit(&m, "test.xtce").unwrap()),
        ]
    };
    let reject = code("restriction-encode:reject");
    assert_eq!(code("restriction-encode:fill-missing"), reject);
    assert_eq!(code("restriction-encode:must-give"), reject);
    // This version's default is reject, and tcs-xtce 0's fill-missing.
    let r = Resolutions::default();
    assert_eq!(r.get("restriction-encode"), "reject");
    let r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    assert_eq!(r.get("restriction-encode"), "fill-missing");
}

/// A C program for CHECK_ENCODE: P with A "12", B "34" and, under
/// check-encode:caller-value, K 0xbeef encoded.
const CHECK_ENCODE_MAIN: &str = r#"int main(void)
{
	uint8_t out[sat_P_MAX_BYTES];
	size_t len = 0, i;
	xtce_pk_error err;
	sat_P p;
	sat_P_init(&p);
	p.a = 0x3132;
	p.b = 0x3334;
	SET_K
	if (sat_P_encode(&p, out, sizeof out, &len, &err) != 0)
		return 1;
	for (i = 0; i < len; i++)
		printf("%02x", out[i]);
	printf("\n");
	return 0;
}
"#;

#[test]
fn check_encode() {
    // Who fills in an error check's field when encoding (undefined 93):
    // computed under reject and compute, as the program gives it under
    // caller-value, in the generated Python run, the C run, the Rust
    // emitted and the run-time codec; decoding verifies the check under
    // every reading.
    let doc = CRC_INIT.replace("FFFF", "0000");
    let sum = crc16_direct(0, b"1234");
    let packet = format!("31323334{sum:04x}");
    let given = "31323334beef";
    for (flags, caller) in [
        ("", false),
        ("check-encode:reject", false),
        ("check-encode:compute", false),
        ("check-encode:tcsxtce-0", false),
        ("check-encode:caller-value", true),
    ] {
        let flags: &'static str = flags;
        let make = if caller {
            "sat.P(a=0x3132, b=0x3334, k=0xbeef)"
        } else {
            "sat.P(a=0x3132, b=0x3334)"
        };
        let want = if caller { given } else { packet.as_str() };
        let script = format!(
            r#"print({make}.to_bytes().hex())
print(attempt(lambda: len(vals(sat.P.decode(bytes.fromhex("{packet}"))))))
print(attempt(lambda: vals(sat.P.decode(bytes.fromhex("{given}")))))
"#
        );
        if let Some(got) = in_python(&doc, flags, &script) {
            let n = if caller { "3" } else { "2" };
            assert_eq!(got, [want, n, "error BadChecksum"], "{flags}");
        }
        let g = generated(&doc, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        assert_eq!(rs.contains("pub k: u16,"), caller, "{flags}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let set = if caller { "p.k = 0xbeef;" } else { "" };
        if let Some(got) = run_c(&cs, &CHECK_ENCODE_MAIN.replace("SET_K", set))
        {
            assert_eq!(got, format!("{want}\n"), "{flags}");
        }
        // The run-time codec: K unset is computed, except under
        // caller-value, which needs it; K set is refused under reject,
        // taken where it agrees under compute, and written under
        // caller-value.
        let m = runtime(&doc, flags);
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let pack = |k: Option<i64>| {
            let mut store = m.store();
            for (name, v) in [("/Sat/A", 0x3132), ("/Sat/B", 0x3334)] {
                let s = m.parameter(m.top(), name).unwrap();
                store.set(s, Datum::Int(v)).unwrap();
            }
            if let Some(k) = k {
                let s = m.parameter(m.top(), "/Sat/K").unwrap();
                store.set(s, Datum::Int(k.into())).unwrap();
            }
            let mut out = tcsxtce_parse::buffer::Buffer::with_capacity(8);
            m.pack(p, &store, &mut out)
                .map(hex)
                .map_err(|e| m.describe(&e))
        };
        // runtime() starts from tcs-xtce 0's readings, compute's.
        let reject = flags.ends_with(":reject");
        if caller {
            let e = pack(None).unwrap_err();
            assert!(e.starts_with("K has no value"), "{flags}: {e}");
            assert_eq!(pack(Some(0xbeef)), Ok(given.to_string()), "{flags}");
        } else {
            assert_eq!(pack(None), Ok(packet.clone()), "{flags}");
            let right = pack(Some(i64::from(sum)));
            let wrong =
                pack(Some(0xbeef)).expect_err(&format!("{flags}: K 0xbeef"));
            if reject {
                let e = right.unwrap_err();
                assert!(e.starts_with("/Sat/K is set"), "{flags}: {e}");
                assert!(e.contains("(undefined 93)"), "{flags}: {e}");
                assert!(e.contains("check-encode:caller-value"), "{e}");
                assert!(wrong.starts_with("/Sat/K is set"), "{wrong}");
            } else {
                assert_eq!(right, Ok(packet.clone()), "{flags}");
                assert!(wrong.contains("/Sat/K"), "{flags}: {wrong}");
            }
        }
        let a = ["/Sat/A".to_string()];
        let got = unpacked(&m, "/Sat/P", &unhex(&packet), &a, debug);
        assert_eq!(got, Ok(vec![format!("{:?}", Datum::Int(0x3132))]));
        let got = unpacked(&m, "/Sat/P", &unhex(given), &a, debug);
        assert!(got.is_err(), "{flags}: {got:?}");
    }
    // This version's default is reject, and tcs-xtce 0's compute.
    assert_eq!(Resolutions::default().get("check-encode"), "reject");
    let r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    assert_eq!(r.get("check-encode"), "compute");
}

/// A document whose container P holds A, an 8-bit twosComplement integer
/// of a type with signed="false", B, an 8-bit unsigned one of a type that
/// leaves signed at its default, true, and C, of B's encoding calibrated
/// to itself, for the readings of contradictory 54.
const SIGNED_ENC: &str = r#"<SpaceSystem
 xmlns="http://www.omg.org/spec/XTCE/20250214" name="Sat"><TelemetryMetaData>
<ParameterTypeSet><IntegerParameterType name="UT" signed="false">
<IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
</IntegerParameterType><IntegerParameterType name="SU" sizeInBits="16">
<IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
<IntegerParameterType name="SC" sizeInBits="16">
<IntegerDataEncoding sizeInBits="8"><DefaultCalibrator>
<PolynomialCalibrator><Term coefficient="1" exponent="1"/>
</PolynomialCalibrator></DefaultCalibrator></IntegerDataEncoding>
</IntegerParameterType></ParameterTypeSet><ParameterSet>
<Parameter name="A" parameterTypeRef="UT"/>
<Parameter name="B" parameterTypeRef="SU"/>
<Parameter name="C" parameterTypeRef="SC"/></ParameterSet>
<ContainerSet><SequenceContainer name="P"><EntryList>
<ParameterRefEntry parameterRef="A"/><ParameterRefEntry parameterRef="B"/>
<ParameterRefEntry parameterRef="C"/></EntryList></SequenceContainer>
</ContainerSet></TelemetryMetaData></SpaceSystem>"#;

/// What a C program prints for SIGNED_ENC: A, B and C of the packet
/// FF FF FF, then P with A 255 or -1 and B -1 or 255, as `SET` sets them,
/// and C 255, encoded.
const SIGNED_ENC_MAIN: &str = r#"int main(void)
{
	const uint8_t data[3] = {0xff, 0xff, 0xff};
	uint8_t out[sat_P_MAX_BYTES];
	size_t len = 0, i;
	sat_P p;
	if (sat_P_decode(&p, data, sizeof data, NULL) != 0)
		return 1;
	printf("%lld %lld %lld\n", (long long)p.a, (long long)p.b,
		(long long)p.c);
	sat_P_init(&p);
	SET
	p.c = 255;
	if (sat_P_encode(&p, out, sizeof out, &len, NULL) != 0)
		return 1;
	for (i = 0; i < len; i++)
		printf("%02x", out[i]);
	printf("\n");
	return 0;
}
"#;

#[test]
fn signed_encoding() {
    // What an uncalibrated integer type's signed does where it disagrees
    // with its encoding (contradictory 54): nothing under keep-raw, the
    // default; the bits read as the type's sign says under wrap; refused
    // under reject. A calibrated type's raw value is the encoding's under
    // every reading. In the generated Python run, the C run, the Rust
    // emitted and the run-time codec, for parameters and arguments.
    let got = refused(SIGNED_ENC, "signed-encoding:reject");
    assert!(got.contains("(contradictory 54)"), "{got}");
    assert!(got.contains("signed=\"false\""), "{got}");
    assert!(got.contains("signed-encoding"), "{got}");
    // C, calibrated, is packed from its engineering value, which needs
    // its calibrator inverted (undefined 158).
    for (flags, a, b) in [
        ("calibrator-inverse:invert", -1, 255),
        (
            "signed-encoding:keep-raw,calibrator-inverse:invert",
            -1,
            255,
        ),
        (
            "signed-encoding:tcsxtce-0,calibrator-inverse:invert",
            -1,
            255,
        ),
        ("signed-encoding:wrap,calibrator-inverse:invert", 255, -1),
    ] {
        let script = format!(
            r#"print(vals(sat.P.decode(bytes.fromhex("ffffff"))))
print(sat.P(a={a}, b={b}, c=255).to_bytes().hex())
"#
        );
        if let Some(got) = in_python(SIGNED_ENC, flags, &script) {
            assert_eq!(got, [format!("[{a}, {b}, 255]"), "ffffff".into()]);
        }
        let g = generated(SIGNED_ENC, flags);
        let rs = rust::emit(&g, "test.xtce", true);
        let (ta, tb) = if a < 0 { ("i8", "u8") } else { ("u8", "i8") };
        assert!(rs.contains(&format!("pub a: {ta},")), "{flags}: {rs}");
        assert!(rs.contains(&format!("pub b: {tb},")), "{flags}: {rs}");
        let cs = c::emit(&g, "test.xtce", None).unwrap();
        let main =
            SIGNED_ENC_MAIN.replace("SET", &format!("p.a = {a}; p.b = {b};"));
        if let Some(got) = run_c(&cs, &main) {
            assert_eq!(got, format!("{a} {b} 255\nffffff\n"), "{flags}");
        }
        let m = runtime(SIGNED_ENC, flags);
        let names = ["/Sat/A", "/Sat/B", "/Sat/C"].map(String::from);
        let got = unpacked(&m, "/Sat/P", &[0xff; 3], &names, debug);
        let want = [a, b, 255].map(|v| format!("{:?}", Datum::Int(v.into())));
        assert_eq!(got, Ok(want.to_vec()), "{flags}");
    }
    // Arguments alike.
    let cmd = mission(
        "",
        r#"<ArgumentTypeSet><IntegerArgumentType name="UT" signed="false">
        <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
        </IntegerArgumentType></ArgumentTypeSet><MetaCommandSet>
        <MetaCommand name="C"><ArgumentList>
        <Argument name="A" argumentTypeRef="UT"/></ArgumentList>
        <CommandContainer name="CC"><EntryList>
        <ArgumentRefEntry argumentRef="A"/></EntryList>
        </CommandContainer></MetaCommand></MetaCommandSet>"#,
    );
    let got = refused(&cmd, "signed-encoding:reject");
    assert!(got.contains("(contradictory 54)"), "{got}");
    let script = "print(sat.C(a=255).to_bytes().hex())\n";
    if let Some(got) = in_python(&cmd, "signed-encoding:wrap", script) {
        assert_eq!(got, ["ff"]);
    }
    // A signed type on BCD has no two's complement form under wrap; a
    // calibrated one is read as its encoding says.
    let bcd = SIGNED_ENC.replace(
        r#"<IntegerDataEncoding sizeInBits="8"/>"#,
        r#"<IntegerDataEncoding sizeInBits="8" encoding="BCD"/>"#,
    );
    let got = refused(&bcd, "signed-encoding:wrap");
    assert!(got.contains("no two's complement form"), "{got}");
    assert!(got.contains("signed-encoding:keep-raw"), "{got}");
    generated(&bcd, "signed-encoding:keep-raw");
    // This version's default is keep-raw, as the user approved.
    assert_eq!(Resolutions::default().get("signed-encoding"), "keep-raw");
}

#[test]
fn union_size() {
    // Incomplete 41: reject is the default, and what the pin of tcs-xtce
    // 0 gives, as tcs-xtce 0 refused such a size; declared-size is the
    // one other reading. rust/tests/union_size.rs tries both on a
    // mission.
    let r = Resolutions::parse(Vec::<&str>::new()).unwrap();
    assert_eq!(r.get("union-size"), "reject");
    let r = Resolutions::parse(["all:tcsxtce-0"]).unwrap();
    assert_eq!(r.get("union-size"), "reject");
    let r = Resolutions::parse(["union-size:declared-size"]).unwrap();
    assert_eq!(r.get("union-size"), "declared-size");
    // The Green Book's words read alone, the entries only, isn't one.
    let got = Resolutions::parse(["union-size:entries-only"]).unwrap_err();
    let got = got.to_string();
    assert!(
        got.contains("its resolutions are reject, declared-size"),
        "{got}"
    );
}

//! Tests of a location from the next entry (`nextEntry`) where that next
//! entry has an IncludeCondition and the packet leaves it out: it is "as
//! if the entry does not exist" (the XTCE schema's annotation of
//! SequenceEntryType's IncludeCondition, xtce-1.2.xsd line 652 and
//! xtce-1.3.xsd line 689), so the location counts from the next entry the
//! packet holds. tcs-xtce 0.8.1 counted from where the left-out entry
//! would have been. Each packet of `tests/mission/next-entry-absent.xtce`
//! is tried in the generated Rust, which the Makefile generates, and in
//! the generated C and Python and the run-time codec, made here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust.
#[path = "mission/next_entry_absent.rs"]
mod present;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, Options};

/// The readings of the other issues the mission reaches: the bits no
/// entry takes go unchecked (undefined 6), and an entry placed over bits
/// already placed is read again (undefined 8).
const OTHERS: &str = "unused-bits:unchecked,overlap:overwrite";

/// The mission's packets: the container, the packet, and the values it
/// holds as F P Q R T (`-` for one left out or not in the container). P
/// is 0x11, Q 0x22, R 0x33 and T 0x77.
const PACKETS: [(&str, &[u8], &str); 5] = [
    // Q there: P ends a byte before it, at byte 2.
    ("One", &[1, 0, 0x11, 0, 0x22, 0, 0x77], "1 17 34 - 119"),
    // Q left out: P ends a byte before T, at byte 4.
    ("One", &[0, 0, 0, 0, 0x11, 0, 0x77], "0 17 - - 119"),
    // Q there: P at byte 2.
    (
        "Two",
        &[1, 0, 0x11, 0, 0x22, 0, 0, 0, 0x77],
        "1 17 34 - 119",
    ),
    // R there, Q not: P ends a byte before R, at byte 4.
    (
        "Two",
        &[2, 0, 0, 0, 0x11, 0, 0x33, 0, 0x77],
        "2 17 - 51 119",
    ),
    // Neither: P ends a byte before T, at byte 6.
    ("Two", &[0, 0, 0, 0, 0, 0, 0x11, 0, 0x77], "0 17 - - 119"),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/next-entry-absent.xtce"))
        .unwrap()
}

/// Gives the options that read the mission, with this version's defaults
/// for every issue it doesn't reach.
///
/// # Returns
///
/// The options.
fn options() -> Options {
    Options {
        resolve: vec![OTHERS],
        current: true,
        ..Options::default()
    }
}

/// Gives the values a generated Rust packet holds, as [`PACKETS`] lists
/// them.
///
/// # Arguments
///
/// * `f` `p` `q` `r` `t` - The values, `None` for one left out or not in
///                         the container.
///
/// # Returns
///
/// The values, space-separated.
fn shown(f: u8, p: u8, q: Option<u8>, r: Option<u8>, t: u8) -> String {
    let opt = |v: Option<u8>| v.map_or("-".into(), |v| v.to_string());
    format!("{f} {p} {} {} {t}", opt(q), opt(r))
}

#[test]
fn the_generated_rust_counts_from_the_next_entry_there() {
    for (name, bytes, want) in PACKETS {
        let got = match name {
            "One" => {
                let p = present::One::decode(bytes).unwrap();
                assert_eq!(p.to_bytes().unwrap(), bytes);
                shown(p.f, p.p, p.q, None, p.t)
            }
            _ => {
                let p = present::Two::decode(bytes).unwrap();
                assert_eq!(p.to_bytes().unwrap(), bytes);
                shown(p.f, p.p, p.q, p.r_, p.t)
            }
        };
        assert_eq!(got, want, "{name}");
    }
}

/// The Python that decodes each packet, prints its values, or the error
/// that refuses it, and checks that encoding them gives the packet back.
const SCRIPT: &str = r#"import sat
from tcsxtce import packet as pk
def opt(p, f):
    v = getattr(p, f, None)
    return "-" if v is None else str(v)
def show(name, hex):
    data = bytes.fromhex(hex)
    try:
        p = getattr(sat, name).decode(data)
    except pk.PacketError as e:
        print(e.kind)
        return
    print(" ".join(opt(p, f) for f in ("f", "p", "q", "r_", "t")))
    assert p.to_bytes() == data, name
"#;

#[test]
fn the_generated_python_counts_from_the_next_entry_there() {
    let mut script = SCRIPT.to_string();
    let mut want = Vec::new();
    for (name, bytes, values) in PACKETS {
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        script += &format!("show({name:?}, {hex:?})\n");
        want.push(values);
    }
    let m = compile_with(&[&doc()], &options());
    let code = python::emit(&m, "next-entry-absent.xtce").unwrap();
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

/// The C that decodes each packet, prints its values, or `refused` with
/// the error's code where decoding fails, and checks that encoding the
/// values gives the packet back, for the `main` of [`run_c`].
///
/// # Returns
///
/// The C.
fn c_main() -> String {
    let mut body = String::new();
    for (name, bytes, _) in PACKETS {
        let data: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
        let r = if name == "Two" {
            "\t\tif (p.has_r_)\n\t\t\tprintf(\" %u\", (unsigned)p.r_);\n\
             \t\telse\n\t\t\tprintf(\" -\");\n"
        } else {
            "\t\tprintf(\" -\");\n"
        };
        body += &format!(
            "\t{{\n\
             \t\tstatic const uint8_t data[] = {{{}}};\n\
             \t\tuint8_t buf[16];\n\
             \t\tsize_t len = 0;\n\
             \t\txtce_pk_error err;\n\
             \t\tsat_{name} p;\n\
             \t\tif (sat_{name}_decode(&p, data, sizeof data, &err) != 0) {{\n\
             \t\t\tprintf(\"refused %d\\n\", err.code);\n\
             \t\t}} else {{\n\
             \t\tprintf(\"%u %u\", (unsigned)p.f, (unsigned)p.p);\n\
             \t\tif (p.has_q)\n\
             \t\t\tprintf(\" %u\", (unsigned)p.q);\n\
             \t\telse\n\
             \t\t\tprintf(\" -\");\n\
             {r}\
             \t\tprintf(\" %u\\n\", (unsigned)p.t);\n\
             \t\tif (sat_{name}_encode(&p, buf, sizeof buf, &len, NULL) \
             != 0)\n\
             \t\t\treturn 2;\n\
             \t\tif (len != sizeof data || memcmp(buf, data, len) != 0)\n\
             \t\t\treturn 3;\n\
             \t\t}}\n\
             \t}}\n",
            data.join(", ")
        );
    }
    format!(
        "#include <string.h>\n\nint main(void)\n{{\n{body}\treturn 0;\n}}\n"
    )
}

#[test]
fn the_generated_c_counts_from_the_next_entry_there() {
    let m = compile_with(&[&doc()], &options());
    let code = c::emit(&m, "next-entry-absent.xtce", Some("sat_")).unwrap();
    let Some(out) = run_c(&code, &c_main()) else {
        return;
    };
    let want: Vec<&str> = PACKETS.iter().map(|(_, _, v)| *v).collect();
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

#[test]
fn the_run_time_codec_counts_from_the_next_entry_there() {
    let r = Resolutions::parse([OTHERS]).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("next-entry-absent.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    for (name, bytes, want) in PACKETS {
        let node = m.container(m.top(), &format!("/Absent/{name}")).unwrap();
        let mut scratch = m.scratch();
        m.unpack(node, bytes, &mut scratch)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let entries: &[&str] = if name == "One" {
            &["F", "P", "Q", "", "T"]
        } else {
            &["F", "P", "Q", "R", "T"]
        };
        let got: Vec<String> = entries
            .iter()
            .map(|e| {
                if e.is_empty() {
                    return "-".into();
                }
                let slot = m.entry(node, e).unwrap();
                match store.get(slot) {
                    Some(Datum::Int(v)) => v.to_string(),
                    None => "-".into(),
                    d => format!("{d:?}"),
                }
            })
            .collect();
        assert_eq!(got.join(" "), want, "{name}");
        let mut buf = Buffer::with_capacity(16);
        let back = m.pack(node, &store, &mut buf).unwrap().to_vec();
        assert_eq!(back, bytes, "{name}");
    }
}

//! Tests of `--resolve-open check-order` (undefined 140), the order the
//! checks of one ErrorDetectCorrect are computed in where one's bits hold
//! another's field, on `tests/mission/check-order.xtce`, read with
//! `check-span:to-field`, and `tests/mission/check-order-tail.xtce`, read
//! with `check-span:exclude-field`: `reject`, which refuses checks the
//! readings may compute differently; `document-order`, `field-order` and
//! `as-received`. Each is tried in the run-time codec and in the
//! generated Rust, C and Python. The Makefile generates the Rust; the C
//! and Python are generated here. Each CRC is worked out here, bit by
//! bit, apart from the runtime.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// check-order.xtce's Rust, generated with `check-order:as-received`.
#[path = "mission/check_order.rs"]
mod order;

/// check-order-tail.xtce's Rust, generated with
/// `check-order:document-order`.
#[path = "mission/check_order_tail.rs"]
mod tail;

use support::{run_c, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The check-span reading check-order.xtce is read with, and the
/// crc-init reading both are, as their CRCs start from FFFF (ambiguous 21).
const TO_FIELD: &str = "check-span:to-field,crc-init:direct-register";

/// The check-span reading check-order-tail.xtce is read with, and the
/// crc-init reading.
const EXCLUDE: &str = "check-span:exclude-field,crc-init:direct-register";

/// Reads a mission of `tests/mission`.
///
/// # Arguments
///
/// * `name` - Its file name.
///
/// # Returns
///
/// The document's text.
fn doc(name: &str) -> String {
    std::fs::read_to_string(top().join("tests/mission").join(name)).unwrap()
}

/// check-order.xtce without CrcFirst, which every reading but
/// field-order and as-received refuses.
///
/// # Returns
///
/// The document's text.
fn agree_only() -> String {
    let d = doc("check-order.xtce");
    let start = d.find(r#"<SequenceContainer name="CrcFirst">"#).unwrap();
    let end = start + d[start..].find("</SequenceContainer>").unwrap();
    format!(
        "{}{}",
        &d[..start],
        &d[end + "</SequenceContainer>".len()..]
    )
}

/// The CRC-8 of bytes with polynomial 07 and no initial remainder, the
/// mission's CRC-8, worked out bit by bit.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The CRC.
fn crc8(bytes: &[u8]) -> u8 {
    let mut reg = 0u8;
    for &b in bytes {
        reg ^= b;
        for _ in 0..8 {
            reg = if reg & 0x80 != 0 {
                (reg << 1) ^ 0x07
            } else {
                reg << 1
            };
        }
    }
    reg
}

/// The CRC-16/CCITT-FALSE of bytes, the mission's CRC-16 (polynomial
/// 1021, initial remainder FFFF), worked out bit by bit.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The CRC.
fn crc16(bytes: &[u8]) -> u16 {
    let mut reg = 0xffffu16;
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

/// A packet of Agree or CrcFirst: '1' and '2', their CRC-8, '3', and
/// the CRC-16 of all that, the CRC-8 among it, as each covers the data
/// as it is sent.
///
/// # Returns
///
/// The bytes.
fn order_packet() -> Vec<u8> {
    let mut p = vec![b'1', b'2', crc8(b"12"), b'3'];
    let t = crc16(&p);
    p.extend(t.to_be_bytes());
    p
}

/// A packet of Tail: '1', the CRC-16 of the rest, '2', and the CRC-8 of
/// '2', as each covers the data as it is sent.
///
/// # Returns
///
/// The bytes.
fn tail_packet() -> Vec<u8> {
    let y = crc8(b"2");
    let x = crc16(&[b'1', b'2', y]);
    let [hi, lo] = x.to_be_bytes();
    vec![b'1', hi, lo, b'2', y]
}

/// The missions each reading reads, with the containers in them and the
/// packet each container's values encode as; check-order.xtce without
/// CrcFirst under `reject` and `document-order`, which refuse it.
///
/// # Returns
///
/// Each reading's flags, the document, its name, the SpaceSystem, and
/// each container's name with its packet.
#[allow(clippy::type_complexity)]
fn accepted() -> Vec<(
    String,
    String,
    &'static str,
    &'static str,
    Vec<&'static str>,
)> {
    let mut out = Vec::new();
    for r in ["reject", "document-order", "field-order", "as-received"] {
        let (text, names) = match r {
            "reject" | "document-order" => (agree_only(), vec!["Agree"]),
            _ => (doc("check-order.xtce"), vec!["Agree", "CrcFirst"]),
        };
        out.push((
            format!("check-order:{r},{TO_FIELD}"),
            text,
            "check-order.xtce",
            "Order",
            names,
        ));
    }
    for r in ["document-order", "as-received"] {
        out.push((
            format!("check-order:{r},{EXCLUDE}"),
            doc("check-order-tail.xtce"),
            "check-order-tail.xtce",
            "Tail",
            vec!["Tail"],
        ));
    }
    out
}

/// The packet a container's values encode as.
///
/// # Arguments
///
/// * `name` - The container's name.
///
/// # Returns
///
/// The bytes.
fn packet_of(name: &str) -> Vec<u8> {
    if name == "Tail" {
        tail_packet()
    } else {
        order_packet()
    }
}

/// Gives flags the life the test options need.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The same text, never freed.
fn leak(flags: &str) -> &'static str {
    Box::leak(flags.to_string().into_boxed_str())
}

/// Reads a document with readings, and gives the refusal.
///
/// # Arguments
///
/// * `text`  - The document.
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The refusal's text, as the command line words it.
fn refusal(text: &str, flags: &str) -> String {
    match try_compile_with(&[text], &Options::current(leak(flags))) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled"),
    }
}

#[test]
fn the_crcs_are_known_ones() {
    // CRC-8's and CRC-16/CCITT-FALSE's check values, of "123456789".
    assert_eq!(crc8(b"123456789"), 0xf4);
    assert_eq!(crc16(b"123456789"), 0x29b1);
}

#[test]
fn reject_refuses_where_the_readings_differ() {
    let got = refusal(&doc("check-order.xtce"), TO_FIELD);
    assert!(got.contains("/Order/CrcFirst:"), "{got}");
    assert!(!got.contains("/Order/Agree:"), "{got}");
    assert!(got.contains("check in field T2 may hold"), "{got}");
    assert!(got.contains("after it in the document"), "{got}");
    assert!(got.contains("(undefined 140)"), "{got}");
    assert!(got.contains("check-order:reject rejects it"), "{got}");
    assert!(
        got.contains("document-order, field-order, as-received"),
        "{got}"
    );
    let got = refusal(&doc("check-order-tail.xtce"), EXCLUDE);
    assert!(got.contains("check in field X may hold"), "{got}");
    assert!(got.contains("after it in the packet"), "{got}");
    // Checks listed and laid out in the order they are computed in, as
    // Agree's are, read the same under every reading.
    compile_with(&[&agree_only()], &Options::current(TO_FIELD));
}

#[test]
fn document_order_refuses_a_check_computed_before_a_field_it_holds() {
    let flags = format!("check-order:document-order,{TO_FIELD}");
    let got = refusal(&doc("check-order.xtce"), &flags);
    assert!(got.contains("/Order/CrcFirst:"), "{got}");
    assert!(
        got.contains("check in field T2 is computed before checksum field H2"),
        "{got}"
    );
    assert!(
        got.contains("--resolve-open check-order:as-received"),
        "{got}"
    );
}

#[test]
fn field_order_refuses_a_check_whose_bits_hold_a_later_field() {
    for flags in ["check-order:field-order", "check-order:tcsxtce-0"] {
        let got = refusal(
            &doc("check-order-tail.xtce"),
            &format!("{flags},{EXCLUDE}"),
        );
        assert!(got.contains("/Tail/Tail:"), "{got}");
        assert!(
            got.contains("among them checksum field Y, which encoding"),
            "{got}"
        );
    }
}

#[test]
fn as_received_refuses_checks_that_hold_each_others_fields() {
    // Under exclude-field, Agree's CRC-8 runs to the end too, past the
    // CRC-16, whose bits hold the CRC-8.
    let flags = format!("check-order:as-received,{EXCLUDE}");
    let got = refusal(&agree_only(), &flags);
    assert!(got.contains("fields H1, T1 hold one another's"), "{got}");
}

#[test]
fn the_run_time_codec_computes_each_check_as_its_reading_says() {
    for (flags, text, file, sys, names) in accepted() {
        let r = Resolutions::parse(flags.split(',')).unwrap();
        let m = dynxtce::Mission::read_from_with([(file, text.as_bytes())], &r)
            .unwrap_or_else(|e| panic!("{flags}: {e}"));
        for name in names {
            let bytes = packet_of(name);
            let c = m.container(m.top(), &format!("/{sys}/{name}")).unwrap();
            let mut scratch = m.scratch();
            let n = m.unpack(c, &bytes, &mut scratch).unwrap_or_else(|e| {
                panic!("{flags} {name}: {}", m.describe(&e))
            });
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            // Encoding computes the checks again, from the values alone.
            let mut out = Buffer::with_capacity(16);
            assert_eq!(
                m.pack(n, &store, &mut out).unwrap(),
                &bytes[..],
                "{flags} {name}"
            );
        }
    }
}

#[test]
fn the_generated_rust_computes_each_check_as_its_reading_says() {
    let o = order_packet();
    let p = order::CrcFirst::decode(&o).unwrap();
    assert_eq!((p.a, p.b, p.c), (b'1', b'2', b'3'));
    assert_eq!(p.to_bytes().unwrap(), o);
    let p = order::CrcFirst {
        a: b'1',
        b: b'2',
        c: b'3',
    };
    assert_eq!(p.to_bytes().unwrap(), o);
    let p = order::Agree::decode(&o).unwrap();
    assert_eq!(p.to_bytes().unwrap(), o);
    let t = tail_packet();
    let p = tail::Tail { a: b'1', b: b'2' };
    assert_eq!(p.to_bytes().unwrap(), t);
    assert!(tail::Tail::decode(&t).is_ok());
}

#[test]
fn the_generated_c_computes_each_check_as_its_reading_says() {
    for (flags, text, file, _, names) in accepted() {
        let m = compile_with(&[&text], &Options::current(leak(&flags)));
        let code = c::emit(&m, file, Some("sat_")).unwrap();
        let mut main = String::from("int main(void) {\n");
        for name in &names {
            let fields = if *name == "Tail" {
                "p.a = '1'; p.b = '2';"
            } else {
                "p.a = '1'; p.b = '2'; p.c = '3';"
            };
            main.push_str(&format!(
                "\t{{\n\t\tsat_{name} p;\n\t\tuint8_t out[16];\n\
                 \t\tsize_t n = 0;\n\t\tsat_{name}_init(&p);\n\t\t{fields}\n\
                 \t\tif (sat_{name}_encode(&p, out, sizeof out, &n, NULL) \
                 != 0)\n\t\t\treturn 1;\n\
                 \t\tfor (size_t i = 0; i < n; ++i)\n\
                 \t\t\tprintf(\"%02x\", out[i]);\n\t\tprintf(\"\\n\");\n\t}}\n"
            ));
        }
        main.push_str("\treturn 0;\n}\n");
        let Some(got) = run_c(&code, &main) else {
            return;
        };
        let want: Vec<String> =
            names.iter().map(|n| hex(&packet_of(n))).collect();
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

/// Writes bytes as hexadecimal text.
///
/// # Arguments
///
/// * `bytes` - The bytes.
///
/// # Returns
///
/// Two lowercase digits a byte.
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn the_generated_python_computes_each_check_as_its_reading_says() {
    for (flags, text, file, _, names) in accepted() {
        let mut script = String::from("import sat\n");
        for name in &names {
            let args = if *name == "Tail" {
                "a=49, b=50"
            } else {
                "a=49, b=50, c=51"
            };
            script.push_str(&format!(
                "print(sat.{name}({args}).to_bytes().hex())\n\
                 data = sat.{name}({args}).to_bytes()\n\
                 print(sat.{name}.decode(data).to_bytes().hex())\n"
            ));
        }
        let m = compile_with(&[&text], &Options::current(leak(&flags)));
        let code = python::emit(&m, file).unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let want: Vec<String> = names
            .iter()
            .flat_map(|n| [hex(&packet_of(n)), hex(&packet_of(n))])
            .collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{flags}");
    }
}

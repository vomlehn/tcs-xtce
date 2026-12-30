//! Tests of comparisons after entries a packet may leave out, on
//! `tests/mission/indirect-instances.xtce`: a parameter an
//! IndirectParameterRefEntry can choose, which the packet holds only
//! where the selector names it (Element Description, CCSDS 660.1-G-2,
//! 4.3.4.8.8), and an entry with an IncludeCondition. A comparison reads
//! the value of the parameter decoded last that the packet holds,
//! instance 0 being the current value (XTCE 1.3 schema,
//! ParameterInstanceRefType; Element Description 5.3.4), in the generated
//! Rust, C and Python alike. The Makefile generates the Rust; the C and
//! Python are generated here. The run-time codec's tests are in
//! tcsxtce-parse's `tests/indirect_instances.rs`.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `instance-zero:last`,
/// `absent-compare:absent-lowest`, `left-out-read:absent` and
/// `string-fixed-padding:keep-padding`.
#[path = "mission/indirect_instances.rs"]
mod ind;

use support::{run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use xtce::{compile_with, Options};

/// The readings the mission is generated with, as the Makefile's
/// IND_RES gives them.
const READINGS: &str = "instance-zero:last,absent-compare:absent-lowest,\
                        left-out-read:absent,\
                        string-fixed-padding:keep-padding";

/// Each packet tried: its container, its bytes, and Y's value, or `None`
/// where Y's IncludeCondition doesn't hold.
const PACKETS: [(&str, &[u8], Option<u8>); 9] = [
    // S names X, so H is its own entry's, 1.
    ("P", &[1, b'X', 0x2a, 7], Some(7)),
    // S names H, 2, decoded last.
    ("P", &[1, b'H', 2], None),
    ("P", &[2, b'H', 1, 7], Some(7)),
    // G is 0, so H's second entry is left out, and its first gives H.
    ("L", &[0, 5, 7], Some(7)),
    ("L", &[1, 5, 4], None),
    ("L", &[1, 4, 5, 7], Some(7)),
    // H equals G: S names G, 3, decoded last, and H is its own entry's.
    ("T", &[3, 4, b'G', 3, 7], Some(7)),
    // Each its own entry's.
    ("T", &[3, 4, b'X', 9], None),
    ("T", &[3, 3, b'X', 9, 7], Some(7)),
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/indirect-instances.xtce"))
        .unwrap()
}

/// Decodes a packet with the generated Rust and encodes it again.
///
/// # Arguments
///
/// * `data` - The packet.
/// * `y`    - Gives Y's value from the decoded packet.
///
/// # Returns
///
/// Y's value, as `Some(n)` or `None`; the packet must encode again to the
/// same bytes.
fn rust_y<P: Packet>(data: &[u8], y: impl Fn(&P) -> Option<u8>) -> String {
    let p = P::decode(data).unwrap();
    let again = p.to_bytes().unwrap();
    assert_eq!(again, data);
    format!("{:?}", y(&p))
}

#[test]
fn the_generated_rust_reads_the_value_the_packet_holds() {
    for (c, data, want) in PACKETS {
        let got = match c {
            "P" => rust_y::<ind::P>(data, |p| p.y),
            "L" => rust_y::<ind::L>(data, |p| p.y),
            _ => rust_y::<ind::T>(data, |p| p.y),
        };
        assert_eq!(got, format!("{want:?}"), "{c} {data:?}");
    }
}

#[test]
fn the_generated_c_reads_the_value_the_packet_holds() {
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = c::emit(&m, "indirect-instances.xtce", Some("sat_")).unwrap();
    let mut main = String::from(
        "#define SHOW(T, ...) do { \\\n\
         \tstatic const uint8_t d[] = { __VA_ARGS__ }; \\\n\
         \tsat_##T p; \\\n\
         \tif (sat_##T##_decode(&p, d, sizeof d, NULL) != 0) \\\n\
         \t\treturn 1; \\\n\
         \tif (p.has_y) printf(\"%u\\n\", (unsigned)p.y); \\\n\
         \telse printf(\"-\\n\"); \\\n\
         } while (0)\n\
         int main(void) {\n",
    );
    for (c, data, _) in PACKETS {
        let bytes: Vec<String> = data.iter().map(u8::to_string).collect();
        main.push_str(&format!("\tSHOW({c}, {});\n", bytes.join(", ")));
    }
    main.push_str("\treturn 0;\n}\n");
    let Some(got) = run_c(&code, &main) else {
        return;
    };
    let want: Vec<String> = PACKETS
        .iter()
        .map(|(_, _, y)| y.map_or("-".into(), |y| y.to_string()))
        .collect();
    assert_eq!(got.lines().collect::<Vec<_>>(), want);
}

#[test]
fn the_generated_python_reads_the_value_the_packet_holds() {
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = python::emit(&m, "indirect-instances.xtce").unwrap();
    let mut script = String::from("import sat\n");
    for (c, data, _) in PACKETS {
        script.push_str(&format!("print(sat.{c}.decode(bytes({data:?})).y)\n"));
    }
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    let want: Vec<String> = PACKETS
        .iter()
        .map(|(_, _, y)| y.map_or("None".into(), |y| y.to_string()))
        .collect();
    assert_eq!(out.lines().collect::<Vec<_>>(), want);
}

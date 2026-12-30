//! Tests of `--resolve-open container-segment-bits` (ambiguous 20) on
//! `tests/mission/segment-bits.xtce`: containers put back together from
//! ContainerSegmentRefEntry segments that add up to more than the
//! container. Under `first-bits` the last segment is short, under
//! `last-bits` the first, in the order of the segments' `order`
//! attributes where they have them; the short segment takes only the bits
//! of the container it holds, down to none of it, when it is cut to no
//! bits. The generated Rust and Python and the run-time codec are tested
//! here; cpp/tests/segment_bits_test.c runs the
//! generated C, as C and as C++. The Makefile generates the Rust; the
//! Python is generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `container-segment-bits:first-bits`.
#[path = "mission/segment_bits_first.rs"]
mod first;

/// The mission's Rust, generated with `container-segment-bits:last-bits`.
#[path = "mission/segment_bits_last.rs"]
mod last;

use support::top;
use tcs_xtce::emit::python;
use tcsxtce::packet::Packet;
use tcsxtce_parse::dynxtce::{self, Resolutions};
use xtce::{compile_with, Options};

/// The reading that leaves the last segment short, with the readings
/// Repeated needs, as the Makefile's SB_MORE gives them.
const FIRST: &str = "container-segment-bits:first-bits,\
                     repeat-count:count-extra,\
                     repeat-back-location:last-copy,\
                     unused-bits:must-be-zero,\
                     overlap:runtime-error";

/// The reading that leaves the first segment short, with the same others.
const LAST: &str = "container-segment-bits:last-bits,\
                    repeat-count:count-extra,\
                    repeat-back-location:last-copy,\
                    unused-bits:must-be-zero,\
                    overlap:runtime-error";

/// The packets of Plain, Ordered and Split under `first-bits`: A = 0xa1,
/// B = 0xb2, N = 0xc3 and X = 7, or W = 0xabcd, A = 0xef and X = 0x5a.
/// Plain's second segment holds only N; Ordered's first in the packet,
/// order 2, holds only N; Split's second segment holds W's low 4 bits
/// and A.
const FIRST_PACKETS: [[u8; 4]; 3] = [
    [0xa1, 0xb2, 7, 0xc3],
    [0xc3, 7, 0xa1, 0xb2],
    [0xab, 0xc5, 0xad, 0xef],
];

/// The same packets under `last-bits`: Plain's first segment holds only
/// A; Ordered's second in the packet, order 1, holds only A; Split's
/// first segment holds W's top 4 bits.
const LAST_PACKETS: [[u8; 4]; 3] = [
    [0xa1, 7, 0xb2, 0xc3],
    [0xb2, 0xc3, 7, 0xa1],
    [0xa5, 0xab, 0xcd, 0xef],
];

/// The values each packet holds, as the Python test prints them: Plain's
/// and Ordered's A, B, N and X, and Split's W, A and X.
const VALUES: [&str; 3] = ["161 178 195 7", "161 178 195 7", "43981 239 90"];

/// The packets of Zero and Repeated under `first-bits`, A = 0xa1, B =
/// 0xb2 and X = 7: Zero's last segment is cut to no bits, and the third
/// copy of Repeated's.
const FIRST_ZERO: [[u8; 3]; 2] = [[0xa1, 0xb2, 7], [7, 0xa1, 0xb2]];

/// The same packets under `last-bits`: Zero's first segment is cut to no
/// bits, and Repeated's first copy, so that Repeated's packet is the same.
const LAST_ZERO: [[u8; 3]; 2] = [[0xa1, 7, 0xb2], [7, 0xa1, 0xb2]];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/segment-bits.xtce"))
        .unwrap()
}

#[test]
fn the_generated_rust_lays_out_the_short_segment() {
    let [plain, ordered, split] = FIRST_PACKETS;
    let p = first::Plain::decode(&plain).unwrap();
    assert_eq!((p.a, p.b, p.n, p.x), (0xa1, 0xb2, 0xc3, 7));
    assert_eq!(p.to_bytes().unwrap(), plain);
    let p = first::Ordered::decode(&ordered).unwrap();
    assert_eq!((p.a, p.b, p.n, p.x), (0xa1, 0xb2, 0xc3, 7));
    assert_eq!(p.to_bytes().unwrap(), ordered);
    let p = first::Split::decode(&split).unwrap();
    assert_eq!((p.w_, p.a, p.x), (0xabcd, 0xef, 0x5a));
    assert_eq!(p.to_bytes().unwrap(), split);

    let [plain, ordered, split] = LAST_PACKETS;
    let p = last::Plain::decode(&plain).unwrap();
    assert_eq!((p.a, p.b, p.n, p.x), (0xa1, 0xb2, 0xc3, 7));
    assert_eq!(p.to_bytes().unwrap(), plain);
    let p = last::Ordered::decode(&ordered).unwrap();
    assert_eq!((p.a, p.b, p.n, p.x), (0xa1, 0xb2, 0xc3, 7));
    assert_eq!(p.to_bytes().unwrap(), ordered);
    let p = last::Split::decode(&split).unwrap();
    assert_eq!((p.w_, p.a, p.x), (0xabcd, 0xef, 0x5a));
    assert_eq!(p.to_bytes().unwrap(), split);
}

#[test]
fn the_generated_python_lays_out_the_short_segment() {
    for (flags, packets) in [(FIRST, FIRST_PACKETS), (LAST, LAST_PACKETS)] {
        let [plain, ordered, split] = packets
            .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>());
        let script = format!(
            r#"import sat
for name, hex in (("Plain", "{plain}"), ("Ordered", "{ordered}")):
    data = bytes.fromhex(hex)
    p = getattr(sat, name).decode(data)
    print(p.a, p.b, p.n, p.x)
    assert p.to_bytes() == data, name
data = bytes.fromhex("{split}")
p = sat.Split.decode(data)
print(p.w_, p.a, p.x)
assert p.to_bytes() == data, "Split"
"#
        );
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "segment-bits.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        assert_eq!(out.lines().collect::<Vec<_>>(), VALUES, "{flags}");
    }
}

#[test]
fn the_run_time_codec_lays_out_the_short_segment() {
    for (flags, packets) in [(FIRST, FIRST_PACKETS), (LAST, LAST_PACKETS)] {
        let r = Resolutions::parse([flags]).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("segment-bits.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        let names: [&[&str]; 3] = [
            &["A", "B", "N", "X"],
            &["A", "B", "N", "X"],
            &["W", "A", "X"],
        ];
        for ((c, bytes), (names, want)) in ["Plain", "Ordered", "Split"]
            .iter()
            .zip(packets)
            .zip(names.iter().zip(VALUES))
        {
            let node = m.container(m.top(), &format!("/Bits/{c}")).unwrap();
            let mut scratch = m.scratch();
            m.unpack(node, &bytes, &mut scratch).unwrap();
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            let got: Vec<String> = names
                .iter()
                .map(|n| {
                    let slot =
                        m.parameter(m.top(), &format!("/Bits/{n}")).unwrap();
                    match store.get(slot).unwrap() {
                        dynxtce::Datum::Int(v) => v.to_string(),
                        d => format!("{d:?}"),
                    }
                })
                .collect();
            assert_eq!(got.join(" "), want, "{flags} {c}");
            let mut buf = tcsxtce_parse::buffer::Buffer::with_capacity(16);
            let back = m.pack(node, &store, &mut buf).unwrap().to_vec();
            assert_eq!(back, bytes, "{flags} {c}");
        }
    }
}

#[test]
fn the_generated_rust_cuts_a_segment_to_no_bits() {
    let [zero, repeated] = FIRST_ZERO;
    let p = first::Zero::decode(&zero).unwrap();
    assert_eq!((p.a, p.b, p.x), (0xa1, 0xb2, 7));
    assert_eq!(p.to_bytes().unwrap(), zero);
    let p = first::Repeated::decode(&repeated).unwrap();
    assert_eq!((p.a, p.b, p.x), (0xa1, 0xb2, 7));
    assert_eq!(p.to_bytes().unwrap(), repeated);

    let [zero, repeated] = LAST_ZERO;
    let p = last::Zero::decode(&zero).unwrap();
    assert_eq!((p.a, p.b, p.x), (0xa1, 0xb2, 7));
    assert_eq!(p.to_bytes().unwrap(), zero);
    let p = last::Repeated::decode(&repeated).unwrap();
    assert_eq!((p.a, p.b, p.x), (0xa1, 0xb2, 7));
    assert_eq!(p.to_bytes().unwrap(), repeated);
}

#[test]
fn the_generated_python_cuts_a_segment_to_no_bits() {
    for (flags, packets) in [(FIRST, FIRST_ZERO), (LAST, LAST_ZERO)] {
        let [zero, repeated] = packets
            .map(|b| b.iter().map(|x| format!("{x:02x}")).collect::<String>());
        let script = format!(
            r#"import sat
for name, hex in (("Zero", "{zero}"), ("Repeated", "{repeated}")):
    data = bytes.fromhex(hex)
    p = getattr(sat, name).decode(data)
    print(p.a, p.b, p.x)
    assert p.to_bytes() == data, name
"#
        );
        let m = compile_with(&[&doc()], &Options::current(flags));
        let code = python::emit(&m, "segment-bits.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            ["161 178 7", "161 178 7"],
            "{flags}"
        );
    }
}

#[test]
fn the_run_time_codec_cuts_a_segment_to_no_bits() {
    for (flags, packets) in [(FIRST, FIRST_ZERO), (LAST, LAST_ZERO)] {
        let r = Resolutions::parse([flags]).unwrap();
        let m = dynxtce::Mission::read_from_with(
            [("segment-bits.xtce", doc().as_bytes())],
            &r,
        )
        .unwrap();
        for (c, bytes) in ["Zero", "Repeated"].iter().zip(packets) {
            let node = m.container(m.top(), &format!("/Bits/{c}")).unwrap();
            let mut scratch = m.scratch();
            m.unpack(node, &bytes, &mut scratch).unwrap();
            let mut store = m.store();
            store.commit(&scratch).unwrap();
            let got: Vec<String> = ["A", "B", "X"]
                .iter()
                .map(|n| {
                    let slot =
                        m.parameter(m.top(), &format!("/Bits/{n}")).unwrap();
                    match store.get(slot).unwrap() {
                        dynxtce::Datum::Int(v) => v.to_string(),
                        d => format!("{d:?}"),
                    }
                })
                .collect();
            assert_eq!(got.join(" "), "161 178 7", "{flags} {c}");
            let mut buf = tcsxtce_parse::buffer::Buffer::with_capacity(16);
            let back = m.pack(node, &store, &mut buf).unwrap().to_vec();
            assert_eq!(back, bytes, "{flags} {c}");
        }
    }
}

#[test]
fn reject_refuses_segments_with_more_bits_than_the_container() {
    let r = Resolutions::parse(["container-segment-bits:reject"]).unwrap();
    let got = match dynxtce::Mission::read_from_with(
        [("segment-bits.xtce", doc().as_bytes())],
        &r,
    ) {
        Err(e) => e.to_string(),
        Ok(_) => panic!("read, but container-segment-bits:reject refuses it"),
    };
    assert!(got.contains("container-segment-bits:reject"), "{got}");
}

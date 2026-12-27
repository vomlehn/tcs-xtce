//! Tests the codecs generated from `tests/mission/segments-whole.xtce`:
//! values and containers put together whole from their segments, where
//! tcs-xtce once left raw segments or refused them. Gapped's W is the two
//! copies of a segment entry 4 bits apart; Guarded's Y the two copies of
//! one under an IncludeCondition; Whole's container In the two segments
//! that share one IncludeCondition. The copies of an entry with no order
//! attribute are successive segments of the value, in packet order (XTCE
//! 1.3 schema, line 631: "parameter segments happen sequentially in
//! time"). The Makefile generates the Rust; the C and Python are
//! generated here, and the run-time codec is tested too.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust.
#[path = "mission/segments_whole.rs"]
mod sw;

use support::{assert_compiles, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::Packet;
use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::{self, Datum, Resolutions};
use xtce::{compile_with, Options};

/// The readings the mission needs, as the Makefile's SW_RES gives them.
const RES: &str =
    "segment-order:msb-first,repeat-count:count-all,unused-bits:unchecked";

/// Gapped's packet: W = 0xabcd, its bytes 4 bits apart, then T = 7.
const GAPPED: [u8; 3] = [0xab, 0x0c, 0xd7];

/// Guarded's packet with G = 1: Y = 0x1234, then N = 5.
const GUARDED: [u8; 4] = [1, 0x12, 0x34, 5];

/// Guarded's packet with G = 0: no Y, then N = 5.
const UNGUARDED: [u8; 2] = [0, 5];

/// Whole's packet with G = 1: In's A = 0xa1, N = 7, then In's B = 0xb2.
const WHOLE: [u8; 4] = [1, 0xa1, 7, 0xb2];

/// Whole's packet with G = 0: no In, then N = 7.
const NO_WHOLE: [u8; 2] = [0, 7];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/segments-whole.xtce"))
        .unwrap()
}

#[test]
fn the_generated_rust_puts_the_values_together() {
    let p = sw::Gapped { w_: 0xabcd, t: 7 };
    assert_eq!(p.to_bytes().unwrap(), GAPPED);
    assert_eq!(sw::Gapped::decode(&GAPPED).unwrap(), p);
    for (y, bytes) in [(Some(0x1234), &GUARDED[..]), (None, &UNGUARDED)] {
        let p = sw::Guarded {
            g: bytes[0],
            y,
            n: 5,
        };
        assert_eq!(p.to_bytes().unwrap(), bytes);
        assert_eq!(sw::Guarded::decode(bytes).unwrap(), p);
    }
    for (ab, bytes) in [(Some((0xa1, 0xb2)), &WHOLE[..]), (None, &NO_WHOLE)] {
        let p = sw::Whole {
            g: bytes[0],
            a: ab.map(|v| v.0),
            n: 7,
            b: ab.map(|v| v.1),
        };
        assert_eq!(p.to_bytes().unwrap(), bytes);
        assert_eq!(sw::Whole::decode(bytes).unwrap(), p);
    }
}

#[test]
fn the_generated_c_puts_the_values_together() {
    let m = compile_with(&[&doc()], &Options::current(RES));
    let code = c::emit(&m, "segments-whole.xtce", Some("sat_")).unwrap();
    let main = r#"
static const uint8_t gapped[] = {0xab, 0x0c, 0xd7};
static const uint8_t guarded[] = {1, 0x12, 0x34, 5};
static const uint8_t unguarded[] = {0, 5};
static const uint8_t whole[] = {1, 0xa1, 7, 0xb2};
static const uint8_t no_whole[] = {0, 7};

int main(void) {
	sat_Gapped gp;
	sat_Guarded gd;
	sat_Whole wh;
	if (sat_Gapped_decode(&gp, gapped, sizeof gapped, NULL) != XTCE_PK_OK)
		return 1;
	printf("%x %x\n", (unsigned)gp.w_, (unsigned)gp.t);
	if (sat_Guarded_decode(&gd, guarded, sizeof guarded, NULL)
	    != XTCE_PK_OK)
		return 2;
	printf("%d %x %x\n", gd.has_y, (unsigned)gd.y, (unsigned)gd.n);
	if (sat_Guarded_decode(&gd, unguarded, sizeof unguarded, NULL)
	    != XTCE_PK_OK)
		return 3;
	printf("%d %x\n", gd.has_y, (unsigned)gd.n);
	if (sat_Whole_decode(&wh, whole, sizeof whole, NULL) != XTCE_PK_OK)
		return 4;
	printf("%d %x %x %d %x\n", wh.has_a, (unsigned)wh.a, (unsigned)wh.n,
		wh.has_b, (unsigned)wh.b);
	if (sat_Whole_decode(&wh, no_whole, sizeof no_whole, NULL)
	    != XTCE_PK_OK)
		return 5;
	printf("%d %x %d\n", wh.has_a, (unsigned)wh.n, wh.has_b);
	return 0;
}
"#;
    if let Some(got) = run_c(&code, main) {
        assert_eq!(got, "abcd 7\n1 1234 5\n0 5\n1 a1 7 1 b2\n0 7 0\n");
        assert_compiles(&code, &["c", "c++"]);
    }
}

#[test]
fn the_generated_python_puts_the_values_together() {
    let script = r#"import sat
for name, hexes in (("Gapped", ["ab0cd7"]),
                    ("Guarded", ["01123405", "0005"]),
                    ("Whole", ["01a107b2", "0007"])):
    for h in hexes:
        data = bytes.fromhex(h)
        p = getattr(sat, name).decode(data)
        print(name, p)
        assert p.to_bytes() == data, name
"#;
    let m = compile_with(&[&doc()], &Options::current(RES));
    let code = python::emit(&m, "segments-whole.xtce").unwrap();
    let Some(out) = run_python(&code, script) else {
        return;
    };
    let got: Vec<&str> = out.lines().collect();
    assert_eq!(
        got,
        [
            "Gapped Gapped{w_=43981, t=7}",
            "Guarded Guarded{g=1, y=4660, n=5}",
            "Guarded Guarded{g=0, y=none, n=5}",
            "Whole Whole{g=1, a=161, n=7, b=178}",
            "Whole Whole{g=0, a=none, n=7, b=none}",
        ]
    );
}

#[test]
fn the_run_time_codec_puts_the_values_together() {
    let r = Resolutions::parse(RES.split(',')).unwrap();
    let m = dynxtce::Mission::read_from_with(
        [("segments-whole.xtce", doc().as_bytes())],
        &r,
    )
    .unwrap();
    let cases: [(&str, &[u8], &[&str], &str); 5] = [
        ("Gapped", &GAPPED, &["W", "T"], "43981 7"),
        ("Guarded", &GUARDED, &["G", "Y", "N"], "1 4660 5"),
        ("Guarded", &UNGUARDED, &["G", "Y", "N"], "0 - 5"),
        ("Whole", &WHOLE, &["G", "A", "N", "B"], "1 161 7 178"),
        ("Whole", &NO_WHOLE, &["G", "A", "N", "B"], "0 - 7 -"),
    ];
    for (c, bytes, names, want) in cases {
        let node = m.container(m.top(), &format!("/Sw/{c}")).unwrap();
        let mut scratch = m.scratch();
        m.unpack(node, bytes, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let got: Vec<String> = names
            .iter()
            .map(|n| {
                let slot = m.parameter(m.top(), &format!("/Sw/{n}")).unwrap();
                match store.get(slot) {
                    Some(Datum::Int(v)) => v.to_string(),
                    Some(d) => format!("{d:?}"),
                    None => "-".into(),
                }
            })
            .collect();
        assert_eq!(got.join(" "), want, "{c} {bytes:02x?}");
        let mut buf = Buffer::with_capacity(16);
        let back = m.pack(node, &store, &mut buf).unwrap().to_vec();
        assert_eq!(back, bytes, "{c}");
    }
}

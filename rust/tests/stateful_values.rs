//! Tests of the values the generated codecs keep from one packet to the
//! next, in the current value table (`docs/cvt-design.rst`, "Values the
//! generated codecs keep, and the following packet"), on
//! `tests/stateful-values/stateful-values.xtce`: a condition reading a
//! value its packet left out reads the value from the last packet that
//! held it (undefined 37), and, under `--resolve-open
//! calibrated-self:previous-value`, a MathOperationCalibrator's
//! ThisParameterOperand reads its parameter's previous calibrated value,
//! starting from its initialValue (ambiguous 23). A value the table has
//! none of yet fails the packet with NoValueYet under the packet-error
//! readings of `no-value-yet-decode` and `no-value-yet-calibrator`
//! (undefined 129), and decoding without the table fails with
//! NeedsTable, in the generated Rust, C and Python alike. The Makefile
//! generates the Rust; the C and Python are generated here. The run-time
//! codec's tests are in tcsxtce-parse's `tests/cvt_decode.rs`.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with [`READINGS`].
#[path = "mission/stateful_values.rs"]
mod sv;

use support::{assert_compiles, have_cc, run_c, run_python, top};
use tcs_xtce::emit::{c, python};
use tcsxtce::packet::{Packet, PacketError};
use xtce::{compile_with, Options};

/// The readings the mission is generated with, as the Makefile's SV_RES
/// gives them.
const READINGS: &str = "calibrated-self:previous-value,\
                        no-value-yet-decode:packet-error,\
                        no-value-yet-calibrator:packet-error,\
                        calibrated-rounding:half-up";

/// The packets of P decoded in turn with one table, each committed once
/// decoded: M, then X where M is 1, then Y where X is 5.
const PS: [&[u8]; 5] = [
    // X left out, and no packet has held it: NoValueYet.
    &[0],
    // X is 5, so Y is there.
    &[1, 5, 7],
    // X left out: the table's 5, so Y is there.
    &[0, 7],
    // X is 4, so Y is left out.
    &[1, 4],
    // X left out: the table's 4, so Y is left out.
    &[0],
];

/// What each language prints: decoding P's first packet without the
/// table, then each of [`PS`] with it, then two packets of Q, each N
/// counting on from the last, the first from its initialValue, 10, then
/// a packet of R, whose K has no initialValue.
const WANT: [&str; 9] = [
    "NeedsTable /Sat/P",
    "NoValueYet /Sat/X",
    "y=7",
    "y=7",
    "y=-",
    "y=-",
    "n=11",
    "n=12",
    "NoValueYet /Sat/K",
];

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    let path = top().join("tests/stateful-values/stateful-values.xtce");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Gives the line printed for a packet that failed.
///
/// # Arguments
///
/// * `e` - Why it failed.
///
/// # Returns
///
/// The error's kind, and the parameter of a NoValueYet or the container
/// of a NeedsTable.
fn failed(e: &PacketError) -> String {
    let (first, second) = e.names();
    let name = if second.is_empty() { first } else { second };
    format!("{} {name}", e.kind())
}

#[test]
fn the_generated_rust_keeps_values_between_packets() {
    let mut out = Vec::new();
    out.push(failed(&sv::P::decode(PS[1]).unwrap_err()));
    let mut cvt = sv::Cvt::default();
    for data in PS {
        match sv::P::decode_with(data, &cvt) {
            Ok(p) => {
                // It encodes again to the same bytes, with the same table.
                let mut buf = tcsxtce::Buffer::with_capacity(8);
                p.encode_with(&mut buf, &cvt).unwrap();
                assert_eq!(buf.as_bytes(), data);
                p.commit(&mut cvt);
                let y = p.y.map_or("-".to_string(), |y| y.to_string());
                out.push(format!("y={y}"));
            }
            Err(e) => out.push(failed(&e)),
        }
    }
    for data in [[0u8], [9]] {
        let q = sv::Q::decode_with(&data, &cvt).unwrap();
        q.commit(&mut cvt);
        out.push(format!("n={}", q.n));
    }
    out.push(failed(&sv::R::decode_with(&[0], &cvt).unwrap_err()));
    assert_eq!(out, WANT);
}

#[test]
fn the_generated_rust_table_is_send_and_sync() {
    // The generated module asserts it too, as it does every type.
    tcsxtce::assert_send_sync::<sv::Cvt>();
}

#[test]
fn the_generated_c_keeps_values_between_packets() {
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = c::emit(&m, "stateful-values.xtce", Some("sat_")).unwrap();
    if have_cc() {
        assert_compiles(&code, &["c", "c++"]);
    }
    let mut main = String::from(
        "static void fail(int r, const xtce_pk_error* e) {\n\
         \tprintf(\"%s %s\\n\", xtce_pk_error_kind(r), e->detail != NULL \
         && r != XTCE_PK_NEEDS_TABLE ? e->detail : e->field);\n\
         }\n\
         #define P_(...) do { \\\n\
         \tstatic const uint8_t d[] = { __VA_ARGS__ }; \\\n\
         \tsat_P p; uint8_t b[8]; size_t n = 0; \\\n\
         \tint r = sat_P_decode_with(&p, d, sizeof d, &cvt, &e); \\\n\
         \tif (r != 0) { fail(r, &e); break; } \\\n\
         \tif (sat_P_encode_with(&p, b, sizeof b, &n, &cvt, &e) != 0 \\\n\
         \t    || n != sizeof d || memcmp(b, d, n) != 0) \\\n\
         \t\treturn 1; \\\n\
         \tsat_P_commit(&p, &cvt); \\\n\
         \tif (p.has_y) printf(\"y=%u\\n\", (unsigned)p.y); \\\n\
         \telse printf(\"y=-\\n\"); \\\n\
         } while (0)\n\
         int main(void) {\n\
         \tsat_Cvt cvt;\n\
         \txtce_pk_error e;\n\
         \tsat_P p0;\n\
         \tstatic const uint8_t d0[] = { 1, 5, 7 };\n\
         \tsat_Cvt_init(&cvt);\n\
         \tfail(sat_P_decode(&p0, d0, sizeof d0, &e), &e);\n",
    );
    for data in PS {
        let bytes: Vec<String> = data.iter().map(u8::to_string).collect();
        main.push_str(&format!("\tP_({});\n", bytes.join(", ")));
    }
    main.push_str(
        "\tfor (int i = 0; i < 2; i++) {\n\
         \t\tconst uint8_t d[] = { (uint8_t)(i * 9) };\n\
         \t\tsat_Q q;\n\
         \t\tif (sat_Q_decode_with(&q, d, sizeof d, &cvt, &e) != 0)\n\
         \t\t\treturn 1;\n\
         \t\tsat_Q_commit(&q, &cvt);\n\
         \t\tprintf(\"n=%g\\n\", q.n);\n\
         \t}\n\
         \t{\n\
         \t\tconst uint8_t d[] = { 0 };\n\
         \t\tsat_R k;\n\
         \t\tfail(sat_R_decode_with(&k, d, sizeof d, &cvt, &e), &e);\n\
         \t}\n\
         \treturn 0;\n}\n",
    );
    let Some(got) = run_c(&code, &main) else {
        return;
    };
    assert_eq!(got.lines().collect::<Vec<_>>(), WANT);
}

#[test]
fn the_generated_python_keeps_values_between_packets() {
    let m = compile_with(&[&doc()], &Options::current(READINGS));
    let code = python::emit(&m, "stateful-values.xtce").unwrap();
    let mut script = String::from(
        "from tcsxtce import ManagedBuffer\n\
         from tcsxtce.packet import PacketError\n\
         import sat\n\
         def fail(e):\n\
         \tprint(e.kind, e.what[-1])\n\
         try:\n\
         \tsat.P.decode(bytes([1, 5, 7]))\n\
         except PacketError as e:\n\
         \tfail(e)\n\
         cvt = sat.Cvt()\n\
         for d in (",
    );
    for data in PS {
        script.push_str(&format!("bytes({data:?}), "));
    }
    script.push_str(
        "):\n\
         \ttry:\n\
         \t\tp = sat.P.decode_with(d, cvt)\n\
         \texcept PacketError as e:\n\
         \t\tfail(e)\n\
         \t\tcontinue\n\
         \tbuf = ManagedBuffer(8)\n\
         \tp.encode_with(buf, cvt)\n\
         \tassert buf.getvalue() == d\n\
         \tp.commit(cvt)\n\
         \tprint('y=-' if p.y is None else f'y={p.y}')\n\
         for d in (bytes([0]), bytes([9])):\n\
         \tq = sat.Q.decode_with(d, cvt)\n\
         \tq.commit(cvt)\n\
         \tprint(f'n={q.n:g}')\n\
         try:\n\
         \tsat.R.decode_with(bytes([0]), cvt)\n\
         except PacketError as e:\n\
         \tfail(e)\n",
    );
    let Some(out) = run_python(&code, &script) else {
        return;
    };
    assert_eq!(out.lines().collect::<Vec<_>>(), WANT);
}

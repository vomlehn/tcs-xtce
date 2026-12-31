//! Tests of `--resolve-open auto-invert-count` and
//! `auto-invert-lock-loss` (ambiguous 114), what an AutoInvert's
//! `badFramesToAutoInvert` counts and whether losing the lock undoes the
//! inversion, on `tests/mission/auto-invert.xtce`, read with
//! `sync-check:consecutive` and `frames-given:from-locking-frame`: their
//! `reject`, which refuses the stream; `bits-searched` and
//! `failed-verify`; and `keep` and `revert`. Each is tried in the run-time
//! codec and in the generated Rust, C and Python.
//! The Makefile generates the Rust, with `failed-verify` and `revert`; the
//! C and Python are generated here.

#[path = "../tcsxtce-parse/tests/xtce/mod.rs"]
mod xtce;

mod support;

/// The mission's Rust, generated with `auto-invert-count:failed-verify`
/// and `auto-invert-lock-loss:revert`.
#[path = "mission/auto_invert.rs"]
mod inv;

use std::sync::Arc;
use support::{run_c, top};
use tcs_xtce::emit::{c, python};
use tcsxtce_parse::dynxtce::{self, Resolutions};
use tcsxtce_parse::model::Error;
use tcsxtce_parse::setting::Spelling;
use xtce::{compile_with, try_compile_with, Options};

/// The sync-check reading the mission is read with, and frames-given's
/// `from-locking-frame`, as the tests count states, not frames.
const SYNC: &str = "sync-check:consecutive,frames-given:from-locking-frame";

/// Three frames' worth of bits, and more, with no pattern: searching
/// them in vain inverts the stream under `bits-searched` alone.
const ZEROS: [u8; 8] = [0; 8];

/// Three patterns, each a frame from a missing one: three failed attempts
/// to verify, which invert the stream under `failed-verify` alone, with
/// less than three frames' worth of bits searched between them.
const FAILS: [u8; 14] = [0xa5, 0, 0, 0, 0xa5, 0, 0, 0, 0xa5, 0, 0, 0, 0, 0];

/// Under `bits-searched`: three frames' worth of zeros, which invert the
/// stream, then three frames whose patterns are inverted, which lock it
/// as it is inverted, then two without, which lose the lock.
const LOSS_SEARCHED: [u8; 15] = [
    0, 0, 0, 0, 0, 0, 0x5a, 0xff, 0x5a, 0xff, 0x5a, 0xff, 0, 0, 0,
];

/// Under `failed-verify`: [`FAILS`]'s three failed attempts, which invert
/// the stream, then three frames whose patterns are inverted, which lock
/// it as it is inverted, then two without, which lose the lock.
const LOSS_FAILED: [u8; 22] = [
    0xa5, 0, 0, 0, 0xa5, 0, 0, 0, 0xa5, 0, 0, 0, 0x5a, 0xff, 0x5a, 0xff, 0x5a,
    0xff, 0, 0, 0, 0,
];

/// Each pair of readings, the default `reject`s apart.
const READINGS: [(&str, &str); 4] = [
    ("bits-searched", "keep"),
    ("bits-searched", "revert"),
    ("failed-verify", "keep"),
    ("failed-verify", "revert"),
];

/// Gives the flags of a pair of readings.
///
/// # Arguments
///
/// * `count` - The auto-invert-count reading.
/// * `loss`  - The auto-invert-lock-loss reading.
///
/// # Returns
///
/// The `--resolve-open` value, never freed, as the test options need.
fn flags(count: &str, loss: &str) -> &'static str {
    let f = format!(
        "{SYNC},auto-invert-count:{count},auto-invert-lock-loss:{loss}"
    );
    Box::leak(f.into_boxed_str())
}

/// Gives what a pair of readings makes of each stream of bytes tried:
/// the bytes, and whether the stream is inverted after them, with how
/// many times it has entered Lock.
///
/// # Arguments
///
/// * `count` - The auto-invert-count reading.
/// * `loss`  - The auto-invert-lock-loss reading.
///
/// # Returns
///
/// Each stream, whether it is left inverted, and its locks.
fn cases(count: &str, loss: &str) -> Vec<(Vec<u8>, bool, u64)> {
    let searched = count == "bits-searched";
    let lost = if searched {
        LOSS_SEARCHED.to_vec()
    } else {
        LOSS_FAILED.to_vec()
    };
    vec![
        (ZEROS.to_vec(), searched, 0),
        (FAILS.to_vec(), !searched, 0),
        (lost, loss == "keep", 1),
    ]
}

/// Reads the mission.
///
/// # Returns
///
/// The document's text.
fn doc() -> String {
    std::fs::read_to_string(top().join("tests/mission/auto-invert.xtce"))
        .unwrap()
}

/// Reads the mission with readings, and gives the refusal.
///
/// # Arguments
///
/// * `flags` - The `--resolve-open` readings.
///
/// # Returns
///
/// The refusal's text, as the command line words it.
fn refusal(flags: &'static str) -> String {
    match try_compile_with(&[&doc()], &Options::current(flags)) {
        Err(Error::Unsupported(m)) => m.render(Spelling::CommandLine),
        Err(e) => panic!("{flags}: {}, not Unsupported: {e}", e.class()),
        Ok(_) => panic!("{flags}: compiled"),
    }
}

#[test]
fn reject_refuses_an_auto_invert() {
    let got = refusal(SYNC);
    assert!(got.contains("/Inv/Inv"), "{got}");
    assert!(got.contains("badFramesToAutoInvert=\"3\""), "{got}");
    assert!(got.contains("(ambiguous 114)"), "{got}");
    assert!(got.contains("auto-invert-count:reject rejects it"), "{got}");
    assert!(got.contains("bits-searched, failed-verify"), "{got}");
    let got = refusal("sync-check:consecutive,auto-invert-count:bits-searched");
    assert!(
        got.contains("auto-invert-lock-loss:reject rejects it"),
        "{got}"
    );
    assert!(got.contains("keep, revert"), "{got}");
    // tcs-xtce 0's readings.
    let r = Resolutions::parse([
        SYNC,
        "auto-invert-count:tcsxtce-0,auto-invert-lock-loss:tcsxtce-0",
    ])
    .unwrap();
    assert_eq!(r.get("auto-invert-count"), "bits-searched");
    assert_eq!(r.get("auto-invert-lock-loss"), "keep");
}

#[test]
fn the_run_time_codec_inverts_as_its_readings_say() {
    for (count, loss) in READINGS {
        let f = flags(count, loss);
        let r = Resolutions::parse(f.split(',')).unwrap();
        let m = Arc::new(
            dynxtce::Mission::read_from_with(
                [("auto-invert.xtce", doc().as_bytes())],
                &r,
            )
            .unwrap_or_else(|e| panic!("{f}: {e}")),
        );
        for (data, inverted, locks) in cases(count, loss) {
            let mut s = m.stream("/Inv/Inv").unwrap();
            s.push(&data, |_| {}).unwrap();
            let st = s.sync_status(0).unwrap();
            assert_eq!((st.inverted, st.entered[2]), (inverted, locks), "{f}");
        }
    }
}

#[test]
fn the_generated_rust_inverts_as_its_readings_say() {
    for (data, inverted, locks) in cases("failed-verify", "revert") {
        let mut s = inv::InvStream::new();
        let mut frames = 0;
        s.push(&data, |_| frames += 1).unwrap();
        let st = s.status();
        assert_eq!((st.inverted, st.entered[2]), (inverted, locks));
        // Locked, it gives the frame before the one that lost the lock.
        assert_eq!(frames > 0, locks > 0);
    }
}

#[test]
fn the_generated_c_inverts_as_its_readings_say() {
    for (count, loss) in READINGS {
        let f = flags(count, loss);
        let m = compile_with(&[&doc()], &Options::current(f));
        let code = c::emit(&m, "auto-invert.xtce", Some("sat_")).unwrap();
        let mut main = String::from(
            "static void skip(void* ctx, const uint8_t* f, size_t n) {\n\
             \t(void)ctx;\n\t(void)f;\n\t(void)n;\n}\n\nint main(void) {\n",
        );
        for (data, _, _) in cases(count, loss) {
            let bytes: Vec<String> =
                data.iter().map(|b| format!("{b:#04x}")).collect();
            main.push_str(&format!(
                "\t{{\n\t\tstatic const uint8_t d[] = {{{}}};\n\
                 \t\tsat_InvStream s;\n\t\tsat_InvStream_init(&s);\n\
                 \t\tsat_InvStream_push(&s, d, sizeof d, skip, NULL, NULL);\n\
                 \t\txtce_pk_sync_status st = \
                 xtce_pk_frame_sync_status(&s.sync);\n\
                 \t\tprintf(\"%d %llu\\n\", st.inverted ? 1 : 0, \
                 (unsigned long long)st.entered[XTCE_PK_LOCK]);\n\t}}\n",
                bytes.join(", ")
            ));
        }
        main.push_str("\treturn 0;\n}\n");
        let Some(got) = run_c(&code, &main) else {
            return;
        };
        let want: Vec<String> = cases(count, loss)
            .iter()
            .map(|(_, i, l)| format!("{} {l}", u8::from(*i)))
            .collect();
        assert_eq!(got.lines().collect::<Vec<_>>(), want, "{f}");
    }
}

#[test]
fn the_generated_python_inverts_as_its_readings_say() {
    for (count, loss) in READINGS {
        let f = flags(count, loss);
        let mut script = String::from("import sat\n");
        for (data, _, _) in cases(count, loss) {
            script.push_str(&format!(
                "s = sat.InvStream()\ns.push(bytes({data:?}))\n\
                 st = s.status()\nprint(int(st.inverted), st.entered[2])\n"
            ));
        }
        let m = compile_with(&[&doc()], &Options::current(f));
        let code = python::emit(&m, "auto-invert.xtce").unwrap();
        let Some(out) = support::run_python(&code, &script) else {
            return;
        };
        let want: Vec<String> = cases(count, loss)
            .iter()
            .map(|(_, i, l)| format!("{} {l}", u8::from(*i)))
            .collect();
        assert_eq!(out.lines().collect::<Vec<_>>(), want, "{f}");
    }
}

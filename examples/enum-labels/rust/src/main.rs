//! Encodes and decodes a probe's status, described by modes.xtce, using the
//! code tcs-xtce generated into probe.rs.
//!
//! The status's mode is an enumeration, and everything that depends on it
//! names a label: Target is there only in SCIENCE mode and Station only in
//! DOWNLINK mode, a SafeStatus is a Status in SAFE mode, and the mode's alarm
//! is a warning in SAFE mode and a watch in TEST mode.  So this program names
//! labels too, never numbers.  The C, C++ and Python versions of this
//! program print identical output.

mod probe;

use probe::{ModeType, ReasonType, SafeStatus, Status, StatusKind};
use std::process::exit;
use tcsxtce::packet::{Alarms, Packet};

fn fail(msg: String) -> ! {
    eprintln!("enum-labels: {msg}");
    exit(1);
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Parses hex digits as bytes.
///
/// # Arguments
///
/// * `h` - Two hex digits per byte.
///
/// # Returns
///
/// The bytes.
fn bytes(h: &str) -> Vec<u8> {
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).unwrap())
        .collect()
}

/// Encodes a packet and prints it, exiting with status 1 if it can't be
/// encoded.
///
/// # Arguments
///
/// * `p` - The packet.
///
/// # Returns
///
/// The encoded bytes.
fn encode<P: Packet + std::fmt::Display>(p: &P) -> Vec<u8> {
    match p.to_bytes() {
        Ok(b) => {
            println!("encode {p} -> {}", hex(&b));
            b
        }
        Err(e) => fail(format!("encoding {p}: {e}")),
    }
}

/// Decodes a status of either kind and prints it, with its alarms,
/// exiting with status 1 if it can't be decoded.
///
/// # Arguments
///
/// * `b` - The encoded status.
///
/// # Returns
///
/// The decoded status.
fn decode(b: &[u8]) -> StatusKind {
    match StatusKind::decode(b) {
        Ok(p) => {
            // The caller owns the list; in flight code it is made once.
            let mut a = Alarms::<{ StatusKind::ALARMS }>::new();
            if let Err(e) = p.alarms(&mut a) {
                fail(format!("judging the alarms of {}: {e}", hex(b)));
            }
            println!("decode {} -> {p} | alarms: {a}", hex(b));
            p
        }
        Err(e) => fail(format!("decoding {}: {e}", hex(b))),
    }
}

/// Prints the modes' labels, then encodes and decodes statuses by label.
fn main() {
    // Labels name the values, and one label can name a range of them.
    for v in [0, 2, 20, 40] {
        match ModeType(v).label() {
            Some(l) => println!("mode {v} is {l}"),
            None => println!("mode {v} has no label"),
        }
    }

    // One status in each mode but SAFE, which is a SafeStatus: its
    // restriction fixes the mode, so the structure has no mode field.
    let statuses = [
        Status {
            mode: ModeType::IDLE,
            battery: 80,
            ..Status::default()
        },
        Status {
            mode: ModeType::SCIENCE,
            battery: 75,
            target: Some(1234),
            ..Status::default()
        },
        Status {
            mode: ModeType::DOWNLINK,
            battery: 70,
            station: Some(7),
            ..Status::default()
        },
    ];
    let safe = SafeStatus {
        battery: 9,
        reason: ReasonType::LOW_POWER,
        ..SafeStatus::default()
    };
    let mut packets: Vec<Vec<u8>> = statuses.iter().map(encode).collect();
    packets.push(encode(&safe));

    // Decoding picks the SafeStatus by its mode's label, SAFE.
    for (i, b) in packets.iter().enumerate() {
        let p = decode(b);
        let back = match (i, &p) {
            (3, StatusKind::SafeStatus(s)) => *s == safe,
            (_, StatusKind::Status(s)) => i < 3 && *s == statuses[i],
            _ => false,
        };
        if !back {
            fail(format!("{} decoded to {p}", hex(b)));
        }
    }

    // A value in TEST's range encodes again as it was.
    let p = decode(&bytes("1463"));
    if hex(&p.to_bytes().unwrap()) != "1463" {
        fail("1463 encodes again as something else".into());
    }

    // A value no label names is refused.
    match StatusKind::decode(&bytes("2850")) {
        Ok(p) => fail(format!("2850 decoded to {p}")),
        Err(e) => println!("decode 2850 -> error:{} ({e})", e.kind()),
    }

    // SCIENCE mode needs a Target.
    let s = Status {
        mode: ModeType::SCIENCE,
        battery: 50,
        ..Status::default()
    };
    match s.to_bytes() {
        Ok(b) => fail(format!("encoding {s} gave {}", hex(&b))),
        Err(e) => println!("encode {s} -> error:{} ({e})", e.kind()),
    }
}

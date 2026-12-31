//! Tests of the packet codecs generated from `tests/mission/demo.xtce`.
//!
//! Decoding of hand-built packets is checked across languages by
//! `tests/packet_check.sh`; these tests cover encoding from structs.

#[path = "mission/demo.rs"]
mod demo;
mod support;

use demo::*;
use support::unhex;
use tcsxtce::packet::{Batch, Codec, Packet, PacketError};

/// Builds the Housekeeping packet the tests encode.
///
/// # Returns
///
/// A packet with every field set to a distinctive in-range value.
fn housekeeping() -> Housekeeping {
    Housekeeping {
        sec_hdr_flag: true,
        seq_flags: SeqFlagsType::UNSEGMENTED,
        seq_count: 42,
        mode: ModeType::NOMINAL,
        temperature: 25.0,
        battery_voltage: 12.0,
        charging: true,
        bus_current: 1.5,
        uptime: 0x0102_0304,
        attitude: 1.5,
        delta: -2,
        offset: -5,
        trim: -3,
        ..Default::default()
    }
}

#[test]
fn encodes_with_inherited_constants() {
    let bytes = housekeeping().to_bytes().unwrap();
    // APID 100 and packet type TM come from the restriction criteria.
    assert_eq!(&bytes[..2], &[0x08, 0x64]);
    assert_eq!(bytes.len(), Housekeeping::MAX_BYTES);
    match CCSDSPacketKind::decode(&bytes).unwrap() {
        CCSDSPacketKind::Housekeeping(hk) => {
            assert_eq!(hk.mode, ModeType::NOMINAL);
            // 25 degC is quantized by the 8-bit spline encoding.
            assert!((hk.temperature - 25.0).abs() < 0.5);
            assert_eq!(hk.trim, -3);
        }
        other => panic!("decoded as {other}"),
    }
}

#[test]
fn dispatches_to_derived_containers() {
    let base = housekeeping();
    let science = ScienceHousekeeping {
        temperature: 20.0,
        science_count: u64::MAX,
        seq_count: base.seq_count,
        ..Default::default()
    };
    let bytes = science.to_bytes().unwrap();
    let kind = CCSDSPacketKind::decode(&bytes).unwrap();
    assert!(matches!(
        kind,
        CCSDSPacketKind::ScienceHousekeeping(ref s)
            if s.science_count == u64::MAX
    ));
    // Its base container's entries end before the packet does: decoding
    // ignores the bytes after them, and PacketLength, an ordinary field.
    assert_eq!(
        Housekeeping::decode(&bytes).unwrap().seq_count,
        science.seq_count
    );
}

#[test]
fn encoding_checks_criteria_and_ranges() {
    let hot = ScienceHousekeeping {
        temperature: 45.0,
        ..Default::default()
    };
    assert_eq!(hot.to_bytes().unwrap_err().kind(), "Mismatch");

    let mut hk = housekeeping();
    hk.seq_count = 1 << 14;
    assert_eq!(
        hk.to_bytes(),
        Err(PacketError::OutOfRange { field: "SeqCount" })
    );

    let mut hk = housekeeping();
    hk.temperature = 150.0;
    assert_eq!(hk.to_bytes().unwrap_err().kind(), "Calibration");

    let mut hk = housekeeping();
    hk.offset = -2048;
    assert_eq!(hk.to_bytes().unwrap_err().kind(), "OutOfRange");

    let thermal = Thermal::default();
    assert_eq!(
        thermal.to_bytes(),
        Err(PacketError::NotInvertible {
            field: "HeaterPower"
        })
    );
}

#[test]
fn strings_and_binary() {
    let mut ev = Event {
        origin: "ORBIT".into(),
        message: "x".repeat(32),
        source: "abc".into(),
        data_: vec![1, 2, 3, 4],
        ..Default::default()
    };
    let back = Event::decode(&ev.to_bytes().unwrap()).unwrap();
    assert_eq!(back, ev);

    ev.message.push('x'); // 33 bytes do not fit in 264 bits with the size tag
    assert_eq!(ev.to_bytes().unwrap_err().kind(), "TooLong");
    ev.message.clear();
    ev.origin = "NINE BYTE".into();
    assert_eq!(ev.to_bytes().unwrap_err().kind(), "TooLong");
    ev.origin = "a\0b".into();
    assert_eq!(ev.to_bytes().unwrap_err().kind(), "InvalidString");
    ev.origin.clear();
    ev.data_ = vec![1, 2, 3];
    assert_eq!(ev.to_bytes().unwrap_err().kind(), "OutOfRange");
}

#[test]
fn initial_values_are_the_defaults() {
    // Each argument starts with its initialValue, else its type's.
    let p = Preset::default();
    assert_eq!((p.preset_count, p.preset_own), (5, 6));
    assert_eq!(p.preset_level, 2.5);
    assert_eq!(p.preset_mode, PresetModeType(1));
    assert_eq!(p.preset_name, "ab\tc");
    assert!(p.preset_flag);
    assert_eq!(p.preset_tag, [0x00, 0xbe, 0xef]);
    // An aggregate's and an array's are JSON: a Member's own takes
    // precedence over its type's, and an argument's own over both.
    assert_eq!((p.preset_pair.first, p.preset_pair.second), (9, 7));
    assert_eq!((p.preset_pair_own.first, p.preset_pair_own.second), (9, 4));
    assert_eq!(p.preset_list, [1, 2, 3]);
    // A fixed-size array whose elements have starting values starts full;
    // one whose elements have none starts empty, to be filled.
    assert_eq!(p.preset_fill.len(), 2);
    for e in &p.preset_fill {
        assert_eq!((e.first, e.second), (9, 7));
    }
    assert!(Samples::default().valid.is_empty());
    let bytes = p.to_bytes().unwrap();
    assert_eq!(
        &bytes[7..],
        &[
            0x05, 0x06, 0x40, 0x20, 0x00, 0x00, 0x01, 0x00, 0x04, b'a', b'b',
            0x09, b'c', 0x01, 0x00, 0xbe, 0xef, 0x09, 0x07, 0x09, 0x04, 0x01,
            0x02, 0x03, 0x09, 0x07, 0x09, 0x07
        ]
    );
}

#[test]
fn commands() {
    let cmd = Reboot {
        seq_count: 6,
        packet_length: 10,
        delay: 30.0,
        force: true,
        reason: "maint".into(),
    };
    let bytes = cmd.to_bytes().unwrap();
    assert_eq!(
        bytes,
        [
            0x11, 0x2c, 0xc0, 0x06, 0x00, 0x0a, 0x02, 0x01, 0x2c, 0x01, 0x00,
            0x05, b'm', b'a', b'i', b'n', b't'
        ]
    );
    assert_eq!(
        CCSDSCommandKind::decode(&bytes).unwrap(),
        CCSDSCommandKind::Reboot(cmd)
    );
    let set = SetMode {
        mode: ModeArgType(9),
        ..Default::default()
    };
    // An enumeration value no label lists is refused, as
    // `--resolve-open unlisted-enum:runtime-error`, the default, asks.
    assert_eq!(set.mode.label(), None);
    assert_eq!(
        set.to_bytes(),
        Err(PacketError::InvalidValue { field: "Mode" })
    );
}

#[test]
fn packet_length_field() {
    // The CCSDS length is an ordinary field: encoding writes what the
    // program sets, and decoding gives what the packet holds without
    // checking it against the packet's size.
    let cmd = Reboot {
        packet_length: 1234,
        reason: "maint".into(),
        ..Default::default()
    };
    let bytes = cmd.to_bytes().unwrap();
    assert_eq!(bytes.len(), 17);
    assert_eq!(u16::from_be_bytes([bytes[4], bytes[5]]), 1234);
    assert_eq!(Reboot::decode(&bytes).unwrap(), cmd);
    // Bytes after the packet's entries are ignored.
    let mut longer = bytes.clone();
    longer.extend_from_slice(&[0xee, 0xee]);
    assert_eq!(Reboot::decode(&longer).unwrap(), cmd);
    // Data that ends inside the entries is too short.
    let err = Reboot::decode(&bytes[..15]).unwrap_err();
    assert_eq!(err.kind(), "Truncated");
}

#[test]
fn codec_reuses_its_buffers() {
    let mut codec = Codec::for_packet::<CCSDSPacketKind>();
    let (input, output) = (codec.input_capacity(), codec.output_capacity());
    assert!(output >= CCSDSPacketKind::MAX_BYTES);
    let packets: Vec<CCSDSPacketKind> = vec![
        housekeeping().into(),
        Event {
            data_: vec![0; 4],
            ..Default::default()
        }
        .into(),
        ScienceHousekeeping::default().into(),
    ];
    for _ in 0..100 {
        for p in &packets {
            let bytes = codec.encode(p).unwrap().to_vec();
            codec.load(&bytes);
            // Calibrated values are quantized, so compare encodings.
            let back = codec.decode::<CCSDSPacketKind>().unwrap();
            assert_eq!(codec.encode(&back).unwrap(), &bytes[..]);
        }
    }
    assert_eq!(codec.input_capacity(), input);
    assert_eq!(codec.output_capacity(), output);
}

// The generated packets, kinds and alarm monitor, and the runtime's codec
// and reader, can be sent to other threads and shared between them.  The
// generated module checks every one of its types the same way.
const _: () = {
    tcsxtce::assert_send_sync::<Housekeeping>();
    tcsxtce::assert_send_sync::<CCSDSPacketKind>();
    tcsxtce::assert_send_sync::<CCSDSCommandKind>();
    tcsxtce::assert_send_sync::<AlarmMonitor>();
    tcsxtce::assert_send_sync::<Codec>();
    tcsxtce::assert_send_sync::<tcsxtce::packet::BitReader<'static>>();
};

#[test]
fn threads_share_codecs_and_packets() {
    let bytes = housekeeping().to_bytes().unwrap();
    let mut codec = Codec::for_packet::<CCSDSPacketKind>();
    codec.load(&bytes);
    let want = codec.decode::<CCSDSPacketKind>().unwrap();
    // Several threads decode from one codec at once.
    let (codec, want) = (&codec, &want);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(move || {
                for _ in 0..100 {
                    let got = codec.decode::<CCSDSPacketKind>().unwrap();
                    assert_eq!(&got, want);
                }
            });
        }
    });
    // A packet decoded on one thread is encoded on another.
    let copy = bytes.clone();
    let p = std::thread::spawn(move || Housekeeping::decode(&copy).unwrap())
        .join()
        .unwrap();
    assert_eq!(p.to_bytes().unwrap(), bytes);
}

#[test]
fn include_condition() {
    let mut ev = Event {
        sec_hdr_flag: true,
        data_: vec![0; 4],
        coarse_time: Some(1_600_000_000.0),
        fine_time: Some(0.5),
        ..Default::default()
    };
    let back = Event::decode(&ev.to_bytes().unwrap()).unwrap();
    assert_eq!(back.fine_time, Some(0.5));

    // Without the secondary header flag the time stamp is not encoded,
    // and a time given for it would be lost, which --resolve-open
    // excluded-value:runtime-error, the default, refuses (undefined 97).
    ev.sec_hdr_flag = false;
    let got = ev.to_bytes().unwrap_err();
    assert_eq!(
        got,
        PacketError::Excluded {
            field: "CoarseTime",
            condition: "its include condition /Demo/SecHdrFlag == true \
                        doesn't hold"
        }
    );
    let msg = got.to_string();
    // Generated code names the tcs-xtce option it was made with.
    assert!(
        msg.contains("--resolve-open excluded-value:ignore"),
        "{msg}"
    );
    assert!(!msg.contains(['\u{1}', '\u{2}']), "{msg:?}");
    ev.coarse_time = None;
    let got = ev.to_bytes().unwrap_err();
    assert_eq!(
        got.names(),
        (
            "FineTime",
            "its include condition /Demo/SecHdrFlag == true doesn't hold"
        )
    );
    ev.fine_time = None;
    let short = ev.to_bytes().unwrap();
    assert_eq!(short.len() + 6, back.to_bytes().unwrap().len());
    assert_eq!(Event::decode(&short).unwrap().coarse_time, None);
    ev.coarse_time = Some(1_600_000_000.0);
    ev.fine_time = Some(0.5);

    ev.sec_hdr_flag = true;
    ev.fine_time = None;
    assert_eq!(
        ev.to_bytes(),
        Err(PacketError::Missing { field: "FineTime" })
    );
}

#[test]
fn arrays_and_sizes_from_other_fields() {
    let mut s = Samples {
        sec_hdr_flag: true,
        readings: vec![-1, 7],
        grid: Some(vec![1, 2, 3, 4, 5, 6]),
        valid: vec![true, false, false, true],
        label_size: 4,
        label_: "abc".into(),
        payload: vec![0x5a],
        ..Default::default()
    };
    let bytes = s.to_bytes().unwrap();
    assert_eq!(Samples::decode(&bytes).unwrap(), s);

    // SampleCount and PayloadSize come from the data, which must fit them.
    assert_eq!(bytes[6], 2);
    let bad = |s: &Samples| s.to_bytes().map_err(|e| e.to_string());
    s.readings.push(3);
    assert_eq!(Samples::decode(&s.to_bytes().unwrap()).unwrap(), s);
    s.readings.resize(7, 0); // SampleCount's ValidRange allows 6
    assert_eq!(bad(&s), Err("invalid size or count for Readings".into()));
    s.readings.truncate(2);
    s.payload.clear();
    assert_eq!(Samples::decode(&s.to_bytes().unwrap()).unwrap(), s);
    s.payload.resize(9, 0); // PayloadSize's ValidRange allows 8
    assert_eq!(bad(&s), Err("invalid size or count for Payload".into()));
    s.payload = vec![0x5a];
    // A count that the application sets must still match its data.
    s.valid.pop();
    assert_eq!(bad(&s), Err("invalid size or count for Valid".into()));
    s.valid.push(true);
    s.label_size = 11; // beyond its ValidRange, which bounds the label
    assert_eq!(
        bad(&s),
        Err(
            "value of LabelSize is outside its valid range, its encoding, \
             its allowed number of characters or its restrictionPattern"
                .into()
        )
    );
    s.label_size = 4;
    s.label_ = "abcde".into();
    assert_eq!(bad(&s), Err("Label is too long for its encoding".into()));
    // A label that fills its size leaves no room for its terminator, which
    // must lie within it, under --resolve-open
    // missing-terminator:runtime-error, the default; and a packet whose
    // label holds none within its size is refused.
    s.label_ = "abcd".into();
    assert_eq!(s.to_bytes(), Err(PacketError::TooLong { field: "Label" }));
    // Its label is "hello" in a size of 5 bytes.
    let bytes = unhex("08fac02a0013030001fffe7fff1234568a0ad0cad8d8de05bd5a");
    assert_eq!(
        Samples::decode(&bytes),
        Err(PacketError::Unterminated { field: "Label" })
    );
    let got = Samples::decode(&bytes).unwrap_err().to_string();
    assert!(got.contains("missing-terminator:fill-allocation"), "{got}");

    let mut up = Upload {
        words: vec![1, 2, 3],
        gains: vec![1.0, 2.5],
        tag_size: 4,
        tag: "ab".into(),
        ..Default::default()
    };
    let back = Upload::decode(&up.to_bytes().unwrap()).unwrap();
    assert_eq!(back, up);
    up.gains.push(0.0);
    assert_eq!(up.to_bytes(), Err(PacketError::BadSize { field: "Gains" }));
}

#[test]
fn aggregates() {
    let mut t = Targets {
        sec_hdr_flag: true,
        start: PositionType { x: 1, y: -1 },
        targets: vec![TargetType {
            id_: 3,
            mode: ModeType::SAFE,
            name_: "a".into(),
            where_: PositionType { x: 2, y: 3 },
            weight0: 1,
            weight1: 2,
        }],
        home: Some(PositionType { x: 4, y: 5 }),
        ..Default::default()
    };
    assert_eq!(Targets::decode(&t.to_bytes().unwrap()).unwrap(), t);

    // Members are checked like fields; errors name the parameter.
    t.targets[0].id_ = 16;
    assert_eq!(
        t.to_bytes(),
        Err(PacketError::OutOfRange { field: "Targets" })
    );
    t.targets[0].id_ = 3;
    t.targets[0].weight1 = 16;
    assert_eq!(
        t.to_bytes(),
        Err(PacketError::OutOfRange { field: "Targets" })
    );
    t.targets[0].weight1 = 2;
    t.home = None;
    assert_eq!(t.to_bytes(), Err(PacketError::Missing { field: "Home" }));

    let g = Goto {
        waypoint: WaypointType {
            north: 1.5,
            east: 2.0,
            hold: true,
        },
        ..Default::default()
    };
    assert_eq!(Goto::decode(&g.to_bytes().unwrap()).unwrap(), g);
}

#[test]
fn calibrated_integers_and_sizes_from_the_packet_length() {
    let d = Dump {
        sec_hdr_flag: true,
        packet_length: 3,
        board_temp: 25,
        record_count: 2,
        records: vec![7, 8],
        ..Default::default()
    };
    let b = d.to_bytes().unwrap();
    // Raw values: 25 = -100 + 125 and 2 = -4 + 12 / 2.
    assert_eq!(&b[6..], &[0x7d, 0x0c, 7, 8]);
    assert_eq!(Dump::decode(&b).unwrap(), d);

    let mut e = d.clone();
    e.record_count = 200; // raw 408 does not fit 8 bits
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::OutOfRange {
            field: "RecordCount"
        })
    );
    e.record_count = 3;
    assert_eq!(e.to_bytes(), Err(PacketError::BadSize { field: "Records" }));

    // 21 needs raw 5.5, which rounds to 6 and decodes as 22. Data's size
    // is PacketLength's, which encoding works out from it.
    let p = Poke {
        level: 21,
        data_: vec![0xbe, 0xef],
        ..Default::default()
    };
    let b = p.to_bytes().unwrap();
    assert_eq!(u16::from_be_bytes([b[4], b[5]]), 3);
    let q = Poke::decode(&b).unwrap();
    assert_eq!((q.level, q.data_), (22, vec![0xbe, 0xef]));
}

#[test]
fn repeated_containers_and_container_sizes() {
    let l = Log {
        sec_hdr_flag: true,
        log_record: vec![
            LogRecord {
                channel: 3,
                reading: 0x1234,
            },
            LogRecord {
                channel: 15,
                reading: -1,
            },
        ],
        closed: true,
        ..Default::default()
    };
    let b = l.to_bytes().unwrap();
    // Each record is 4 + 2 + 16 bits padded to 32; the trailer 1 padded to 16.
    assert_eq!(
        &b[6..],
        &[0x02, 0x30, 0x48, 0xd0, 0x00, 0xf3, 0xff, 0xfc, 0x00, 0x80, 0x00]
    );
    assert_eq!(Log::decode(&b).unwrap(), l);
    // Padding must be there, though its value is ignored.
    let short = b[..b.len() - 1].to_vec();
    assert_eq!(
        Log::decode(&short),
        Err(PacketError::Truncated { field: "/Demo/Log" })
    );
    let mut e = l.clone();
    e.log_record.resize(7, LogRecord::default()); // LogCount allows 6
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::BadSize { field: "LogRecord" })
    );
    // XTCE: a RepeatEntry Count "must be positive".
    e.log_record.clear();
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::BadSize { field: "LogRecord" })
    );
    let mut empty = b[..6].to_vec();
    empty.extend_from_slice(&[0x00, 0x80, 0x00]);
    empty[4..6].copy_from_slice(&2u16.to_be_bytes());
    assert!(matches!(
        Log::decode(&empty),
        Err(PacketError::BadSize { .. })
    ));
}

#[test]
fn sizes_from_each_copy() {
    let b = Batches {
        sec_hdr_flag: true,
        batch: vec![
            demo::Batch {
                batch_size: 2,
                batch_values: vec![0xaa, 0xbb],
            },
            demo::Batch {
                batch_size: 0,
                batch_values: vec![],
            },
        ],
        ..Default::default()
    };
    let bytes = b.to_bytes().unwrap();
    assert_eq!(&bytes[6..], &[0x02, 0x2a, 0xab, 0xb0]);
    assert_eq!(Batches::decode(&bytes).unwrap(), b);
    // Each copy's size must match its own values: the error names the
    // value whose length doesn't.
    let mut e = b.clone();
    e.batch[1].batch_size = 1;
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::BadSize {
            field: "BatchValues"
        })
    );
}

#[test]
fn booleans_and_strings_with_other_encodings() {
    let r = Reply {
        sec_hdr_flag: true,
        answer: true,
        code: "ABC".into(),
        note_size: 2,
        note: "é".into(),
        ..Default::default()
    };
    let b = r.to_bytes().unwrap();
    assert_eq!(&b[6..], b"yes\0ABC\x02\xc3\xa9");
    assert_eq!(Reply::decode(&b).unwrap(), r);
    let mut e = r.clone();
    e.answer = false;
    assert_eq!(&e.to_bytes().unwrap()[6..10], b"no\0\0");
    // Strings encoded as binary fill their field exactly.
    e.code = "AB".into();
    assert_eq!(e.to_bytes(), Err(PacketError::OutOfRange { field: "Code" }));
    e.code = "ABCD".into();
    assert_eq!(e.to_bytes(), Err(PacketError::TooLong { field: "Code" }));
    e.code = "ABC".into();
    e.note = "e".into(); // 1 byte, but NoteSize says 2
    assert_eq!(e.to_bytes(), Err(PacketError::BadSize { field: "Note" }));
}

#[test]
fn lookups_and_locations_from_other_values() {
    let f = Frame {
        sec_hdr_flag: true,
        frame_kind: 1,
        frame_gap: 3,
        frame_body: vec![0xab, 0xcd],
        frame_end: true,
        ..Default::default()
    };
    let b = f.to_bytes().unwrap();
    // Kind 1 means a 2-byte body; FrameEnd comes 3 bits after it.
    assert_eq!(&b[6..], &[0x01, 0x3a, 0xbc, 0xd1]);
    assert_eq!(Frame::decode(&b).unwrap(), f);
    let mut e = f.clone();
    e.frame_kind = 2; // a 4-byte body
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::BadSize { field: "FrameBody" })
    );

    let t = Tune {
        mode: ModeArgType::SCIENCE,
        setting: vec![1, 2, 3],
        ..Default::default()
    };
    assert_eq!(Tune::decode(&t.to_bytes().unwrap()).unwrap(), t);
    let t = Tune {
        mode: ModeArgType::NOMINAL, // the default of 1 byte
        setting: vec![1, 2, 3],
        ..Default::default()
    };
    assert_eq!(t.to_bytes(), Err(PacketError::BadSize { field: "Setting" }));
}

#[test]
fn references_to_aggregate_members() {
    let r = Route {
        sec_hdr_flag: true,
        route_hdr: RouteHeaderType { kind: 2, count: 3 },
        stops: vec![1, 2, 3],
        detour: Some(9),
        ..Default::default()
    };
    let b = r.to_bytes().unwrap();
    assert_eq!(&b[6..], &[0x23, 1, 2, 3, 9]);
    assert_eq!(Route::decode(&b).unwrap(), r);
    // RouteHdr.Kind 2 includes the detour, and RouteHdr.Count counts the stops.
    let mut e = r.clone();
    e.detour = None;
    assert_eq!(e.to_bytes(), Err(PacketError::Missing { field: "Detour" }));
    e.route_hdr.kind = 1;
    assert_eq!(Route::decode(&e.to_bytes().unwrap()).unwrap(), e);
    e.route_hdr.count = 2;
    assert_eq!(e.to_bytes(), Err(PacketError::BadSize { field: "Stops" }));

    let p = Plan {
        leg: LegType {
            mode: ModeArgType::NOMINAL,
            count: 2,
        },
        points: vec![10, 20],
        ..Default::default()
    };
    assert_eq!(Plan::decode(&p.to_bytes().unwrap()).unwrap(), p);
}

#[test]
fn boolean_expressions() {
    // GateSpan is there when GateLo < GateHi, or both are zero.
    let mut g = Gate {
        sec_hdr_flag: true,
        gate_lo: 1,
        gate_hi: 2,
        gate_span: Some(0xabcd),
        ..Default::default()
    };
    assert_eq!(&g.to_bytes().unwrap()[6..], &[1, 2, 0xab, 0xcd]);
    assert_eq!(Gate::decode(&g.to_bytes().unwrap()).unwrap(), g);
    g.gate_lo = 0;
    g.gate_hi = 0;
    assert_eq!(Gate::decode(&g.to_bytes().unwrap()).unwrap(), g);
    // Neither: GateSpan is left out, and a value given for it refused
    // (undefined 97).
    g.gate_lo = 3;
    assert_eq!(g.to_bytes().unwrap_err().kind(), "Excluded");
    g.gate_span = None;
    assert_eq!(g.to_bytes().unwrap().len(), 8);
    assert_eq!(Gate::decode(&g.to_bytes().unwrap()).unwrap(), g);

    // Data is 2 bytes when Lo < Hi.
    let mut o = Open {
        lo: 1,
        hi: 2,
        data_: vec![0x12, 0x34],
        ..Default::default()
    };
    assert_eq!(Open::decode(&o.to_bytes().unwrap()).unwrap(), o);
    o.lo = 2;
    assert_eq!(o.to_bytes(), Err(PacketError::BadSize { field: "Data" }));
}

#[test]
fn references_to_array_elements() {
    let probes = vec![
        ProbeType {
            id_: 1,
            gain0: 2,
            gain1: 3,
        },
        ProbeType {
            id_: 5,
            gain0: 2,
            gain1: 0,
        },
    ];
    let p = ProbeOne {
        sec_hdr_flag: true,
        probes: probes.clone(),
        probe_data: vec![0xab, 0xcd],
        probe_note: 0x77,
        ..Default::default()
    };
    let b = p.to_bytes().unwrap();
    assert_eq!(&b[6..], &[0x12, 0x35, 0x20, 0xab, 0xcd, 0x77]);
    // Probes[0].Id == 1 picks ProbeOne; Probes[1].Gain0 sizes the data.
    assert_eq!(
        CCSDSPacketKind::decode(&b).unwrap(),
        CCSDSPacketKind::ProbeOne(p.clone())
    );
    let mut e = p.clone();
    e.probes[0].id_ = 4;
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::Mismatch {
            container: "/Demo/ProbeOne",
            criterion: "/Demo/Probes[0].Id == 1"
        })
    );
    // The criterion indexes Probes, so its length is checked first.
    e.probes.clear();
    assert_eq!(e.to_bytes(), Err(PacketError::BadSize { field: "Probes" }));
    let mut e = p.clone();
    e.probes[1].gain0 = 1;
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::BadSize { field: "ProbeData" })
    );
}

#[test]
fn elements_of_arrays_whose_count_varies() {
    let t = Tally {
        sec_hdr_flag: true,
        tallies: vec![2, 7],
        tally_data: vec![0xab, 0xcd],
        tally_extra: Some(0x55),
        ..Default::default()
    };
    let b = t.to_bytes().unwrap();
    assert_eq!(&b[6..], &[0x02, 0x02, 0x07, 0xab, 0xcd, 0x55]);
    assert_eq!(Tally::decode(&b).unwrap(), t);
    // Tallies[1] == 7 includes the extra, so with one tally the element it
    // reads is missing.
    let bad = Err(PacketError::BadSize { field: "Tallies" });
    let mut e = t.clone();
    e.tallies = vec![0];
    e.tally_data.clear();
    assert_eq!(e.to_bytes(), bad);
    // Tallies[0] sizes the data, so without tallies it is missing too.
    e.tallies.clear();
    assert_eq!(e.to_bytes(), bad);
    // TallyCount is computed from the length of Tallies, and TallyCount >= 3
    // includes TallyMore.
    let three = Tally {
        sec_hdr_flag: true,
        tallies: vec![0, 7, 1],
        tally_extra: Some(0x55),
        tally_more: Some(0x66),
        ..Default::default()
    };
    let b = three.to_bytes().unwrap();
    assert_eq!(&b[6..], &[0x03, 0x00, 0x07, 0x01, 0x55, 0x66]);
    assert_eq!(Tally::decode(&b).unwrap(), three);
    let mut e = three.clone();
    e.tally_more = None;
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::Missing { field: "TallyMore" })
    );
    // Decoding fails the same way.
    let one = [0x09, 0x72, 0xc0, 0x2a, 0x00, 0x01, 0x01, 0x00];
    let none = [0x09, 0x72, 0xc0, 0x2a, 0x00, 0x00, 0x00];
    let missing = Some(PacketError::BadSize { field: "Tallies" });
    assert_eq!(Tally::decode(&one).err(), missing);
    assert_eq!(Tally::decode(&none).err(), missing);
}

#[test]
fn array_subsets() {
    // Rows 1..2 and columns 1..2 of the 3x4 Matrix; Matrix[1][2] is the
    // second of them.
    let m = MatrixMiddle {
        sec_hdr_flag: true,
        matrix: vec![1, 7, 2, 6],
        matrix_note: Some(0xab),
        ..Default::default()
    };
    let b = m.to_bytes().unwrap();
    assert_eq!(&b[6..], &[0x17, 0x26, 0xab]);
    assert_eq!(MatrixMiddle::decode(&b).unwrap(), m);
    let mut e = m.clone();
    e.matrix.push(0);
    assert_eq!(e.to_bytes(), Err(PacketError::BadSize { field: "Matrix" }));

    // Slots 2..Last: encoding sets Last to the last index.
    let f = Fill {
        slots: vec![0xaa, 0xbb],
        ..Default::default()
    };
    let b = f.to_bytes().unwrap();
    assert_eq!(Fill::decode(&b).unwrap(), f);
    let mut e = f.clone();
    e.slots.push(0xcc);
    e.slots.push(0xdd); // Last's ValidRange allows 4, three slots
    assert_eq!(e.to_bytes(), Err(PacketError::BadSize { field: "Slots" }));
}

/// Packets added to a batch arrive in order after one write and one read,
/// and one that would pass the capacity is refused, leaving the batch as it
/// was.
#[test]
fn a_batch_carries_its_packets_in_order() {
    let first = housekeeping();
    let second = Housekeeping {
        seq_count: 43,
        ..housekeeping()
    };
    let size = first.to_bytes().unwrap().len();
    let mut batch = Batch::with_capacity(2 * size);
    batch.push(&first).unwrap();
    batch.push(&second).unwrap();
    assert_eq!(
        batch.push(&first),
        Err(PacketError::TooLong {
            field: Housekeeping::NAME
        })
    );
    assert_eq!(batch.len(), 2 * size);

    let mut sent = Vec::new();
    batch.write_to(&mut sent).unwrap();
    let mut received = Batch::with_capacity(2 * size);
    received.read_from(sent.as_slice()).unwrap();
    // As each would decode alone: the temperature is quantized.
    for sent in [first, second] {
        let alone = Housekeeping::decode(&sent.to_bytes().unwrap()).unwrap();
        assert_eq!(received.next_packet::<Housekeeping>().unwrap(), alone);
    }
    received.finish().unwrap();
}

#[test]
fn a_value_in_segments_inside_a_condition() {
    // SegHalf's bytes around SegGap, there only when SegSel is 1.
    let bytes = [0x09, 0xcd, 0xc0, 0x2a, 0x00, 0x03, 0x01, 0x12, 0xab, 0x34];
    let p = SegChosen::decode(&bytes).unwrap();
    assert_eq!(
        (p.seg_sel, p.seg_half, p.seg_gap),
        (1, Some(0x1234), Some(0xab))
    );
    assert_eq!(p.to_bytes().unwrap(), bytes);
    let none = SegChosen {
        packet_length: 0,
        seg_sel: 0,
        seg_half: None,
        seg_gap: None,
        ..p.clone()
    };
    assert_eq!(none.to_bytes().unwrap(), [0x09, 0xcd, 0xc0, 0x2a, 0, 0, 0]);
    let half = SegChosen {
        seg_half: None,
        ..p
    };
    assert_eq!(
        half.to_bytes(),
        Err(PacketError::Missing { field: "SegHalf" })
    );
}

#[test]
fn a_count_in_segments_is_worked_out_and_unchecked() {
    // SegN's halves around SegNMid count SegItems, at most 2.
    let bytes = [0x09, 0xce, 0xc0, 0x2a, 0x00, 0x03, 0x0a, 0xb2, 5, 6];
    let mut p = SegCount::decode(&bytes).unwrap();
    assert_eq!((p.seg_n_mid, p.seg_items.clone()), (0xab, vec![5, 6]));
    assert_eq!(p.to_bytes().unwrap(), bytes);
    // Too many items fail as with a count that isn't in segments.
    p.seg_items.push(7);
    assert_eq!(
        p.to_bytes(),
        Err(PacketError::BadSize { field: "SegItems" })
    );
}

/// The demo's RawChosen packet with every raw include condition holding:
/// RawChosen's first vector in `tests/mission/vectors.txt`.
const RAW_CHOSEN: &str =
    "0ab2c02a0014074040000000757075700105140102030405060708";

#[test]
fn raw_comparisons_read_the_raw_values() {
    let bytes = unhex(RAW_CHOSEN);
    let p = RawChosen::decode(&bytes).unwrap();
    // Raw RawCount 7 is 24 calibrated; raw RawLevel 64 is 12.
    assert_eq!((p.raw_count, p.raw_level), (24, 12.0));
    assert_eq!(p.raw_seven, 8);
    assert_eq!(p.to_bytes().unwrap(), bytes);
    // Calibrated 26 is raw 8, which RawChosen's criterion refuses once
    // the values are written.
    let e = RawChosen {
        raw_count: 26,
        ..p.clone()
    };
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::Mismatch {
            container: "/Demo/RawChosen",
            criterion: "/Demo/RawCount == 7"
        })
    );
    // RawFlag true is written as raw 1, which includes RawFlagOne.
    let e = RawChosen {
        raw_flag_one: None,
        ..p
    };
    assert_eq!(
        e.to_bytes(),
        Err(PacketError::Missing {
            field: "RawFlagOne"
        })
    );
}

#[test]
fn checksum_fields_with_an_include_condition() {
    // GatedSum, GatedCheck and GatedCrc are there only when GuardOn is
    // true, and GatedCheck only when GatedData isn't 0 too.
    let on = Gated {
        sec_hdr_flag: true,
        seq_flags: SeqFlagsType::UNSEGMENTED,
        seq_count: 42,
        packet_length: 8,
        guard_on: true,
        block_data: 0x1234,
        gated_data: Some(5),
        guard_end: 0x77,
        ..Default::default()
    };
    let all = unhex("0aa9c02a000801123447051b77a2d0");
    assert_eq!(on.to_bytes().unwrap(), all);
    assert_eq!(Gated::decode(&all).unwrap(), on);
    let off = Gated {
        packet_length: 3,
        guard_on: false,
        gated_data: None,
        ..on.clone()
    };
    let none = unhex("0aa9c02a000300123477");
    assert_eq!(off.to_bytes().unwrap(), none);
    assert_eq!(Gated::decode(&none).unwrap(), off);
    let unchecked = Gated {
        packet_length: 7,
        gated_data: Some(0),
        ..on.clone()
    };
    let no_check = unhex("0aa9c02a0007011234470077728e");
    assert_eq!(unchecked.to_bytes().unwrap(), no_check);
    assert_eq!(Gated::decode(&no_check).unwrap(), unchecked);
    // When it is there, a checksum field that doesn't match fails.
    for (at, field) in [(9, "GatedSum"), (11, "GatedCheck"), (14, "GatedCrc")] {
        let mut bad = all.clone();
        bad[at] ^= 1;
        assert_eq!(
            Gated::decode(&bad),
            Err(PacketError::BadChecksum { field }),
            "{field}"
        );
    }
}

#[test]
fn alarms_on_raw_values_read_what_decoding_kept() {
    // RawAlBlob's transforms, as the demo has them.
    demo::hooks::MASK
        .set(|b, out| {
            for (o, &x) in out.iter_mut().zip(b) {
                *o = x ^ 0x5A;
            }
            Some(b.len())
        })
        .ok();
    demo::hooks::UNMASK
        .set(|b, out| {
            for (o, &x) in out.iter_mut().zip(b) {
                *o = x ^ 0x5A;
            }
            Some((b.len(), b.len()))
        })
        .ok();
    let (p, _) =
        RawAlarmed::decode_prefix(&unhex("0a51c02a000865010203040705c832"))
            .unwrap();
    let kept = p.raw_values.clone().expect("decoding keeps raw values");
    assert_eq!(kept.raw_al_count, 0x65);
    assert_eq!(&kept.raw_al_blob[..], &[1, 2, 3, 4][..]);
    let level = |p: &RawAlarmed| {
        let mut out = tcsxtce::packet::Alarms::<{ RawAlarmed::ALARMS }>::new();
        p.alarms(&mut out).unwrap();
        out.as_slice()
            .iter()
            .find(|a| a.pattern == "raw_al_level")
            .and_then(|a| a.level)
    };
    assert_eq!(level(&p), Some(tcsxtce::packet::AlarmLevel::Critical));
    // A packet the application makes has no raw values to compare.
    let made = RawAlarmed {
        raw_values: None,
        ..p.clone()
    };
    assert_eq!(level(&made), None);
    let valid = made.validity().unwrap();
    assert_eq!(valid.as_slice()[0].valid, None);
    assert_eq!(p.validity().unwrap().as_slice()[0].valid, Some(true));
}

#[test]
fn indirect_entry_not_chosen() {
    // DwellSel chooses DwellTemp, which is written; a value given for
    // DwellVolt, which it didn't choose, would be lost, which
    // --resolve-open excluded-value:runtime-error, the default, refuses
    // (undefined 97). DwellTemp2 and DwellVolt2 are the second entry's,
    // fields of their own.
    let mut d = Dwell {
        dwell_sel: DwellSelType::DWELL_TEMP,
        dwell_temp: Some(-5),
        dwell_alias_sel: DwellAliasSelType::V1,
        dwell_volt2: Some(3),
        dwell_end: 9,
        ..Default::default()
    };
    let back = Dwell::decode(&d.to_bytes().unwrap()).unwrap();
    assert_eq!((back.dwell_temp, back.dwell_volt2), (Some(-5), Some(3)));
    d.dwell_volt = Some(7);
    let got = d.to_bytes().unwrap_err();
    assert_eq!(
        got,
        PacketError::Excluded {
            field: "DwellVolt",
            condition: "/Demo/DwellSel == DwellTemp chose parameter \
                        /Demo/DwellTemp for the IndirectParameterRefEntry \
                        that could hold it"
        }
    );
    let msg = got.to_string();
    assert!(msg.starts_with("DwellVolt has a value"), "{msg}");
    assert!(msg.contains("excluded-value:ignore"), "{msg}");
    d.dwell_volt = None;
    d.dwell_temp2 = Some(1);
    assert_eq!(d.to_bytes().unwrap_err().names().0, "DwellTemp");
}

/// The bytes of three Downlink frames, which lock it, and the next
/// frame's sync marker with the byte after it that the stream's 1-bit
/// aperture reaches, which give the third frame, whose marker locked it,
/// under frames-given:from-locking-frame: the first marker is found in
/// Search, and Verify needs two more (verifyToLockGoodFrames is 2), so
/// the first two frames aren't given (Q-frames-1); then three frames'
/// worth of zeros, where the markers are missing.
///
/// # Returns
///
/// The bytes that lock, and the bytes that lose the lock.
fn downlink_lock_then_loss() -> (Vec<u8>, Vec<u8>) {
    let mut lock = Vec::new();
    for b in [0x11u8, 0x22, 0x33] {
        lock.extend_from_slice(&[0x1a, 0xcf, 0xfc, 0x1d]);
        lock.extend_from_slice(&[b; 12]);
    }
    lock.extend_from_slice(&[0x1a, 0xcf, 0xfc, 0x1d, 0x00]);
    (lock, vec![0u8; 48])
}

#[test]
fn a_generated_stream_gives_its_sync_status() {
    use tcsxtce::packet::SyncState;
    let mut dl = DownlinkStream::new();
    let start = dl.status();
    assert_eq!((start.state, start.entered), (SyncState::Search, [0; 4]));
    let (lock, loss) = downlink_lock_then_loss();
    let mut frames = 0;
    dl.push(&lock, |_| frames += 1).unwrap();
    assert_eq!(frames, 1);
    let s = dl.status();
    assert_eq!((s.state, s.entered), (SyncState::Lock, [0, 1, 1, 0]));
    dl.push(&loss, |_| {}).unwrap();
    let s = dl.status();
    assert_eq!((s.state, s.entered), (SyncState::Search, [1, 1, 1, 1]));
    // Searching three frames' worth of bits in vain inverts the stream
    // (badFramesToAutoInvert is 3).
    assert!(s.inverted);
    // Nested's input comes from Clear, a FixedFrameStream of its own.
    // Nested holds a megabyte of bits, which a debug build copies on the
    // stack as it moves, so it is made on a thread with room for that.
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(|| {
            let nested = Box::new(NestedStream::new(
                |d, f| {
                    f(d);
                    true
                },
                |b| Some(b ^ 1),
            ));
            assert_eq!(nested.feeder().status().state, SyncState::Search);
        })
        .unwrap()
        .join()
        .unwrap();
}

/// The demo's Descramble: each byte XOR 0x55, in one piece.
///
/// # Arguments
///
/// * `data` - The scrambled bytes.
/// * `out`  - Called with the descrambled bytes.
///
/// # Returns
///
/// True: every byte can be descrambled.
fn descramble(data: &[u8], out: &mut dyn FnMut(&[u8])) -> bool {
    let clear: Vec<u8> = data.iter().map(|b| b ^ 0x55).collect();
    out(&clear);
    true
}

/// Gives the bytes `tests/mission/streams.txt` gives a stream.
///
/// # Arguments
///
/// * `name` - The stream's name there.
///
/// # Returns
///
/// The bytes of its first line.
fn stream_bytes(name: &str) -> Vec<u8> {
    let path = support::top().join("tests/mission/streams.txt");
    let text = std::fs::read_to_string(path).unwrap();
    let line = text
        .lines()
        .find(|l| l.split_whitespace().next() == Some(name))
        .unwrap();
    unhex(line.split_whitespace().nth(1).unwrap())
}

/// A generated stream whose InvertAlgorithm can't answer, or answers
/// neither 0 nor 1, stops with an error naming the stream and the
/// algorithm, rather than going on with the bit's complement or the
/// answer as given; so does one fed by it, and one whose InvertAlgorithm
/// is given Constants. Nested holds a megabyte of bits, which a debug
/// build copies on the stack as it moves, so the checks run on a thread
/// with room for that, as [`a_generated_stream_gives_its_sync_status`]'s
/// last check does.
#[test]
fn a_failing_decoding_algorithm_stops_a_generated_stream() {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(failing_decode_checks)
        .unwrap()
        .join()
        .unwrap();
}

/// The checks of [`a_failing_decoding_algorithm_stops_a_generated_stream`]:
/// a DecodingAlgorithm that can't decode the bytes it is given stops its
/// CustomStream, and a stream it feeds, with an error naming the stream
/// and the algorithm, rather than the stream going on without them.
fn failing_decode_checks() {
    /// A DecodingAlgorithm that can't decode.
    fn fails(_: &[u8], _: &mut dyn FnMut(&[u8])) -> bool {
        false
    }
    /// A DecodingAlgorithm with Constants that can't decode.
    fn fails_in(
        _: &VeiledDecodeInputs,
        _: &[u8],
        _: &mut dyn FnMut(&[u8]),
    ) -> bool {
        false
    }
    let want = Err(PacketError::DecodeFailed {
        stream: "/Demo/Scrambled",
        algorithm: "Descramble",
    });
    let data = stream_bytes("scrambled");
    let mut frames = 0;
    let got = ScrambledStream::new(fails).push(&data, |_| frames += 1);
    assert_eq!(got, want);
    assert_eq!(frames, 0);
    let got = ClearStream::new(fails, |b| Some(b ^ 1))
        .push(&stream_bytes("clear"), |_| {});
    assert_eq!(got, want);
    let got = NestedStream::new(fails, |b| Some(b ^ 1))
        .push(&stream_bytes("nested"), |_| {});
    assert_eq!(got, want);
    let got = VeiledStream::new(fails_in).push(&stream_bytes("veiled"), |_| {});
    assert_eq!(
        got,
        Err(PacketError::DecodeFailed {
            stream: "/Demo/Veiled",
            algorithm: "Unveil",
        })
    );
}

#[test]
fn a_failing_invert_algorithm_stops_a_generated_stream() {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(failing_invert_checks)
        .unwrap()
        .join()
        .unwrap();
}

/// The checks of [`a_failing_invert_algorithm_stops_a_generated_stream`].
fn failing_invert_checks() {
    /// An InvertAlgorithm that can't answer.
    fn fails(_: u8) -> Option<u8> {
        None
    }
    /// An InvertAlgorithm whose answer is no bit.
    fn two(_: u8) -> Option<u8> {
        Some(2)
    }
    /// An InvertAlgorithm with Constants whose answer is no bit.
    fn three(_: &UnveiledInvertInputs, _: u8) -> Option<u8> {
        Some(3)
    }
    /// The demo's Unveil: each byte XOR 0x0F, in one piece.
    fn unveil(
        _: &VeiledDecodeInputs,
        data: &[u8],
        out: &mut dyn FnMut(&[u8]),
    ) -> bool {
        let clear: Vec<u8> = data.iter().map(|b| b ^ 0x0f).collect();
        out(&clear);
        true
    }
    let data = stream_bytes("clear");
    let mut frames = 0;
    let got = ClearStream::new(descramble, fails).push(&data, |_| frames += 1);
    match got {
        Err(PacketError::InvertFailed {
            stream: "/Demo/Clear",
            algorithm: "Invert",
            ..
        }) => {}
        e => panic!("{e:?}"),
    }
    assert_eq!(frames, 0);
    let got = ClearStream::new(descramble, two).push(&data, |_| {});
    match got {
        Err(PacketError::InvertAnswer {
            stream: "/Demo/Clear",
            algorithm: "Invert",
            answer: 2,
            ..
        }) => {}
        e => panic!("{e:?}"),
    }
    let got = NestedStream::new(descramble, fails).push(&data, |_| {});
    assert!(
        matches!(
            got,
            Err(PacketError::InvertFailed {
                stream: "/Demo/Clear",
                ..
            })
        ),
        "{got:?}"
    );
    let got = UnveiledStream::new(unveil, three)
        .push(&stream_bytes("unveiled"), |_| {});
    match got {
        Err(PacketError::InvertAnswer {
            stream: "/Demo/Unveiled",
            algorithm: "Turn",
            answer: 3,
            ..
        }) => {}
        e => panic!("{e:?}"),
    }
    // The demo's own Invert finds the frames.
    let mut frames = 0;
    let got = ClearStream::new(descramble, |b| Some(b ^ 1))
        .push(&data, |_| frames += 1);
    assert_eq!(got, Ok(()));
    assert!(frames > 0);
}

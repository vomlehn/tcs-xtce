//! Tests of the current value table (CVT), `docs/cvt-design.rst`: each
//! field of an entry after a commit, a set, a left-out entry and a failed
//! decode; the order of commits; who may set a readOnly parameter;
//! readers on several threads while another commits; and saving a table
//! and making one from the save (Persistence, D8), with each refusal of
//! bytes that aren't a save of the mission's table.

mod xtce;

use std::sync::mpsc;
use std::sync::{Arc, Barrier};

use tcsxtce_parse::dynxtce::{
    Cvt, CvtError, CvtLook, Datum, Mission, Origin, Reading, SaveFormatError,
    State, Time, Validity,
};
use xtce::{mission, runtime};

/// Builds a mission: container C holds U8 P and U8 Q, then U8 R only
/// when Q is 1; container D holds U8 Q alone. P has a ValidityCondition,
/// true when Q is 1; R is marked readOnly; S, in no container, has the
/// initialValue 5; T, in no container, is a string of 4 bytes; V, in no
/// container, has persistence false.
///
/// # Returns
///
/// The mission.
fn read() -> Mission {
    read_with("")
}

/// Builds the mission `read` builds, read with `--resolve-open` readings
/// besides those of the tcsxtce-0 pin.
///
/// # Arguments
///
/// * `flags` - The readings, as `--resolve-open` takes them, or "" for
///             none.
///
/// # Returns
///
/// The mission.
fn read_with(flags: &str) -> Mission {
    let text = mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <StringParameterType name="Str"><StringDataEncoding>
            <SizeInBits><Fixed><FixedValue>32</FixedValue></Fixed>
            </SizeInBits></StringDataEncoding></StringParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="P" parameterTypeRef="U8"><ParameterProperties>
            <ValidityCondition><Comparison parameterRef="Q" value="1"/>
            </ValidityCondition></ParameterProperties></Parameter>
          <Parameter name="Q" parameterTypeRef="U8"/>
          <Parameter name="R" parameterTypeRef="U8">
            <ParameterProperties readOnly="true"/></Parameter>
          <Parameter name="S" parameterTypeRef="U8" initialValue="5"/>
          <Parameter name="T" parameterTypeRef="Str"/>
          <Parameter name="V" parameterTypeRef="U8">
            <ParameterProperties persistence="false"/></Parameter>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="C"><EntryList>
            <ParameterRefEntry parameterRef="P"/>
            <ParameterRefEntry parameterRef="Q"/>
            <ParameterRefEntry parameterRef="R"><IncludeCondition>
              <Comparison parameterRef="Q" value="1"/></IncludeCondition>
            </ParameterRefEntry></EntryList>
          </SequenceContainer>
          <SequenceContainer name="D"><EntryList>
            <ParameterRefEntry parameterRef="Q"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#,
        "",
    );
    // P's ValidityCondition reads Q, which D holds without P: it is
    // judged on P's update, with Q's latest value (incomplete 17), which
    // in C is the packet's own.
    let own = "alarm-reevaluation:own-update";
    if flags.is_empty() {
        runtime(&text, own)
    } else {
        runtime(&text, &format!("{own},{flags}"))
    }
}

/// Makes a table for a mission.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The table.
fn table(m: &Mission) -> Cvt {
    m.cvt().unwrap()
}

/// Unpacks a packet of a container, judges its validity and commits it.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `cvt`   - The table.
/// * `path`  - The container's path.
/// * `bytes` - The packet.
/// * `t`     - The time to commit it with.
fn commit(m: &Mission, cvt: &Cvt, path: &str, bytes: &[u8], t: i64) {
    let c = m.container(m.top(), path).unwrap();
    let mut scratch = m.scratch();
    m.unpack(c, bytes, &mut scratch).unwrap();
    m.judge(&mut scratch).unwrap();
    cvt.commit(&scratch, Time(t)).unwrap();
}

/// Gives a parameter's value as an integer, `None` while it has none.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `cvt`  - The table.
/// * `name` - The parameter's name in SpaceSystem Sat.
///
/// # Returns
///
/// The value.
fn int(m: &Mission, cvt: &Cvt, name: &str) -> Option<i128> {
    let slot = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
    let g = cvt.read().unwrap();
    match g.entry(slot).unwrap().value {
        Some(Datum::Int(v)) => Some(v),
        None => None,
        v => panic!("{name}: an integer, not {v:?}"),
    }
}

#[test]
fn a_new_table_holds_initial_values_and_nothing_else() {
    let m = read();
    let cvt = table(&m);
    let g = cvt.read().unwrap();
    let s = g.entry(m.parameter(m.top(), "/Sat/S").unwrap()).unwrap();
    assert_eq!(s.value, Some(Datum::Int(5)));
    assert_eq!(s.state, State::Initial);
    assert_eq!((s.origin, s.time, s.sequence), (None, None, 0));
    let p = g.entry(m.parameter(m.top(), "/Sat/P").unwrap()).unwrap();
    assert_eq!(p.value, None);
    assert_eq!(p.state, State::Unset);
    assert_eq!((p.origin, p.time, p.sequence), (None, None, 0));
    assert_eq!(p.validity, Validity::Unjudged);
}

#[test]
fn a_commit_records_each_field_of_the_packets_values() {
    let m = read();
    let cvt = table(&m);
    commit(&m, &cvt, "/Sat/C", &[7, 1, 9], 100);
    let c = m.container(m.top(), "/Sat/C").unwrap();
    let g = cvt.read().unwrap();
    let p = g.entry(m.parameter(m.top(), "/Sat/P").unwrap()).unwrap();
    assert_eq!(p.value, Some(Datum::Int(7)));
    assert_eq!(p.state, State::Recorded);
    assert_eq!(p.origin, Some(Origin::Packet(c)));
    assert_eq!(p.time, Some(Time(100)));
    assert_eq!(p.validity, Validity::Valid);
    assert_eq!(p.sequence, 1);
    // A parameter with no ValidityCondition is never judged.
    let q = g.entry(m.parameter(m.top(), "/Sat/Q").unwrap()).unwrap();
    assert_eq!(q.validity, Validity::Unjudged);
    // A parameter of no packet keeps its entry.
    let s = g.entry(m.parameter(m.top(), "/Sat/S").unwrap()).unwrap();
    assert_eq!((s.state, s.sequence), (State::Initial, 0));
}

#[test]
fn validity_is_recorded_as_judged_and_unjudged_without_judging() {
    let m = read();
    let cvt = table(&m);
    commit(&m, &cvt, "/Sat/C", &[7, 0], 1);
    let p = m.parameter(m.top(), "/Sat/P").unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(p).unwrap();
    assert_eq!(e.validity, Validity::Invalid);
    // Dropped before committing, which waits for every guard.
    drop(g);
    // Not judged: the commit records Unjudged, not the last judgment.
    let c = m.container(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    m.unpack(c, &[7, 1, 2], &mut scratch).unwrap();
    m.judge(&mut scratch).unwrap();
    m.unpack(c, &[8, 1, 2], &mut scratch).unwrap();
    cvt.commit(&scratch, Time(2)).unwrap();
    let e = cvt.read().unwrap().entry(p).unwrap().validity;
    assert_eq!(e, Validity::Unjudged);
}

#[test]
fn a_left_out_entry_keeps_its_entry() {
    let m = read();
    let cvt = table(&m);
    commit(&m, &cvt, "/Sat/C", &[7, 1, 9], 10);
    // Q is 0: R is left out of this packet.
    commit(&m, &cvt, "/Sat/C", &[8, 0], 20);
    let g = cvt.read().unwrap();
    let r = g.entry(m.parameter(m.top(), "/Sat/R").unwrap()).unwrap();
    assert_eq!(r.value, Some(Datum::Int(9)));
    assert_eq!((r.time, r.sequence), (Some(Time(10)), 1));
    let p = g.entry(m.parameter(m.top(), "/Sat/P").unwrap()).unwrap();
    assert_eq!((p.time, p.sequence), (Some(Time(20)), 2));
}

#[test]
fn a_failed_decode_commits_nothing() {
    let m = read();
    let cvt = table(&m);
    commit(&m, &cvt, "/Sat/C", &[7, 1, 9], 10);
    let c = m.container(m.top(), "/Sat/C").unwrap();
    let mut scratch = m.scratch();
    // Too short: Q is missing.
    assert!(m.unpack(c, &[3], &mut scratch).is_err());
    assert_eq!(cvt.commit(&scratch, Time(20)), Err(CvtError::NoPacket));
    // A scratch nothing was unpacked into holds nothing either.
    let fresh = m.scratch();
    assert_eq!(cvt.commit(&fresh, Time(20)), Err(CvtError::NoPacket));
    assert_eq!(int(&m, &cvt, "P"), Some(7));
    let p = m.parameter(m.top(), "/Sat/P").unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(p).unwrap();
    assert_eq!((e.time, e.sequence), (Some(Time(10)), 1));
}

#[test]
fn the_last_commit_wins_whatever_its_time() {
    let m = read();
    let cvt = table(&m);
    // Committed in the order given; the times run the other way.
    commit(&m, &cvt, "/Sat/C", &[0, 3], 200);
    commit(&m, &cvt, "/Sat/D", &[4], 100);
    assert_eq!(int(&m, &cvt, "Q"), Some(4));
    let q = m.parameter(m.top(), "/Sat/Q").unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(q).unwrap();
    let d = m.container(m.top(), "/Sat/D").unwrap();
    assert_eq!(e.origin, Some(Origin::Packet(d)));
    assert_eq!((e.time, e.sequence), (Some(Time(100)), 2));
}

#[test]
fn a_set_records_its_origin_and_time() {
    let m = read();
    let cvt = table(&m);
    let s = m.parameter(m.top(), "/Sat/S").unwrap();
    cvt.set(s, Datum::Int(6), Time(5), Origin::Operator)
        .unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(s).unwrap();
    assert_eq!(e.value, Some(Datum::Int(6)));
    assert_eq!(e.state, State::Recorded);
    assert_eq!(e.origin, Some(Origin::Operator));
    assert_eq!((e.time, e.sequence), (Some(Time(5)), 1));
    assert_eq!(e.validity, Validity::Unjudged);
    drop(g);
    // A string within its room.
    let t = m.parameter(m.top(), "/Sat/T").unwrap();
    cvt.set(t, Datum::Str("abcd"), Time(6), Origin::DataSource)
        .unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(t).unwrap();
    assert_eq!(e.value, Some(Datum::Str("abcd")));
}

#[test]
fn only_the_data_source_sets_a_read_only_parameter() {
    let m = read();
    let cvt = table(&m);
    let r = m.parameter(m.top(), "/Sat/R").unwrap();
    let got = cvt.set(r, Datum::Int(1), Time(1), Origin::Operator);
    assert_eq!(got, Err(CvtError::ReadOnly { slot: r }));
    let mut buf = [0u8; 256];
    let (text, _) = m.describe_cvt_into(&got.unwrap_err(), &mut buf);
    assert!(text.starts_with("/Sat/R: "), "{text}");
    assert!(text.contains("readOnly"), "{text}");
    assert_eq!(cvt.read().unwrap().entry(r).unwrap().state, State::Unset);
    cvt.set(r, Datum::Int(1), Time(1), Origin::DataSource)
        .unwrap();
    assert_eq!(int(&m, &cvt, "R"), Some(1));
}

#[test]
fn a_set_refused_leaves_the_entry_as_it_was() {
    let m = read();
    let cvt = table(&m);
    let t = m.parameter(m.top(), "/Sat/T").unwrap();
    cvt.set(t, Datum::Str("ab"), Time(1), Origin::Operator)
        .unwrap();
    // Five bytes, one more than its room: refused, not cut short.
    let got = cvt.set(t, Datum::Str("abcde"), Time(2), Origin::Operator);
    assert!(matches!(got, Err(CvtError::Set { slot, .. }) if slot == t));
    let g = cvt.read().unwrap();
    let e = g.entry(t).unwrap();
    assert_eq!(e.value, Some(Datum::Str("ab")));
    assert_eq!((e.time, e.sequence), (Some(Time(1)), 1));
    drop(g);
    // A packet's origin is the commit's alone.
    let c = m.container(m.top(), "/Sat/C").unwrap();
    let by = Origin::Packet(c);
    let got = cvt.set(t, Datum::Str("x"), Time(3), by);
    assert_eq!(
        got,
        Err(CvtError::Origin {
            slot: t,
            origin: by
        })
    );
}

#[test]
fn another_missions_handles_are_refused() {
    let m = read();
    let other = read();
    let cvt = table(&m);
    let p = other.parameter(other.top(), "/Sat/P").unwrap();
    let got = cvt.set(p, Datum::Int(1), Time(0), Origin::Operator);
    assert_eq!(got, Err(CvtError::Foreign));
    assert_eq!(cvt.read().unwrap().entry(p), Err(CvtError::Foreign));
    let c = other.container(other.top(), "/Sat/C").unwrap();
    let mut scratch = other.scratch();
    other.unpack(c, &[1, 0], &mut scratch).unwrap();
    assert_eq!(cvt.commit(&scratch, Time(0)), Err(CvtError::Foreign));
}

#[test]
fn a_held_guard_keeps_a_commit_out_until_it_is_dropped() {
    let m = Arc::new(read());
    let cvt = Arc::new(table(&m));
    commit(&m, &cvt, "/Sat/D", &[1], 1);
    let q = m.parameter(m.top(), "/Sat/Q").unwrap();
    let guard = cvt.read().unwrap();
    let (started, starting) = mpsc::channel();
    let writer = {
        let (m, cvt) = (Arc::clone(&m), Arc::clone(&cvt));
        std::thread::spawn(move || {
            started.send(()).unwrap();
            commit(&m, &cvt, "/Sat/D", &[2], 2);
        })
    };
    // The writer has started its commit, or is about to: either way the
    // guard still sees the table as it was.
    starting.recv().unwrap();
    assert_eq!(guard.entry(q).unwrap().value, Some(Datum::Int(1)));
    assert_eq!(guard.entry(q).unwrap().sequence, 1);
    drop(guard);
    writer.join().unwrap();
    let g = cvt.read().unwrap();
    let e = g.entry(q).unwrap();
    assert_eq!((e.value, e.sequence), (Some(Datum::Int(2)), 2));
}

#[test]
fn readers_on_many_threads_see_whole_commits() {
    const READERS: usize = 4;
    const PACKETS: i128 = 200;
    let m = Arc::new(read());
    let cvt = Arc::new(table(&m));
    let start = Arc::new(Barrier::new(READERS + 1));
    let p = m.parameter(m.top(), "/Sat/P").unwrap();
    let q = m.parameter(m.top(), "/Sat/Q").unwrap();
    let readers: Vec<_> = (0..READERS)
        .map(|_| {
            let (cvt, start) = (Arc::clone(&cvt), Arc::clone(&start));
            std::thread::spawn(move || {
                start.wait();
                let mut last = 0;
                loop {
                    let g = cvt.read().unwrap();
                    let (ep, eq) = (g.entry(p).unwrap(), g.entry(q).unwrap());
                    // One packet set both: a guard sees both or neither.
                    assert_eq!(ep.sequence, eq.sequence);
                    if let (Some(Datum::Int(a)), Some(Datum::Int(b))) =
                        (ep.value, eq.value)
                    {
                        assert_eq!(a + 1, b, "P and Q of one packet");
                    }
                    // Commits are seen in the order they are made.
                    assert!(ep.sequence >= last);
                    last = ep.sequence;
                    if last == PACKETS as u64 {
                        return;
                    }
                }
            })
        })
        .collect();
    start.wait();
    for k in 0..PACKETS {
        // P is k and Q k + 1; only the first packet, whose Q is 1,
        // holds R.
        let b = [k as u8, k as u8 + 1, 0];
        let len = if k == 0 { 3 } else { 2 };
        commit(&m, &cvt, "/Sat/C", &b[..len], k as i64);
    }
    for r in readers {
        r.join().unwrap();
    }
    assert_eq!(int(&m, &cvt, "P"), Some(PACKETS - 1));
}

/// Makes a table of [`read`]'s mission holding a packet of C, judged
/// valid, at time 10, T set to `abcd` by an operator at time 20, and V,
/// which doesn't persist, set to 3; and saves it.
///
/// # Returns
///
/// The mission, the table, and the save.
fn saved() -> (Mission, Cvt, Vec<u8>) {
    let m = read();
    let cvt = table(&m);
    commit(&m, &cvt, "/Sat/C", &[1, 1, 9], 10);
    let t = m.parameter(m.top(), "/Sat/T").unwrap();
    cvt.set(t, Datum::Str("abcd"), Time(20), Origin::Operator)
        .unwrap();
    let v = m.parameter(m.top(), "/Sat/V").unwrap();
    cvt.set(v, Datum::Int(3), Time(30), Origin::Operator)
        .unwrap();
    let mut buf = vec![0u8; cvt.save_size()];
    let n = cvt.save_into(&mut buf).unwrap();
    buf.truncate(n);
    (m, cvt, buf)
}

#[test]
fn a_restored_table_holds_the_saved_values_and_records() {
    let (m, _, bytes) = saved();
    let cvt = m.cvt_restored(&bytes).unwrap();
    let g = cvt.read().unwrap();
    let at = |name: &str| m.parameter(m.top(), &format!("/Sat/{name}"));
    let p = g.entry(at("P").unwrap()).unwrap();
    assert_eq!(p.value, Some(Datum::Int(1)));
    assert_eq!(p.state, State::Recorded);
    assert_eq!(p.origin, Some(Origin::Restore));
    assert_eq!((p.time, p.sequence), (Some(Time(10)), 1));
    assert_eq!(p.validity, Validity::Valid);
    assert_eq!(
        g.entry(at("R").unwrap()).unwrap().value,
        Some(Datum::Int(9))
    );
    let t = g.entry(at("T").unwrap()).unwrap();
    assert_eq!(t.value, Some(Datum::Str("abcd")));
    assert_eq!((t.time, t.origin), (Some(Time(20)), Some(Origin::Restore)));
    // V doesn't persist: no value. S was never recorded: its
    // initialValue, as a new table holds it.
    assert_eq!(g.entry(at("V").unwrap()).unwrap().state, State::Unset);
    let s = g.entry(at("S").unwrap()).unwrap();
    assert_eq!((s.state, s.value), (State::Initial, Some(Datum::Int(5))));
}

#[test]
fn a_restored_table_saves_the_same_values_again() {
    let (m, _, bytes) = saved();
    let cvt = m.cvt_restored(&bytes).unwrap();
    let mut again = vec![0u8; cvt.save_size()];
    let n = cvt.save_into(&mut again).unwrap();
    // The same but for each entry's origin, now a restore.
    assert_eq!(n, bytes.len());
    let restored = m.cvt_restored(&again[..n]);
    assert!(restored.is_ok(), "{restored:?}");
}

#[test]
fn a_save_into_too_small_a_buffer_names_the_size_needed() {
    let (m, cvt, bytes) = saved();
    assert!(cvt.save_size() >= bytes.len());
    let mut small = vec![0u8; bytes.len() - 1];
    let got = cvt.save_into(&mut small);
    assert_eq!(got, Err(CvtError::TooSmall { need: bytes.len() }));
    let mut buf = [0u8; 256];
    let (text, _) = m.describe_cvt_into(&got.unwrap_err(), &mut buf);
    assert!(
        text.contains(&format!("takes {} bytes", bytes.len())),
        "{text}"
    );
}

#[test]
fn a_restore_origin_is_refused_to_a_setter() {
    let m = read();
    let cvt = table(&m);
    let s = m.parameter(m.top(), "/Sat/S").unwrap();
    let got = cvt.set(s, Datum::Int(6), Time(5), Origin::Restore);
    assert_eq!(
        got,
        Err(CvtError::Origin {
            slot: s,
            origin: Origin::Restore
        })
    );
}

/// Makes a table from bytes, which must be refused, and gives the error.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `bytes` - The bytes.
///
/// # Returns
///
/// The error.
fn refused(m: &Mission, bytes: &[u8]) -> CvtError {
    match m.cvt_restored(bytes) {
        Ok(_) => panic!("restored, but should be refused"),
        Err(e) => e,
    }
}

/// Where the readings of a save start: after the mark (8 bytes), the
/// version (2) and the digest (32).
const READINGS: usize = 42;

/// Gives where a save's count of entries starts: after its readings,
/// a count of 2 bytes and, for each point, its tag and reading, each
/// after its length's byte, and a byte for the pin.
///
/// # Arguments
///
/// * `bytes` - The save.
///
/// # Returns
///
/// The count's offset.
fn count_at(bytes: &[u8]) -> usize {
    let n = u16::from_le_bytes([bytes[READINGS], bytes[READINGS + 1]]);
    let mut at = READINGS + 2;
    for _ in 0..n {
        at += 1 + usize::from(bytes[at]);
        at += 1 + usize::from(bytes[at]);
        at += 1;
    }
    at
}

/// Gives where the first entry of a save starts: after its count of
/// entries (4 bytes).
///
/// # Arguments
///
/// * `bytes` - The save.
///
/// # Returns
///
/// The entry's offset.
fn first(bytes: &[u8]) -> usize {
    count_at(bytes) + 4
}

#[test]
fn a_restore_refuses_bytes_without_the_mark() {
    let (m, _, mut bytes) = saved();
    bytes[0] = b'X';
    let want = CvtError::Format {
        at: 0,
        why: SaveFormatError::Mark,
    };
    assert_eq!(refused(&m, &bytes), want);
    assert_eq!(refused(&m, &[]), want);
}

#[test]
fn a_restore_refuses_another_version() {
    let (m, _, mut bytes) = saved();
    bytes[8] = 1;
    let got = refused(&m, &bytes);
    assert_eq!(
        got,
        CvtError::Version {
            saved: 1,
            supported: 2
        }
    );
}

#[test]
fn a_restore_refuses_another_missions_save_naming_both_digests() {
    let (m, _, mut bytes) = saved();
    bytes[10] ^= 0xff;
    let got = refused(&m, &bytes);
    let CvtError::Digest { saved, mission } = got else {
        panic!("a digest's refusal, not {got:?}");
    };
    assert_eq!(saved[0], mission[0] ^ 0xff);
    let mut buf = [0u8; 512];
    let (text, _) = m.describe_cvt_into(&got, &mut buf);
    let hex =
        |d: &[u8]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert!(text.contains(&hex(&saved)), "{text}");
    assert!(text.contains(&hex(&mission)), "{text}");
}

#[test]
fn a_restore_refuses_a_save_cut_short_or_with_bytes_after() {
    let (m, _, bytes) = saved();
    let got = refused(&m, &bytes[..bytes.len() - 1]);
    assert!(
        matches!(
            got,
            CvtError::Format {
                why: SaveFormatError::Short,
                ..
            }
        ),
        "{got:?}"
    );
    let mut more = bytes.clone();
    more.push(0);
    let got = refused(&m, &more);
    assert_eq!(
        got,
        CvtError::Format {
            at: bytes.len(),
            why: SaveFormatError::Trailing
        }
    );
}

#[test]
fn a_restore_refuses_a_slot_it_has_not_or_that_does_not_persist() {
    let (m, _, bytes) = saved();
    let f = first(&bytes);
    let mut whys = Vec::new();
    for slot in 0..64u32 {
        let mut b = bytes.clone();
        b[f..f + 4].copy_from_slice(&slot.to_le_bytes());
        if let Err(CvtError::Format { at, why }) = m.cvt_restored(&b) {
            if at == f {
                whys.push(why);
            }
        }
    }
    // V's slot doesn't persist; a number past the last slot is none.
    assert!(whys.contains(&SaveFormatError::NotPersistent), "{whys:?}");
    assert!(whys.contains(&SaveFormatError::Slot), "{whys:?}");
}

/// Gives the bytes of a save's first entry: the slot, time, validity,
/// sequence and origin (26 bytes), then a value and a raw value, each
/// an integer's kind byte and 16 bytes or a 0.
///
/// # Arguments
///
/// * `bytes` - The save.
///
/// # Returns
///
/// The entry's bytes.
fn first_entry(bytes: &[u8]) -> &[u8] {
    let f = first(bytes);
    let raw = f + 26 + 17;
    let end = if bytes[raw] == 0 { raw + 1 } else { raw + 17 };
    &bytes[f..end]
}

#[test]
fn a_restore_refuses_a_slot_given_twice() {
    let (m, _, bytes) = saved();
    let entry = first_entry(&bytes).to_vec();
    let mut b = bytes.clone();
    let c = count_at(&bytes);
    let count = u32::from_le_bytes(b[c..c + 4].try_into().unwrap()) + 1;
    b[c..c + 4].copy_from_slice(&count.to_le_bytes());
    b.extend_from_slice(&entry);
    let got = refused(&m, &b);
    assert_eq!(
        got,
        CvtError::Format {
            at: bytes.len(),
            why: SaveFormatError::Twice
        }
    );
}

#[test]
fn a_restore_refuses_an_undefined_validity_origin_or_kind() {
    let (m, _, bytes) = saved();
    // The validity, the origin and the value's kind.
    let f = first(&bytes);
    for at in [f + 12, f + 21, f + 26] {
        let mut b = bytes.clone();
        b[at] = 77;
        let got = refused(&m, &b);
        assert_eq!(
            got,
            CvtError::Format {
                at,
                why: SaveFormatError::Tag
            },
            "{at}"
        );
    }
}

#[test]
fn a_restore_refuses_a_value_the_slot_refuses() {
    // P's value as a boolean: the kind's byte and one byte, the rest of
    // the integer's 16 dropped.
    let (m, _, bytes) = saved();
    let f = first(&bytes);
    let mut b = bytes[..f + 26].to_vec();
    b.extend_from_slice(&[6, 1]);
    b.extend_from_slice(&bytes[f + 26 + 17..]);
    let got = refused(&m, &b);
    assert!(matches!(got, CvtError::Set { .. }), "{got:?}");
}

#[test]
fn a_restore_refuses_a_string_that_is_not_utf8() {
    let (m, _, bytes) = saved();
    // T's "abcd" is the only string: its bytes follow its length.
    let at = bytes.windows(4).position(|w| w == b"abcd").unwrap();
    let mut b = bytes.clone();
    b[at] = 0xff;
    let got = refused(&m, &b);
    assert_eq!(
        got,
        CvtError::Format {
            at,
            why: SaveFormatError::Text
        }
    );
}

#[test]
fn a_restore_refuses_a_save_made_under_other_readings_naming_both() {
    let (_, _, bytes) = saved();
    let m = read_with("withheld-across-packets:no-value");
    let got = refused(&m, &bytes);
    let CvtError::Readings {
        point,
        saved,
        mission,
    } = got
    else {
        panic!("a refusal for the readings, not {got:?}");
    };
    assert_eq!(point, "withheld-across-packets");
    let saved: Reading = saved.unwrap();
    assert_eq!((saved.reading, saved.pinned), ("reject", Some(0)));
    assert_eq!((mission.reading, mission.pinned), ("no-value", None));
    let mut buf = [0u8; 1024];
    let (text, _) = m.describe_cvt_into(&got, &mut buf);
    for want in [
        "withheld-across-packets:tcsxtce-0",
        "which reads it as reject",
        "withheld-across-packets:no-value",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
}

#[test]
fn a_restore_under_the_same_readings_is_taken() {
    let m = read_with("withheld-across-packets:no-value");
    let cvt = table(&m);
    let mut buf = vec![0u8; cvt.save_size()];
    let n = cvt.save_into(&mut buf).unwrap();
    assert!(m.cvt_restored(&buf[..n]).is_ok());
    let other = read();
    let got = refused(&other, &buf[..n]);
    assert!(matches!(got, CvtError::Readings { .. }), "{got:?}");
}

#[test]
fn a_restore_refuses_a_point_this_tcs_xtce_has_not() {
    let (m, _, bytes) = saved();
    // The first point's tag follows the count (2 bytes) and its length.
    let at = READINGS + 2;
    let mut b = bytes.clone();
    b[at + 1] = b'#';
    assert_eq!(
        refused(&m, &b),
        CvtError::Format {
            at,
            why: SaveFormatError::Point
        }
    );
}

#[test]
fn a_restore_refuses_a_reading_this_tcs_xtce_has_not() {
    let (m, _, bytes) = saved();
    let at = READINGS + 2;
    let reading = at + 1 + usize::from(bytes[at]);
    let mut b = bytes.clone();
    b[reading + 1] = b'#';
    assert_eq!(
        refused(&m, &b),
        CvtError::Format {
            at,
            why: SaveFormatError::Point
        }
    );
}

#[test]
fn a_restore_refuses_a_point_named_twice() {
    let (m, _, bytes) = saved();
    // The first point's bytes, given again after it and counted.
    let at = READINGS + 2;
    let mut end = at + 1 + usize::from(bytes[at]);
    end += 1 + usize::from(bytes[end]) + 1;
    let mut b = bytes[..end].to_vec();
    b.extend_from_slice(&bytes[at..end]);
    b.extend_from_slice(&bytes[end..]);
    let n = u16::from_le_bytes([b[READINGS], b[READINGS + 1]]) + 1;
    b[READINGS..READINGS + 2].copy_from_slice(&n.to_le_bytes());
    assert_eq!(
        refused(&m, &b),
        CvtError::Format {
            at: end,
            why: SaveFormatError::Point
        }
    );
}

#[test]
fn a_restore_refuses_a_save_that_leaves_a_point_out() {
    let (m, _, bytes) = saved();
    // The first point's bytes left out, and the count one less.
    let at = READINGS + 2;
    let mut end = at + 1 + usize::from(bytes[at]);
    end += 1 + usize::from(bytes[end]) + 1;
    let mut b = bytes[..at].to_vec();
    b.extend_from_slice(&bytes[end..]);
    let n = u16::from_le_bytes([b[READINGS], b[READINGS + 1]]) - 1;
    b[READINGS..READINGS + 2].copy_from_slice(&n.to_le_bytes());
    let got = refused(&m, &b);
    let CvtError::Readings { point, saved, .. } = got else {
        panic!("a refusal for the readings, not {got:?}");
    };
    assert_eq!((point, saved), ("absent-compare", None));
    let mut buf = [0u8; 1024];
    let (text, _) = m.describe_cvt_into(&got, &mut buf);
    assert!(text.contains("without the --resolve-open point"), "{text}");
}

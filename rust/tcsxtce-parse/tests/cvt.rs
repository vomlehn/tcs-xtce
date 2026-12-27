//! Tests of the current value table (CVT), `docs/cvt-design.rst`: each
//! field of an entry after a commit, a set, a left-out entry and a failed
//! decode; the order of commits; who may set a readOnly parameter; and
//! readers on several threads while another commits.

mod xtce;

use std::sync::mpsc;
use std::sync::{Arc, Barrier};

use tcsxtce_parse::dynxtce::{
    Cvt, CvtError, CvtLimits, CvtLook, Datum, Mission, Origin, State, Time,
    Validity,
};
use xtce::{mission, runtime};

/// Builds a mission: container C holds U8 P and U8 Q, then U8 R only
/// when Q is 1; container D holds U8 Q alone. P has a ValidityCondition,
/// true when Q is 1; R is marked readOnly; S, in no container, has the
/// initialValue 5; T, in no container, is a string of 4 bytes.
///
/// # Returns
///
/// The mission.
fn read() -> Mission {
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
    runtime(&text, "")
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
    m.cvt(&CvtLimits::default()).unwrap()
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

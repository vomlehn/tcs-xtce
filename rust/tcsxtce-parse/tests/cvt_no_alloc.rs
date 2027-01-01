//! Checks that a current value table allocates nothing once it is made:
//! taking a guard, reading entries, judging, committing and setting, and
//! unpacking a packet whose IncludeCondition reads a string from the
//! table and committing one that holds that string twice, and one
//! whose IncludeCondition reads an earlier value of it from its ring,
//! and saving the table into a buffer made at setup, as
//! `docs/cvt-design.rst` asks ("Sizing and allocation"). A
//! binary of its own, as it counts every allocation the process makes;
//! one test, as tests on other threads would count too.

mod xtce;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use tcsxtce_parse::dynxtce::{CvtLook, Datum, Origin, Time};
use xtce::{mission, runtime};

/// Counts the allocations the test makes.
struct Counting;

/// The allocations made so far.
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }

    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

#[test]
fn the_table_allocates_nothing_once_made() {
    let text = mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <StringParameterType name="Str"><StringDataEncoding>
            <SizeInBits><Fixed><FixedValue>64</FixedValue></Fixed>
            </SizeInBits></StringDataEncoding></StringParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="P" parameterTypeRef="U8"><ParameterProperties>
            <ValidityCondition><Comparison parameterRef="Q" value="1"/>
            </ValidityCondition></ParameterProperties></Parameter>
          <Parameter name="Q" parameterTypeRef="U8"/>
          <Parameter name="T" parameterTypeRef="Str"/>
          <Parameter name="W" parameterTypeRef="Str" initialValue="abcdefgh"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="C"><EntryList>
            <ParameterRefEntry parameterRef="P"/>
            <ParameterRefEntry parameterRef="Q"/>
            <ParameterRefEntry parameterRef="T"/></EntryList>
          </SequenceContainer>
          <SequenceContainer name="E"><EntryList>
            <ParameterRefEntry parameterRef="W"/>
            <ParameterRefEntry parameterRef="W"/></EntryList>
          </SequenceContainer>
          <SequenceContainer name="F"><EntryList>
            <ParameterRefEntry parameterRef="Q"/>
            <ParameterRefEntry parameterRef="T"><IncludeCondition>
              <Comparison parameterRef="W" instance="-2" value="zzzzzzzz"/>
            </IncludeCondition></ParameterRefEntry></EntryList>
          </SequenceContainer>
          <SequenceContainer name="D"><EntryList>
            <ParameterRefEntry parameterRef="Q"/>
            <ParameterRefEntry parameterRef="T"><IncludeCondition>
              <Comparison parameterRef="W" value="12345678"/>
            </IncludeCondition></ParameterRefEntry></EntryList>
          </SequenceContainer>
        </ContainerSet>"#,
        "",
    );
    // P's ValidityCondition reads Q, which another packet holds without
    // P (incomplete 17).
    let m = runtime(
        &text,
        "initial-in-history:counts,no-value-yet-decode:false,\
         alarm-reevaluation:own-update",
    );
    let c = m.container(m.top(), "/Sat/C").unwrap();
    let d = m.container(m.top(), "/Sat/D").unwrap();
    let f = m.container(m.top(), "/Sat/F").unwrap();
    let e_node = m.container(m.top(), "/Sat/E").unwrap();
    let w = m.parameter(m.top(), "/Sat/W").unwrap();
    let p = m.parameter(m.top(), "/Sat/P").unwrap();
    let t = m.parameter(m.top(), "/Sat/T").unwrap();
    let cvt = m.cvt().unwrap();
    let mut scratch = m.scratch();
    let mut message = [0u8; 256];
    let mut save = vec![0u8; cvt.save_size()];
    let before = ALLOCS.load(Ordering::Relaxed);
    for k in 0..10u8 {
        let packet = [k, k % 2, b'a', b'b', b'c', b'd', b'e', b'f', b'g', k];
        m.unpack(c, &packet, &mut scratch).unwrap();
        m.judge(&mut scratch).unwrap();
        cvt.commit(&scratch, Time(i64::from(k))).unwrap();
        {
            let g = cvt.read().unwrap();
            let e = g.entry(p).unwrap();
            assert_eq!(e.value, Some(Datum::Int(i128::from(k))));
            let _ = g.entry(t).unwrap();
        }
        cvt.set(t, Datum::Str("12345678"), Time(99), Origin::Operator)
            .unwrap();
        // A refusal, and its message, allocate nothing either.
        let e = cvt
            .set(t, Datum::Str("123456789"), Time(99), Origin::Operator)
            .unwrap_err();
        let _ = m.describe_cvt_into(&e, &mut message);
        // A packet whose IncludeCondition reads W from the table: T is
        // there only while W is 12345678, which E's packets and the
        // operator give it in turn.
        let with_t = [k, b'a', b'b', b'c', b'd', b'e', b'f', b'g', b'h'];
        {
            let g = cvt.read().unwrap();
            let held =
                g.entry(w).unwrap().value == Some(Datum::Str("12345678"));
            let packet = if held { &with_t[..] } else { &with_t[..1] };
            m.unpack_with(d, packet, &g, &mut scratch).unwrap();
        }
        cvt.commit(&scratch, Time(i64::from(k))).unwrap();
        if k % 2 == 0 {
            {
                let g = cvt.read().unwrap();
                // W twice: the table records the last copy, as
                // instance-zero:last, which the tcsxtce-0 pin gives,
                // reads it.
                let packet = b"zzzzzzzz12345678";
                m.unpack_with(e_node, packet, &g, &mut scratch).unwrap();
            }
            cvt.commit(&scratch, Time(i64::from(k))).unwrap();
            let g = cvt.read().unwrap();
            let got = g.entry(w).unwrap().value;
            assert_eq!(got, Some(Datum::Str("12345678")));
            // W's ring: the first copy, then what came before.
            let got = g.earlier(w, 1).unwrap().value;
            assert_eq!(got, Some(Datum::Str("zzzzzzzz")));
        } else {
            cvt.set(w, Datum::Str("zzzzzzzz"), Time(99), Origin::Operator)
                .unwrap();
        }
        // A packet whose IncludeCondition reads W two values back, from
        // its ring: T is there only while that value is zzzzzzzz.
        {
            let g = cvt.read().unwrap();
            let held =
                g.earlier(w, 2).unwrap().value == Some(Datum::Str("zzzzzzzz"));
            // From the second round on it is: the operator's setting or
            // E's first copy, as the latest is the setting or E's last.
            assert_eq!(held, k > 0, "{k}");
            let packet = if held { &with_t[..] } else { &with_t[..1] };
            m.unpack_with(f, packet, &g, &mut scratch).unwrap();
        }
        cvt.commit(&scratch, Time(i64::from(k))).unwrap();
        // A save, and a refusal of too small a buffer.
        let n = cvt.save_into(&mut save).unwrap();
        let e = cvt.save_into(&mut save[..n - 1]).unwrap_err();
        let _ = m.describe_cvt_into(&e, &mut message);
    }
    let made = ALLOCS.load(Ordering::Relaxed) - before;
    assert_eq!(made, 0, "allocations after the table was made");
}

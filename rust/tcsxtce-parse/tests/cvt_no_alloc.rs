//! Checks that a current value table allocates nothing once it is made:
//! taking a guard, reading entries, judging, committing and setting, as
//! `docs/cvt-design.rst` asks ("Sizing and allocation"). A binary of its
//! own, as it counts every allocation the process makes.

mod xtce;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use tcsxtce_parse::dynxtce::{CvtLimits, CvtLook, Datum, Origin, Time};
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
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="C"><EntryList>
            <ParameterRefEntry parameterRef="P"/>
            <ParameterRefEntry parameterRef="Q"/>
            <ParameterRefEntry parameterRef="T"/></EntryList>
          </SequenceContainer>
        </ContainerSet>"#,
        "",
    );
    let m = runtime(&text, "");
    let c = m.container(m.top(), "/Sat/C").unwrap();
    let p = m.parameter(m.top(), "/Sat/P").unwrap();
    let t = m.parameter(m.top(), "/Sat/T").unwrap();
    let cvt = m.cvt(&CvtLimits::default()).unwrap();
    let mut scratch = m.scratch();
    let mut message = [0u8; 256];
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
    }
    let made = ALLOCS.load(Ordering::Relaxed) - before;
    assert_eq!(made, 0, "allocations after the table was made");
}

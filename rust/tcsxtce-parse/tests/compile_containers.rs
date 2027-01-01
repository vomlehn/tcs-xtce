//! Tests of how the parser lays out containers: included and repeated
//! containers, locations, string and boolean encodings, lookups, member
//! and element paths, boolean expressions and the counts encoding
//! computes. Ported from the ContainerTests, AggregateCalibratorTests,
//! LocationTests, EncodingTests, LookupAndLocationTests, MemberPathTests,
//! BooleanExpressionTests, DerivedSizeTests and ElementTests of the Python
//! parser's `python/tests/compiler/test_compile.py`.

mod xtce;

use std::sync::Arc;

use tcsxtce_parse::compile::types::{item_bits, member_path};
use tcsxtce_parse::model::{
    Calibrator, Count, Criterion, Encoding, Error, Index, Item, Mission, Node,
    PathStep, Step, Term,
};
use tcsxtce_parse::text::wire_cap;
use xtce::{
    agg, aggregate, aggregate_mission, array, array_mission, assert_invalid,
    assert_refused_as, assert_unsupported, compile, criterion, dim, dynamic,
    dynamic_with, field_names, field_vt, first, fixed, int, kind, mission,
    resolved, try_compile_with, Options, COUNT_THEN_ARRAY,
};

// --- documents ----------------------------------------------------------

/// Builds telemetry where Status includes container Record.
///
/// # Arguments
///
/// * `record` - The XML inside Record.
/// * `entry`  - The XML inside Status's ContainerRefEntry to Record.
///
/// # Returns
///
/// The XTCE document.
fn container_mission(record: &str, entry: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U4" signed="false">
          <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <StringParameterType name="S"><StringDataEncoding>
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar></Variable>
            </StringDataEncoding></StringParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="A" parameterTypeRef="U4"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="Text" parameterTypeRef="S"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status"><EntryList>
            <ParameterRefEntry parameterRef="N"/>
            <ContainerRefEntry containerRef="Record">{entry}</ContainerRefEntry>
          </EntryList></SequenceContainer>
          <SequenceContainer name="Record" abstract="true">
            {record}
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds a RepeatEntry of N copies.
fn repeat() -> String {
    format!("<RepeatEntry><Count>{}</Count></RepeatEntry>", dynamic("N"))
}

/// Builds a container's BinaryEncoding of a fixed size.
fn size(bits: i64) -> String {
    format!(
        "<BinaryEncoding><SizeInBits><FixedValue>{bits}</FixedValue>\
         </SizeInBits></BinaryEncoding>"
    )
}

/// Builds an EntryList.
fn entries(refs: &[&str]) -> String {
    format!("<EntryList>{}</EntryList>", refs.concat())
}

/// Builds a ParameterRefEntry.
///
/// # Arguments
///
/// * `name`   - The parameter's name.
/// * `offset` - `reference:bits` for a LocationInContainerInBits with that
///              referenceLocation and fixed offset; nothing for none.
///
/// # Returns
///
/// The entry's XML.
fn entry(name: &str, offset: &str) -> String {
    let loc = match offset.split_once(':') {
        Some((at, bits)) => {
            format!(r#"<LocationInContainerInBits referenceLocation="{at}">"#)
                + &format!(
            "<FixedValue>{bits}</FixedValue></LocationInContainerInBits>"
        )
        }
        None => String::new(),
    };
    format!(r#"<ParameterRefEntry parameterRef="{name}">{loc}"#)
        + "</ParameterRefEntry>"
}

/// Builds a ParameterRefEntry with no location.
fn plain(name: &str) -> String {
    entry(name, "")
}

/// Builds container_mission with Status's own entries.
///
/// # Arguments
///
/// * `refs`   - The XML of Status's entries after N.
/// * `record` - Record's contents; when given, Record is included before
///              `refs`.
///
/// # Returns
///
/// The XTCE document.
fn packet_mission(refs: &[String], record: &str) -> String {
    let inc = if record.is_empty() {
        ""
    } else {
        r#"<ContainerRefEntry containerRef="Record"/>"#
    };
    let record = if record.is_empty() {
        entries(&[])
    } else {
        record.to_string()
    };
    container_mission(&record, "").replacen(
        r#"<ContainerRefEntry containerRef="Record"></ContainerRefEntry>"#,
        &(inc.to_string() + &refs.concat()),
        1,
    )
}

/// Builds telemetry with a boolean X encoded as a terminated string.
///
/// # Arguments
///
/// * `attrs` - More attributes of X's BooleanParameterType.
/// * `bits`  - The string's fixed size in bits.
///
/// # Returns
///
/// The XTCE document.
fn bool_string(attrs: &str, bits: i64) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <BooleanParameterType name="T" {attrs}><StringDataEncoding>
          <SizeInBits>
            <Fixed><FixedValue>{bits}</FixedValue></Fixed>
            <TerminationChar>00</TerminationChar>
          </SizeInBits></StringDataEncoding></BooleanParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="X" parameterTypeRef="T"/></ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status"><EntryList>
          <ParameterRefEntry parameterRef="X"/></EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds a DiscreteLookupList on parameter N.
///
/// # Arguments
///
/// * `cases`   - (value of N, result) pairs.
/// * `default` - The result when no case matches.
///
/// # Returns
///
/// The list's XML.
fn lookup(cases: &[(&str, i64)], default: i64) -> String {
    let body: String = cases
        .iter()
        .map(|(n, v)| {
            format!(r#"<DiscreteLookup value="{v}"><Comparison "#)
                + &format!(r#"parameterRef="N" value="{n}"/></DiscreteLookup>"#)
        })
        .collect();
    format!(r#"<DiscreteLookupList defaultValue="{default}">{body}"#)
        + "</DiscreteLookupList>"
}

/// Builds telemetry with a restricted derived container.
///
/// U8 parameters A and B, an S8 S, a float X, and a container Derived of
/// abstract Base chosen by `criteria`.
///
/// # Arguments
///
/// * `criteria` - The XML inside RestrictionCriteria.
///
/// # Returns
///
/// The XTCE document.
fn gate_mission(criteria: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="S8">
          <IntegerDataEncoding sizeInBits="8" encoding="twosComplement"/>
          </IntegerParameterType>
          <FloatParameterType name="F"><FloatDataEncoding sizeInBits="32"/>
          </FloatParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="S" parameterTypeRef="S8"/>
          <Parameter name="X" parameterTypeRef="F"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Base" abstract="true"><EntryList>
            <ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="B"/>
            <ParameterRefEntry parameterRef="S"/>
            <ParameterRefEntry parameterRef="X"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="Derived"><EntryList/>
            <BaseContainer containerRef="Base">
            <RestrictionCriteria>{criteria}</RestrictionCriteria>
            </BaseContainer>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds a BooleanExpression Condition comparing two values.
///
/// # Arguments
///
/// * `lhs` - The parameter on the left.
/// * `op`  - The comparison operator, such as `<=`.
/// * `rhs` - The parameter on the right, or `=` and a value.
///
/// # Returns
///
/// The Condition's XML.
fn check(lhs: &str, op: &str, rhs: &str) -> String {
    let right = match rhs.strip_prefix('=') {
        Some(v) => format!("<Value>{v}</Value>"),
        None => format!(r#"<ParameterInstanceRef parameterRef="{rhs}"/>"#),
    };
    let op = op.replace('<', "&lt;").replace('>', "&gt;");
    format!(r#"<Condition><ParameterInstanceRef parameterRef="{lhs}"/>"#)
        + &format!("<ComparisonOperator>{op}</ComparisonOperator>{right}")
        + "</Condition>"
}

// --- the model ----------------------------------------------------------

/// Gives the first criterion of the conditional item `i` of the first
/// node of a mission.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `i` - The item's place.
///
/// # Returns
///
/// The comparison.
///
/// # Panics
///
/// If the item isn't conditional on a comparison.
fn cond_criterion(m: &Mission, i: usize) -> &Criterion {
    match &first(m).items[i] {
        Item::Cond(c) => criterion(&c.criteria[0], m),
        it => panic!("item {i} is a {}, not a Cond", kind(it)),
    }
}

/// Makes an element step with a count, as the Python's `Index(i, count)`.
fn index(i: i64, count: Option<i64>) -> PathStep {
    index_with(i, count, 0, 1, 0)
}

/// Makes an element step.
///
/// # Arguments
///
/// * `i`      - The element, counted from 0.
/// * `count`  - The elements, `None` when another value gives them.
/// * `stride` - The stride of a later dimension whose count varies.
/// * `per`    - What the length is divided by to give that dimension.
/// * `need`   - The least size of it for which the element is there.
///
/// # Returns
///
/// The step.
fn index_with(
    i: i64,
    count: Option<i64>,
    stride: i64,
    per: i64,
    need: i64,
) -> PathStep {
    PathStep::Index(Index {
        i,
        count,
        stride,
        per,
        need,
    })
}

// --- ContainerTests -----------------------------------------------------

#[test]
fn repeated_container_is_a_list_of_aggregates() {
    let record =
        size(24) + &entries(&[&plain("A"), &entry("B", "previousEntry:3")]);
    let m = compile(&container_mission(&record, &repeat()));
    let vt = field_vt(&m, 0);
    assert_eq!(vt.kind, "array");
    let a = agg(vt.elem());
    let got: Vec<_> = a.members.iter().map(|x| x.ident.as_str()).collect();
    assert_eq!(got, ["a", "b"]);
    // 4 + 3 + 8 = 15 of 24 bits, padded by the copy's entries.
    assert_eq!(a.body.as_deref().expect("entries").bits, Some(24));
    assert_eq!(item_bits(vt.elem()), 24);
    assert_eq!(m.aggregates[0].ident.get().unwrap(), "Record");
}

#[test]
fn container_start_locations() {
    let record = entries(&[&plain("A"), &entry("B", "containerStart:8")]);
    let m = compile(&container_mission(&record, &repeat()));
    let a = agg(field_vt(&m, 0).elem());
    // A's 4 bits, then B's 8 from bit 8.
    assert_eq!(a.body.as_deref().expect("entries").bits, Some(16));
}

#[test]
fn fixed_size_pads_an_included_container() {
    let m = compile(&container_mission(
        &(size(16) + &entries(&[&plain("A")])),
        "",
    ));
    match first(&m).items.last() {
        Some(Item::Pad(p)) => assert_eq!(p.bits, 12),
        it => panic!("{it:?} is not a Pad"),
    }
    assert_eq!(first(&m).max_bytes, 3);
}

#[test]
fn size_with_entries_whose_size_varies_is_filled() {
    let m = compile(&container_mission(
        &(size(64) + &entries(&[&plain("Text")])),
        "",
    ));
    match first(&m).items.last() {
        Some(Item::Fill(f)) => {
            assert!(matches!(f.size, Count::Int(64)), "{:?}", f.size)
        }
        it => panic!("{it:?} is not a Fill"),
    }
    assert_eq!(first(&m).max_bytes, 9); // N, then the 64 bits
}

/// Finds the first Seek among the items of the first node of a mission.
///
/// # Arguments
///
/// * `m` - The mission.
///
/// # Returns
///
/// The Seek.
///
/// # Panics
///
/// If there is none.
fn first_seek(m: &Mission) -> &tcsxtce_parse::model::Seek {
    first(m)
        .items
        .iter()
        .find_map(|it| match it {
            Item::Seek(s) => Some(s),
            _ => None,
        })
        .expect("a Seek")
}

#[test]
fn end_of_a_container_whose_size_a_value_gives() {
    // Record is N bits, and B ends at its end: a Seek from Record's start
    // of N bits less B's 8, which must not go back.
    let record = format!(
        "<BinaryEncoding><SizeInBits>{}</SizeInBits></BinaryEncoding>",
        dynamic("N")
    ) + &entries(&[&plain("A"), &entry("B", "containerEnd:0")]);
    let m = compile(&container_mission(&record, ""));
    let seek = first_seek(&m);
    assert_eq!((seek.back, seek.ahead), (8, true));
    match &seek.offset {
        Count::Dyn(d) => {
            assert_eq!(d.local.unwrap().get(&m.recs).name, "N")
        }
        c => panic!("{c:?} is not given by a value"),
    }
}

#[test]
fn end_of_a_container_by_a_count() {
    // N copies of B end the 64-bit Record: a Seek 64 bits from its start,
    // less N bytes, which must not go back.
    let end = r#"<ParameterRefEntry parameterRef="B">"#.to_string()
        + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
        + "<FixedValue>0</FixedValue></LocationInContainerInBits>"
        + &repeat()
        + "</ParameterRefEntry>";
    let m = compile(&container_mission(
        &(size(64) + &entries(&[&plain("A"), &end])),
        "",
    ));
    let seek = first_seek(&m);
    assert!(matches!(seek.offset, Count::Int(64)), "{:?}", seek.offset);
    assert_eq!((seek.back, seek.ahead), (0, true));
    let span = seek.spans.first().expect("a span");
    match &span.count {
        Count::Dyn(d) => {
            assert_eq!(d.local.unwrap().get(&m.recs).name, "N")
        }
        c => panic!("{c:?} is not given by a value"),
    }
    assert_eq!(span.each, 8);
}

#[test]
fn containers_rejected() {
    let a = plain("A");
    let text = plain("Text");
    let cases: Vec<(String, String, &str)> = vec![
        (
            size(64) + &entries(&[&a, &entry("Text", "containerEnd:0")]),
            String::new(),
            "a location from the container's end for Text, whose size \
             only decoding it tells",
        ),
        (
            entries(&[&text, &entry("B", "containerEnd:0")]),
            String::new(),
            "a location from the end of an included container whose size \
             varies",
        ),
        (
            size(8) + &entries(&[&a, &plain("B")]),
            String::new(),
            "its entries take 12 bits in every packet, and its SizeInBits \
             is 8",
        ),
    ];
    for (record, entry, why) in cases {
        assert_refused_as(&container_mission(&record, &entry), why, false);
    }
}

#[test]
fn repeated_container_entries_placed_by_location() {
    // Copies are decoded and encoded by their entries, so entries that
    // overlap, or that follow a value whose size varies, are measured by
    // them: the first a fixed size, the second none.
    let a = plain("A");
    let m = compile(&container_mission(
        &entries(&[&a, &entry("B", "previousEntry:-2")]),
        &repeat(),
    ));
    let b = agg(field_vt(&m, 0).elem())
        .body
        .as_deref()
        .expect("entries");
    assert_eq!(b.bits, Some(10));
    let m = compile(&container_mission(
        &entries(&[&plain("Text"), &entry("A", "containerStart:80")]),
        &repeat(),
    ));
    let b = agg(field_vt(&m, 0).elem())
        .body
        .as_deref()
        .expect("entries");
    assert_eq!(b.bits, None);
}

#[test]
fn repeated_container_whose_size_varies() {
    // A fixed size with entries whose size varies: each copy is padded up
    // to it.
    let m = compile(&container_mission(
        &(size(64) + &entries(&[&plain("Text")])),
        &repeat(),
    ));
    assert_eq!(item_bits(field_vt(&m, 0).elem()), 64);
    // A size an entry of the copy gives: that member's.
    let dynamic = format!(
        "<BinaryEncoding><SizeInBits>{}</SizeInBits></BinaryEncoding>",
        dynamic_with("B", "8", "0")
    );
    let m = compile(&container_mission(
        &(dynamic.clone() + &entries(&[&plain("B"), &plain("A")])),
        &repeat(),
    ));
    let a = agg(field_vt(&m, 0).elem());
    let body = a.body.as_deref().expect("entries");
    let size = body.items.iter().find_map(|it| match it {
        Item::Fill(f) if f.start == body.start => Some(&f.size),
        _ => None,
    });
    let Some(Count::Dyn(d)) = size else {
        panic!("not a size from a value: {size:?}");
    };
    assert_eq!(d.max_total(), 255 * 8);
    // Not from a value never decoded before it.
    assert_unsupported(
        &container_mission(
            &(dynamic.clone() + &entries(&[&plain("A")])),
            &repeat(),
        ),
        "size or count from /Sat/B, which is not decoded before it",
    );
    // From a value outside the copy, decoded before it: measured by the
    // copy's entries alone.
    let outside = format!(
        "<BinaryEncoding><SizeInBits>{}</SizeInBits></BinaryEncoding>",
        dynamic_with("N", "8", "0")
    );
    let m = compile(&container_mission(
        &(outside + &entries(&[&plain("A")])),
        &repeat(),
    ));
    let a = agg(field_vt(&m, 0).elem());
    assert_eq!(a.body.as_deref().expect("entries").bits, None);
    // A count inside a copy from a value outside it.
    compile(&container_mission(
        &entries(&[&(format!(
            r#"<ParameterRefEntry parameterRef="B">{}"#,
            repeat()
        ) + "</ParameterRefEntry>")]),
        &repeat(),
    ));
}

// --- AggregateCalibratorTests -------------------------------------------

#[test]
fn member_calibrator_uses_an_earlier_value() {
    let text = mission(
        r#"
            <ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
              <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <FloatParameterType name="F"><IntegerDataEncoding sizeInBits="8">
                <ContextCalibratorList><ContextCalibrator><ContextMatch>
                <Comparison parameterRef="M" value="1"/></ContextMatch>
                <Calibrator><PolynomialCalibrator>
                <Term coefficient="2" exponent="1"/></PolynomialCalibrator>
                </Calibrator></ContextCalibrator></ContextCalibratorList>
              </IntegerDataEncoding></FloatParameterType>
              <AggregateParameterType name="A"><MemberList>
                <Member name="V" typeRef="F"/></MemberList>
              </AggregateParameterType>
            </ParameterTypeSet>
            <ParameterSet>
              <Parameter name="M" parameterTypeRef="U8"/>
              <Parameter name="P" parameterTypeRef="A"/>
              <Parameter name="Q" parameterTypeRef="A"/>
            </ParameterSet>
            <ContainerSet>
              <SequenceContainer name="S"><EntryList>
                <ParameterRefEntry parameterRef="M"/>
                <ParameterRefEntry parameterRef="P"/>
                <ParameterRefEntry parameterRef="Q"/>
              </EntryList></SequenceContainer>
            </ContainerSet>"#,
        "",
    );
    let m = compile(&text);
    let (p, q) = (field_vt(&m, 1), field_vt(&m, 2));
    // Each use is bound to the packet's M; both are the one type A.
    match &agg(p).members[0].vtype.calibrator {
        Some(Calibrator::Context(c)) => assert!(c.bound),
        c => panic!("{c:?} is not a context calibrator"),
    }
    assert!(Arc::ptr_eq(
        p.origin.as_ref().unwrap(),
        q.origin.as_ref().unwrap()
    ));
    let idents: Vec<_> = m.aggregates.iter().map(|a| a.ident.get()).collect();
    assert_eq!(idents, [p.ident.get()]);
    assert_eq!(q.ident.get(), p.ident.get());
}

// --- LocationTests ------------------------------------------------------

/// Compiles packet_mission and gives its first node's items.
///
/// # Arguments
///
/// * `refs`   - The XML of Status's entries after N.
/// * `record` - Record's contents, included before `refs`; nothing for no
///              Record.
///
/// # Returns
///
/// The items, or what the parser says is wrong.
///
/// # Errors
///
/// What the parser says is wrong.
fn located(refs: &[String], record: &str) -> Result<Vec<Item>, Error> {
    let m = try_compile_with(
        &[&packet_mission(refs, record)],
        &Options::default(),
    )?;
    Ok(first(&m).items.clone())
}

#[test]
fn next_entry_follows_refused() {
    // B follows A with no location of its own, so A's location has no
    // fixed address to count back from: refused, as 660.1-G-2 5.3.2.2.5
    // requires one (the user's decision Q215). tcs-xtce read the distance
    // as the gap between them before.
    match located(&[entry("A", "nextEntry:4"), plain("B")], "") {
        Err(Error::Invalid(e)) => assert!(
            e.contains("has no fixed address of its own")
                && e.contains("5.3.2.2.5"),
            "{e}"
        ),
        r => panic!("not refused as invalid: {r:?}"),
    }
}

#[test]
fn next_entry_backward() {
    // B is 32 bits from the start, so A (4 bits) ends 2 bits before.
    let items = located(
        &[entry("A", "nextEntry:2"), entry("B", "containerStart:32")],
        "",
    )
    .unwrap();
    match &items[1] {
        Item::Seek(s) => {
            assert_eq!(s.from_start, Some(0));
            assert!(matches!(s.offset, Count::Int(26)), "{:?}", s.offset);
        }
        it => panic!("{} is not a Seek", kind(it)),
    }
}

#[test]
fn container_end_in_a_packet_of_varying_size() {
    let items =
        located(&[plain("Text"), entry("B", "containerEnd:8")], "").unwrap();
    let kinds: Vec<_> = items.iter().map(kind).collect();
    assert_eq!(kinds[kinds.len() - 3..], ["TailSeek", "Value", "TailPad"]);
    match (&items[items.len() - 3], &items[items.len() - 1]) {
        (Item::TailSeek(s), Item::TailPad(p)) => {
            assert_eq!(s.back, 16);
            assert!(matches!(p.bits, Count::Int(8)), "{:?}", p.bits);
        }
        _ => unreachable!(),
    }
}

/// Builds a ParameterRefEntry for B located from its container's end
/// by as many bits as N gives.
///
/// # Returns
///
/// The entry's XML.
fn b_from_end_by_n() -> String {
    r#"<ParameterRefEntry parameterRef="B">"#.to_string()
        + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
        + &dynamic("N")
        + "</LocationInContainerInBits></ParameterRefEntry>"
}

/// Gives the name of the value a DynSize reads.
///
/// # Arguments
///
/// * `d` - The DynSize.
/// * `m` - The mission.
///
/// # Returns
///
/// The name.
fn dyn_name(d: &tcsxtce_parse::model::DynSize, m: &Mission) -> String {
    d.local.unwrap().get(&m.recs).name.clone()
}

#[test]
fn end_of_a_fixed_size_container_by_a_value() {
    // B ends N bits before the end of the 64-bit Record: a Seek from its
    // start of 64 bits, less B's 8 and N, which must not go back.
    let m = compile(&container_mission(
        &(size(64) + &entries(&[&plain("A"), &b_from_end_by_n()])),
        "",
    ));
    let seek = first_seek(&m);
    assert!(matches!(seek.offset, Count::Int(56)), "{:?}", seek.offset);
    assert_eq!((seek.back, seek.ahead), (0, true));
    let d = seek.dists.first().expect("a distance");
    assert_eq!(dyn_name(d, &m), "N");
}

#[test]
fn end_of_a_packet_of_varying_size_by_a_value() {
    // B ends N bits before the packet's end, and N zero bits follow it.
    let m = compile(&packet_mission(&[plain("Text"), b_from_end_by_n()], ""));
    let items = &first(&m).items;
    let kinds: Vec<_> = items.iter().map(kind).collect();
    assert_eq!(kinds[kinds.len() - 3..], ["TailSeek", "Value", "TailPad"]);
    match (&items[items.len() - 3], &items[items.len() - 1]) {
        (Item::TailSeek(s), Item::TailPad(p)) => {
            assert_eq!(s.back, 8);
            assert_eq!(dyn_name(s.dists.first().expect("a distance"), &m), "N");
            match &p.bits {
                Count::Dyn(d) => assert_eq!(dyn_name(d, &m), "N"),
                c => panic!("{c:?} is not given by a value"),
            }
        }
        _ => unreachable!(),
    }
}

#[test]
fn locations_rejected() {
    let cases: Vec<(Vec<String>, String, &str)> = vec![
        (
            vec![entry("A", "nextEntry:4"), entry("B", "previousEntry:3")],
            String::new(),
            "has no fixed address of its own",
        ),
        (
            vec![plain("A"), entry("B", "nextEntry:4")],
            String::new(),
            "an entry located from the next entry, without one after",
        ),
        (
            vec![
                entry("Text", "nextEntry:0"),
                entry("B", "containerStart:80"),
            ],
            String::new(),
            "whose size only decoding it tells",
        ),
        (
            vec![entry("B", "containerEnd:0"), plain("A")],
            String::new(),
            "is not its last",
        ),
        (
            vec![entry("B", "containerEnd:8"), entry("A", "containerEnd:0")],
            String::new(),
            "is not its last",
        ),
        (
            vec![],
            entries(&[&plain("Text"), &entry("A", "containerEnd:0")]),
            "a location from the end of an included container",
        ),
    ];
    for (refs, record, why) in cases {
        // Locations that contradict each other or name nothing are
        // issues; the rest, what tcs-xtce can't do.
        let wrong = why.contains("no fixed address")
            || why.contains("without one after");
        match located(&refs, &record) {
            Err(Error::Invalid(e)) if wrong => {
                assert!(e.contains(why), "{e:?} does not say {why:?}")
            }
            Err(Error::Unsupported(e)) if !wrong => {
                assert!(e.contains(why), "{e:?} does not say {why:?}")
            }
            r => panic!("{why}: {r:?}"),
        }
    }
}

/// Gives a mission whose Status holds N, then Record included with a
/// nextEntry location of 0, then B at bit 40 of Status.
///
/// # Arguments
///
/// * `record` - Record's contents.
///
/// # Returns
///
/// The XTCE document.
fn next_of_included(record: &str) -> String {
    container_mission(
        record,
        r#"<LocationInContainerInBits referenceLocation="nextEntry">
           <FixedValue>0</FixedValue></LocationInContainerInBits>"#,
    )
    .replacen(
        "</ContainerRefEntry>",
        &("</ContainerRefEntry>".to_string()
            + &entry("B", "containerStart:40")),
        1,
    )
}

#[test]
fn next_entry_back_over_an_included_container() {
    // Record takes 16 bits, its size pad too, and ends where B starts at
    // bit 40, so it starts at bit 24.
    let m = compile(&next_of_included(&(size(16) + &entries(&[&plain("A")]))));
    let seek = first_seek(&m);
    assert_eq!(seek.from_start, Some(0));
    assert!(matches!(seek.offset, Count::Int(24)), "{:?}", seek.offset);
}

#[test]
fn next_entry_over_a_container_whose_size_varies_rejected() {
    // A conditional entry in Record makes its size vary.
    let cond = r#"<ParameterRefEntry parameterRef="A"><IncludeCondition>
        <Comparison parameterRef="N" value="1"/></IncludeCondition>
        </ParameterRefEntry>"#;
    assert_unsupported(
        &next_of_included(&entries(&[&plain("B"), cond])),
        "an included container or segment whose size varies",
    );
}

#[test]
fn indirect_entry_from_the_container_end() {
    // Sel names A (4 bits) or B (8 bits), which ends the 64-bit packet:
    // each choice has its own Seek from the start.
    let doc = mission(
        r#"
        <ParameterTypeSet>
          <EnumeratedParameterType name="E"><IntegerDataEncoding
            sizeInBits="8"/><EnumerationList>
            <Enumeration value="1" label="A"/>
            <Enumeration value="2" label="B"/></EnumerationList>
          </EnumeratedParameterType>
          <IntegerParameterType name="U4" signed="false">
          <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="Sel" parameterTypeRef="E"/>
          <Parameter name="A" parameterTypeRef="U4"/>
          <Parameter name="B" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status">
            <BinaryEncoding><SizeInBits><FixedValue>64</FixedValue>
            </SizeInBits></BinaryEncoding>
            <EntryList>
            <ParameterRefEntry parameterRef="Sel"/>
            <IndirectParameterRefEntry>
              <LocationInContainerInBits referenceLocation="containerEnd">
              <FixedValue>0</FixedValue></LocationInContainerInBits>
              <ParameterInstance parameterRef="Sel"/>
            </IndirectParameterRefEntry>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
        "",
    );
    let m = compile(&doc);
    let offsets: Vec<i64> = first(&m)
        .items
        .iter()
        .filter_map(|it| match it {
            Item::Cond(c) => match &c.items[..] {
                [Item::Seek(s), Item::Value(_)] => match s.offset {
                    Count::Int(o) => Some(o),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(offsets, [60, 56]);
}

#[test]
fn included_container_from_the_container_end() {
    // The 16-bit Inner ends the 64-bit Record: a Seek 48 bits from its
    // start.
    let inner = r#"<SequenceContainer name="Inner" abstract="true">"#
        .to_string()
        + &size(16)
        + &entries(&[&plain("B")])
        + "</SequenceContainer>";
    let at_end = r#"<ContainerRefEntry containerRef="Inner">"#.to_string()
        + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
        + "<FixedValue>0</FixedValue></LocationInContainerInBits>"
        + "</ContainerRefEntry>";
    let doc =
        container_mission(&(size(64) + &entries(&[&plain("A"), &at_end])), "")
            .replacen("</ContainerSet>", &(inner + "</ContainerSet>"), 1);
    let m = compile(&doc);
    let seek = first_seek(&m);
    assert!(
        seek.from_start.is_some(),
        "{seek:?} is not from Record's start"
    );
    assert!(matches!(seek.offset, Count::Int(48)), "{:?}", seek.offset);
}

#[test]
fn conditional_entry_from_the_end_of_a_packet_of_varying_size() {
    // B, there when N is 1, ends a byte before the packet's end.
    let cond = r#"<ParameterRefEntry parameterRef="B">
        <LocationInContainerInBits referenceLocation="containerEnd">
        <FixedValue>8</FixedValue></LocationInContainerInBits>
        <IncludeCondition><Comparison parameterRef="N" value="1"/>
        </IncludeCondition></ParameterRefEntry>"#;
    let items = located(&[plain("Text"), cond.to_string()], "").unwrap();
    let Some(Item::Cond(c)) = items.last() else {
        panic!("{:?} doesn't end with a Cond", items.last());
    };
    let kinds: Vec<_> = c.items.iter().map(kind).collect();
    assert_eq!(kinds, ["TailSeek", "Value", "TailPad"]);
}

// --- EncodingTests ------------------------------------------------------

#[test]
fn boolean_as_a_string() {
    let m = compile(&bool_string(
        r#"oneStringValue="on" zeroStringValue="off""#,
        32,
    ));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (
            vt.kind.as_str(),
            vt.one_string.as_str(),
            vt.zero_string.as_str(),
            item_bits(vt)
        ),
        ("bool", "on", "off", 32)
    );
    // The defaults are the schema's True and False, which need 5 bytes
    // (contradictory 39).
    let m = compile(&bool_string("", 40));
    let vt = field_vt(&m, 0);
    assert_eq!(
        (vt.one_string.as_str(), vt.zero_string.as_str()),
        ("True", "False")
    );
}

#[test]
fn boolean_strings_rejected() {
    for (attrs, bits, why) in [
        (
            r#"oneStringValue="a" zeroStringValue="a""#,
            32,
            "are both 'a'",
        ),
        (
            r#"oneStringValue="toolong" zeroStringValue="no""#,
            32,
            "'toolong' does not fit its encoding",
        ),
        ("", 32, "'False' does not fit its encoding"),
    ] {
        assert_invalid(&bool_string(attrs, bits), why);
    }
}

#[test]
fn string_as_binary() {
    let text = mission(
        r#"
            <ParameterTypeSet>
              <StringParameterType name="T"><BinaryDataEncoding><SizeInBits>
                <FixedValue>24</FixedValue></SizeInBits></BinaryDataEncoding>
                </StringParameterType>
              <StringParameterType name="R"><BinaryDataEncoding><SizeInBits>
                <FixedValue>-1</FixedValue></SizeInBits></BinaryDataEncoding>
                </StringParameterType>
            </ParameterTypeSet>
            <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
            <Parameter name="Y" parameterTypeRef="R"/></ParameterSet>
            <ContainerSet>
              <SequenceContainer name="Status"><EntryList>
              <ParameterRefEntry parameterRef="X"/></EntryList>
              </SequenceContainer>
              <SequenceContainer name="Rest"><EntryList>
              <ParameterRefEntry parameterRef="Y"/></EntryList>
              </SequenceContainer>
            </ContainerSet>"#,
        "",
    );
    // R's SizeInBits of -1, read as Yamcs reads it, holds no string that
    // tcs-xtce reads yet.
    let opts = Options {
        skip: true,
        matching: vec!["negative-size:yamcs"],
        ..Options::default()
    };
    let m = try_compile_with(&[&text], &opts).unwrap();
    let vt = field_vt(&m, 0);
    assert_eq!((vt.kind.as_str(), vt.enc.bits()), ("string", 24));
    assert!(
        m.skipped[0].contains("binary data of a negative size"),
        "{:?}",
        m.skipped
    );
}

/// Builds telemetry with a 32-bit fixed-size string X.
///
/// # Arguments
///
/// * `term` - Its TerminationChar element, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn fixed_string(term: &str) -> String {
    mission(
        &format!(
            r#"
                <ParameterTypeSet><StringParameterType name="T">
                  <StringDataEncoding><SizeInBits>
                    <Fixed><FixedValue>32</FixedValue></Fixed>{term}
                  </SizeInBits></StringDataEncoding>
                </StringParameterType></ParameterTypeSet>
                <ParameterSet><Parameter name="X" parameterTypeRef="T"/>
                </ParameterSet>
                <ContainerSet><SequenceContainer name="Status"><EntryList>
                  <ParameterRefEntry parameterRef="X"/>
                </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_fixed_string_without_a_terminator_is_its_whole_field() {
    // Green Book 4.3.2.2.5.5.4: "If no other elements are set, then this
    // is the specific size of the string."
    let m = compile(&fixed_string(""));
    let vt = field_vt(&m, 0);
    match &vt.enc {
        Encoding::String(e) => assert_eq!(
            (e.fixed_bits, e.terminator.clone(), e.size_tag_bits),
            (Some(32), None, None)
        ),
        e => panic!("{e:?} is not a string"),
    }
    assert_eq!(wire_cap(vt), 4);
    let m = compile(&fixed_string("<TerminationChar>00</TerminationChar>"));
    match &field_vt(&m, 0).enc {
        Encoding::String(e) => assert_eq!(e.terminator, Some(vec![0])),
        e => panic!("{e:?} is not a string"),
    }
    // A boolean's strings must then fill it.
    let term = "<TerminationChar>00</TerminationChar>";
    assert_invalid(
        &bool_string(r#"oneStringValue="on" zeroStringValue="of""#, 32)
            .replace(term, ""),
        "'on' does not fill its fixed size, which has no TerminationChar",
    );
    compile(
        &bool_string(r#"oneStringValue="onon" zeroStringValue="offf""#, 32)
            .replace(term, ""),
    );
}

// --- LookupAndLocationTests ---------------------------------------------

#[test]
fn count_from_a_lookup() {
    let text = array_mission(
        &dim(&fixed(0), &lookup(&[("1", 2), ("2", 5)], -1)),
        concat!(
            r#"<ParameterRefEntry parameterRef="N"/>"#,
            r#"<ParameterRefEntry parameterRef="Arr"/>"#
        ),
        "U8",
        "U16",
    );
    let m = compile(&text);
    let d = match &array(field_vt(&m, 1)).count {
        Count::Dyn(d) => d,
        c => panic!("{c:?} is not given by a value"),
    };
    let got: Vec<_> = d
        .lookup
        .as_ref()
        .expect("a lookup")
        .iter()
        .map(|(c, v)| (criterion(&c[0], &m).value.clone(), *v))
        .collect();
    assert_eq!(got, [(Some(int(1)), 2), (Some(int(2)), 5)]);
    // EndingIndex 5 is 6 elements
    assert_eq!((d.default, d.intercept, d.max), (-1, 1.0, 6));
}

#[test]
fn a_lookup_on_a_value_not_carried_is_not_yet_supported() {
    // N isn't in the packet: the Green Book reads its last recorded
    // value, which tcs-xtce doesn't keep yet (undefined 168).
    let text = array_mission(
        &dim(&fixed(0), &lookup(&[("1", 2), ("2", 5)], -1)),
        r#"<ParameterRefEntry parameterRef="Arr"/>"#,
        "U8",
        "U16",
    );
    for part in [
        "a DiscreteLookup tests parameter N (/Sat/N), which is not decoded \
         before it in this packet",
        "not yet supported",
        "the document is valid",
        "(undefined 168;",
    ] {
        assert_unsupported(&text, part);
    }
}

#[test]
fn location_from_a_value() {
    let loc = r#"<LocationInContainerInBits referenceLocation="previousEntry">"#
        .to_string()
        + r#"<DynamicValue><ParameterInstanceRef parameterRef="N"/>"#
        + r#"<LinearAdjustment slope="2"/></DynamicValue>"#
        + "</LocationInContainerInBits>";
    let text = array_mission(
        &dim(&fixed(0), &fixed(1)),
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + &format!(r#"<ParameterRefEntry parameterRef="Arr">{loc}"#)
            + "</ParameterRefEntry>"),
        "U8",
        "U16",
    );
    let m = compile(&text);
    let n = first(&m);
    match &n.items[1] {
        Item::Seek(s) => {
            match &s.offset {
                Count::Dyn(d) => assert_eq!(d.slope, 2.0),
                c => panic!("{c:?} is not given by a value"),
            }
            assert_eq!(s.max_offset(), 510);
        }
        it => panic!("{} is not a Seek", kind(it)),
    }
    assert_eq!(n.max_bytes, (8 + 510 + 32 + 7) / 8);
}

#[test]
fn location_needs_an_earlier_value() {
    let loc = "<LocationInContainerInBits><DiscreteLookupList \
               defaultValue=\"0\"><DiscreteLookup value=\"4\"><Comparison \
               parameterRef=\"N\" value=\"1\"/></DiscreteLookup>\
               </DiscreteLookupList></LocationInContainerInBits>";
    let text = array_mission(
        &dim(&fixed(0), &fixed(1)),
        &(format!(r#"<ParameterRefEntry parameterRef="Arr">{loc}"#)
            + "</ParameterRefEntry>"
            + r#"<ParameterRefEntry parameterRef="N"/>"#),
        "U8",
        "U16",
    );
    // The lookup's criterion refers forward (contradictory 79).
    assert_unsupported(&text, "/Sat/N, which the packet decodes after it");
    assert_unsupported(&text, "forward-condition:reject rejects it");
}

// --- MemberPathTests ----------------------------------------------------

/// Makes member steps of names.
fn names(steps: &[&str]) -> Vec<Step> {
    steps.iter().map(|s| Step::Name(s.to_string())).collect()
}

#[test]
fn member_path_split() {
    assert_eq!(
        member_path("P.a.b").unwrap(),
        ("P".to_string(), names(&["a", "b"]))
    );
    assert_eq!(
        member_path("../Sys/P.a").unwrap(),
        ("../Sys/P".to_string(), names(&["a"]))
    );
    assert_eq!(member_path("../P").unwrap(), ("../P".to_string(), vec![]));
}

/// Builds an entry of N, included when a reference is 1.
fn n_when_one(ref_: &str) -> String {
    r#"<ParameterRefEntry parameterRef="N"><IncludeCondition>"#.to_string()
        + &format!(r#"<Comparison parameterRef="{ref_}" value="1"/>"#)
        + "</IncludeCondition></ParameterRefEntry>"
}

#[test]
fn criterion_on_a_nested_member() {
    let text = aggregate_mission(
        &(aggregate("A", &[("Inner", "C")])
            + &aggregate("C", &[("N", "U8"), ("M", "U8")])),
        &(r#"<ParameterRefEntry parameterRef="Agg"/>"#.to_string()
            + &n_when_one("Agg.Inner.M")),
    );
    let m = compile(&text);
    let crit = cond_criterion(&m, 1);
    assert_eq!(
        crit.path,
        [
            PathStep::Field("inner".to_string()),
            PathStep::Field("m".to_string())
        ]
    );
    assert_eq!(crit.vtype(&m.recs).key, "/Sat/U8");
    assert_eq!(crit.text, "/Sat/Agg.Inner.M == 1");
}

#[test]
fn member_paths_rejected() {
    for (ref_, why) in [
        (
            "Agg.Nope",
            "it names member 'Nope' of aggregate type /Sat/A, which has no \
             member of that name",
        ),
        ("Agg.N.x", "it names member 'x' of int type /Sat/U8, which"),
        ("Nn.x", "it names member 'x' of int type /Sat/U8, which"),
    ] {
        let text = two_character_n(&aggregate_mission(
            &aggregate("A", &[("N", "U8")]),
            &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
                + r#"<ParameterRefEntry parameterRef="Agg"/>"#
                + &n_when_one(ref_)),
        ));
        // No validation rule requires a member a reference names to
        // exist: unsupported, not an issue.
        assert_unsupported(&text, why);
    }
}

// --- BooleanExpressionTests ---------------------------------------------

/// Builds a BooleanExpression of a condition tree.
fn expression(inner: &str) -> String {
    format!("<BooleanExpression>{inner}</BooleanExpression>")
}

#[test]
fn boolean_expression_tree() {
    let be = expression(
        &(format!("<ORedConditions>{}", check("A", "<", "B"))
            + "<ANDedConditions>"
            + &check("A", "==", "=0")
            + &check("B", "==", "=0")
            + "</ANDedConditions></ORedConditions>"),
    );
    let m = compile(&gate_mission(&be));
    let n = first(&m);
    assert_eq!(n.criteria.len(), 1);
    let t = match &n.criteria[0] {
        Term::AnyOf(t) => t.get(&m.recs),
        _ => panic!("not an AnyOf"),
    };
    assert_eq!(t.text, "(/Sat/A < /Sat/B or (/Sat/A == 0 and /Sat/B == 0))");
    let other = criterion(&t.terms[0], &m).other.expect("another value");
    assert_eq!(other.get(&m.recs).name, "B");
    // Only plain comparisons fix a field's value.
    assert!(n.fixed.0.is_empty());
}

#[test]
fn boolean_expression_rejected() {
    // An integer against a float is refused by default, and by
    // compare-kinds:same-kind, which the tcsxtce-0 pins give, as tcs-xtce
    // 0 refused it; only compare-kinds:numeric reads it (undefined 79).
    let text = gate_mission(&expression(&check("A", "==", "X")));
    for flags in ["compare-kinds:reject", "compare-kinds:same-kind"] {
        let got = resolved(&text, flags).unwrap_err();
        assert!(
            got.contains("comparison of int /Sat/A and float /Sat/X"),
            "{got}"
        );
        assert!(got.contains(&format!("{flags} rejects it")), "{got}");
    }
    assert!(resolved(&text, "all:tcsxtce-0").is_err());
    assert_eq!(resolved(&text, "compare-kinds:numeric"), Ok(()));
}

#[test]
fn boolean_expression_mixed_signs() {
    let m = compile(&gate_mission(&expression(&check("A", "<", "S"))));
    let n = first(&m);
    assert_eq!(n.criteria.len(), 1);
    let t = criterion(&n.criteria[0], &m);
    assert!(!t.target.as_ref().unwrap().signed());
    assert!(t.other_target.as_ref().unwrap().signed());
}

// --- DerivedSizeTests ---------------------------------------------------
// Which counts and sizes encoding computes, leaving them out of the
// generated struct.

/// Compiles array_mission with Arr counted by N and gives the mission.
///
/// # Arguments
///
/// * `entries` - The XML of the container's entries.
///
/// # Returns
///
/// The mission.
fn counted(entries: &str) -> Mission {
    let dims = dim(&fixed(0), &dynamic_with("N", "1", "-1"));
    compile(&array_mission(&dims, entries, "U8", "U16"))
}

/// Gives the names of the values encoding computes in a node.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `n` - The node.
///
/// # Returns
///
/// The names, in the order computed.
fn derived_names<'r>(m: &'r Mission, n: &Node) -> Vec<&'r str> {
    n.derived
        .0
        .iter()
        .map(|(lc, _)| lc.get(&m.recs).name.as_str())
        .collect()
}

#[test]
fn count_only_used_for_a_count_is_computed() {
    let m = counted(COUNT_THEN_ARRAY);
    let n = first(&m);
    assert_eq!(field_names(n), ["arr"]);
    assert_eq!(n.derived.0.len(), 1);
    let (lc, (consumer, _)) = &n.derived.0[0];
    assert_eq!(
        (
            lc.get(&m.recs).name.as_str(),
            consumer.get(&m.recs).name.as_str()
        ),
        ("N", "Arr")
    );
}

#[test]
fn count_that_is_also_read_is_computed() {
    // A location and an include condition read the computed value.
    let located = r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + r#"<ArrayParameterRefEntry parameterRef="Arr">"#
        + r#"<LocationInContainerInBits referenceLocation="previousEntry">"#
        + &dynamic("N")
        + "</LocationInContainerInBits></ArrayParameterRefEntry>";
    let read = COUNT_THEN_ARRAY.to_string()
        + r#"<ParameterRefEntry parameterRef="F"><IncludeCondition>"#
        + r#"<Comparison parameterRef="N" value="2" "#
        + r#"comparisonOperator="&gt;="/></IncludeCondition>"#
        + "</ParameterRefEntry>";
    for entries in [located, read] {
        let m = counted(&entries);
        let n = first(&m);
        assert_eq!(derived_names(&m, n), ["N"], "{entries}");
        assert_eq!(field_names(n)[0], "arr", "{entries}");
    }
}

#[test]
fn count_of_a_value_that_may_be_absent_stays_a_field() {
    let conditional = r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + r#"<ArrayParameterRefEntry parameterRef="Arr">"#
        + r#"<IncludeCondition><Comparison parameterRef="N" "#
        + r#"value="0" comparisonOperator="!="/></IncludeCondition>"#
        + "</ArrayParameterRefEntry>";
    let m = counted(&conditional);
    let n = first(&m);
    assert!(n.derived.0.is_empty());
    assert_eq!(field_names(n), ["n", "arr"]);
}

// --- ElementTests -------------------------------------------------------

/// Builds Arr of type A, then F included when `ref_` is 1.
///
/// # Arguments
///
/// * `dims` - The XML inside A's DimensionList.
/// * `ref_` - The parameter the IncludeCondition compares.
///
/// # Returns
///
/// The XTCE document.
fn condition(dims: &str, ref_: &str) -> String {
    array_mission(
        dims,
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + r#"<ParameterRefEntry parameterRef="Arr"/>"#
            + r#"<ParameterRefEntry parameterRef="F"><IncludeCondition>"#
            + &format!(r#"<Comparison parameterRef="{ref_}" value="1"/>"#)
            + "</IncludeCondition></ParameterRefEntry>"),
        "U8",
        "U16",
    )
}

#[test]
fn element_path_split() {
    assert_eq!(
        member_path("P[1].a[0]").unwrap(),
        (
            "P".to_string(),
            vec![Step::Index(1), Step::Name("a".to_string()), Step::Index(0)]
        )
    );
    assert!(matches!(member_path("P[x]"), Err(Error::Invalid(_))));
}

#[test]
fn criterion_on_an_element() {
    let m = compile(&condition(&dim(&fixed(0), &fixed(2)), "Arr[2]"));
    let crit = cond_criterion(&m, 2);
    assert_eq!(crit.path, [index(2, Some(3))]);
    assert_eq!(crit.text, "/Sat/Arr[2] == 1");
}

#[test]
fn element_of_a_two_dimensional_array() {
    // Rows 1..2 of 3 elements: Arr[2][1] is the 5th.
    let dims = dim(&fixed(1), &fixed(2)) + &dim(&fixed(0), &fixed(2));
    let m = compile(&condition(&dims, "Arr[2][1]"));
    let crit = cond_criterion(&m, 2);
    assert_eq!(crit.path, [index(4, Some(6))]);
    assert_eq!(crit.text, "/Sat/Arr[2][1] == 1");
}

#[test]
fn element_of_an_array_whose_count_varies() {
    // Whether the element is there is checked when the packet is decoded
    // or encoded, so its Index has no count.
    let m = compile(&condition(&dim(&fixed(0), &dynamic("N")), "Arr[2]"));
    assert_eq!(cond_criterion(&m, 2).path, [index(2, None)]);
    // Rows 1..N of 3 elements: Arr[2][1] is the 5th.
    let dims = dim(&fixed(1), &dynamic("N")) + &dim(&fixed(0), &fixed(2));
    let m = compile(&condition(&dims, "Arr[2][1]"));
    assert_eq!(cond_criterion(&m, 2).path, [index(4, None)]);
    // Two rows of N: Arr[1][2] is element 2 + N, there when N >= 3.
    let dims = dim(&fixed(0), &fixed(1)) + &dim(&fixed(0), &dynamic("N"));
    let m = compile(&condition(&dims, "Arr[1][2]"));
    assert_eq!(cond_criterion(&m, 2).path, [index_with(2, None, 1, 2, 3)]);
}

#[test]
fn array_subset() {
    // Elements 1..3 of 0..4 in the entry, then 2 of them in another.
    let entries = r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + r#"<ArrayParameterRefEntry parameterRef="Arr">"#
        + &format!(
            "<DimensionList>{}</DimensionList>",
            dim(&fixed(1), &fixed(3))
        )
        + "</ArrayParameterRefEntry>";
    let whole = dim(&fixed(0), &fixed(4));
    let m = compile(&array_mission(&whole, &entries, "U8", "U16"));
    let e = array(field_vt(&m, 1));
    assert!(matches!(e.count, Count::Int(3)), "{:?}", e.count);
    assert_eq!(
        (e.starts.as_slice(), e.shape.as_slice()),
        (&[1][..], &[3][..])
    );
    assert_eq!(first(&m).max_bytes, 1 + 3 * 2);
    let dynamic_end = entries.replace(&fixed(3), &dynamic("N"));
    let m = compile(&array_mission(&whole, &dynamic_end, "U8", "U16"));
    let e = array(field_vt(&m, 0));
    match &e.count {
        Count::Dyn(d) => assert_eq!(d.max, 255),
        c => panic!("{c:?} is not given by a value"),
    }
    assert!(e.shape.is_empty(), "{:?}", e.shape);
}

#[test]
fn array_subset_rejected() {
    let two = dim(&fixed(0), &fixed(1)).repeat(2);
    // A subset outside the array's indexes is valid, as no appinfo
    // forbids it, and unsupported; a count of dimensions other than the
    // type's is invalid.
    for (type_dims, subset, why, issue) in [
        (
            dim(&fixed(0), &fixed(4)),
            dim(&fixed(2), &fixed(5)),
            "subset of Arr ends after its last index, 4",
            false,
        ),
        (
            dim(&fixed(1), &fixed(4)),
            dim(&fixed(0), &fixed(2)),
            "subset of Arr starts before its first index, 1",
            false,
        ),
        (
            dim(&fixed(0), &fixed(4)),
            two,
            "2 dimensions for 1-dimensional Arr",
            true,
        ),
    ] {
        let entries = r#"<ArrayParameterRefEntry parameterRef="Arr">"#
            .to_string()
            + &format!("<DimensionList>{subset}</DimensionList>")
            + "</ArrayParameterRefEntry>";
        let text = array_mission(&type_dims, &entries, "U8", "U16");
        if issue {
            assert_invalid(&text, why);
        } else {
            assert_unsupported(&text, why);
        }
    }
}

#[test]
fn elements_rejected() {
    let one = dim(&fixed(0), &fixed(1));
    // An index outside the array's indexes is valid, as no appinfo
    // forbids it, and unsupported; the rest are invalid.
    for (dims, ref_, why, issue) in [
        (
            dim(&fixed(0), &fixed(2)),
            "Arr[3]",
            "index 3 is outside the array's indexes, 0 to 2",
            false,
        ),
        (
            dim(&fixed(1), &dynamic("N")),
            "Arr[0]",
            "index 0 is before 1, the array's first index",
            false,
        ),
        (
            one.repeat(2),
            "Arr[0]",
            "1 indexes for a 2-dimensional array",
            true,
        ),
        (
            dim(&fixed(1), &fixed(2)),
            "Arr[0]",
            "index 0 is outside the array's indexes, 1 to 2",
            false,
        ),
        (
            one.clone(),
            "Nn[0]",
            "int type /Sat/U8 is not an array",
            true,
        ),
        // An index with no ']', such as Arr[0, is refused as the document
        // is read: tests/path_short_name.rs.
    ] {
        let text = two_character_n(&condition(&dims, ref_));
        if issue {
            assert_invalid(&text, why);
        } else {
            assert_unsupported(&text, why);
        }
    }
}

/// Renames parameter N to Nn in a document, where its references are kept.
///
/// A reference with an index or a member after a one-character name, such
/// as N[0], is invalid in XTCE 1.3 (contradictory 89), so a test that
/// indexes N, to see it refused as no array, names it Nn.
///
/// # Arguments
///
/// * `text` - The document.
///
/// # Returns
///
/// The document with parameter N, and references to it, named Nn.
fn two_character_n(text: &str) -> String {
    text.replace(r#"<Parameter name="N""#, r#"<Parameter name="Nn""#)
        .replace(r#"parameterRef="N""#, r#"parameterRef="Nn""#)
}

/// Builds telemetry where Status repeats Derived, a container whose base
/// Base holds K and requires K to be 3.
///
/// # Arguments
///
/// * `base_enc` - XML put in Base before its entries, such as a
///                BinaryEncoding.
///
/// # Returns
///
/// The XTCE document.
fn derived_mission(base_enc: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="K" parameterTypeRef="U8"/>
          <Parameter name="V" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="Status"><EntryList>
            <ParameterRefEntry parameterRef="N"/>
            <ContainerRefEntry containerRef="Derived">{}</ContainerRefEntry>
          </EntryList></SequenceContainer>
          <SequenceContainer name="Base" abstract="true">{base_enc}
            <EntryList><ParameterRefEntry parameterRef="K"/></EntryList>
          </SequenceContainer>
          <SequenceContainer name="Derived" abstract="true">
            <EntryList><ParameterRefEntry parameterRef="V"/></EntryList>
            <BaseContainer containerRef="Base"><RestrictionCriteria>
              <Comparison parameterRef="K" value="3"/>
            </RestrictionCriteria></BaseContainer>
          </SequenceContainer>
        </ContainerSet>"#,
            repeat()
        ),
        "",
    )
}

#[test]
fn repeated_container_with_a_base() {
    // Each copy is its base's entries, then its own, and the base's
    // RestrictionCriteria is checked of each copy.
    let m = compile(&derived_mission(""));
    let a = agg(field_vt(&m, 0).elem());
    let idents: Vec<&str> =
        a.members.iter().map(|x| x.ident.as_str()).collect();
    assert_eq!(idents, ["k", "v"]);
    assert_eq!(a.checks.len(), 1);
    assert_eq!(a.checks[0].container, "/Sat/Derived");
    // A transform in a base transforms the base's own entries in each
    // copy, as it does in a packet.
    let xf = "<BinaryEncoding><SizeInBits><FixedValue>8</FixedValue>\
              </SizeInBits><FromBinaryTransformAlgorithm name=\"F\"/>\
              <ToBinaryTransformAlgorithm name=\"T\"/></BinaryEncoding>";
    // The transformed base's entries are a member of their own, as the
    // entries of a transformed container are in a packet.
    let m = compile(&derived_mission(xf));
    let a = agg(field_vt(&m, 0).elem());
    let idents: Vec<&str> =
        a.members.iter().map(|x| x.ident.as_str()).collect();
    assert_eq!(idents, ["base", "v"]);
}

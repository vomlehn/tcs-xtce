//! Checks how the parser lays out packet length fields, parameter
//! segments, least significant bit first fields, indirect parameter
//! references and earlier instances of a value. Ported from the
//! LengthTests, SegmentTests, LsbFirstTests, IndirectTests,
//! NamedIndirectTests and InstanceTests of the Python parser's
//! `python/tests/compiler/test_compile.py`.

mod xtce;

use tcsxtce_parse::dump::Shared;
use tcsxtce_parse::model::{
    Cond, Count, Encoding, Item, Local, Mission, Require, Segment, TailPad,
    Term, Value,
};
use tcsxtce_parse::resolve::Resolutions;
use xtce::{
    assert_default_rejects, assert_invalid, assert_refused_as,
    assert_unsupported, command, compile, compile_with, dynamic, field_names,
    first, fixed, local_names, mission, param_refs, resolved, texts,
    try_compile_with, unsupported, Options,
};

/// Gives the name of a value.
///
/// # Arguments
///
/// * `lc` - The value.
/// * `m`  - The mission.
///
/// # Returns
///
/// Its XTCE name.
fn name(lc: Shared<Local>, m: &Mission) -> &str {
    &lc.get(&m.recs).name
}

/// Lists the conditional blocks among some items.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// The Conds, in order.
fn conds(items: &[Item]) -> Vec<&Cond> {
    items
        .iter()
        .filter_map(|it| match it {
            Item::Cond(c) => Some(c),
            _ => None,
        })
        .collect()
}

/// Gives the first Require among some items.
///
/// # Arguments
///
/// * `items` - The items.
///
/// # Returns
///
/// It.
///
/// # Panics
///
/// If there is none.
fn require(items: &[Item]) -> &Require {
    items
        .iter()
        .find_map(|it| match it {
            Item::Require(r) => Some(r),
            _ => None,
        })
        .expect("a Require")
}

/// Gives the value an item holds.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// It.
///
/// # Panics
///
/// If the item is not a Value.
fn value(it: &Item) -> &Value {
    match it {
        Item::Value(v) => v,
        _ => panic!("not a Value: {it:?}"),
    }
}

/// Gives the terms of an AllOf or AnyOf.
///
/// # Arguments
///
/// * `t` - The term.
/// * `m` - The mission.
///
/// # Returns
///
/// Its terms.
///
/// # Panics
///
/// If it is neither.
fn sub_terms<'m>(t: &Term, m: &'m Mission) -> &'m [Term] {
    match t {
        Term::AllOf(a) => &a.get(&m.recs).terms,
        Term::AnyOf(a) => &a.get(&m.recs).terms,
        _ => panic!("not AllOf or AnyOf: {t:?}"),
    }
}

// --- SegmentTests -------------------------------------------------------

/// Builds telemetry for segment tests: a 16-bit W, a binary V whose size
/// W gives, and a container P.
///
/// # Arguments
///
/// * `entries` - The XML of P's entries.
///
/// # Returns
///
/// The XTCE document.
fn segment_mission(entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U16" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          <BinaryParameterType name="T"><BinaryDataEncoding><SizeInBits>
          <DynamicValue><ParameterInstanceRef parameterRef="W"/>
          </DynamicValue></SizeInBits></BinaryDataEncoding>
          </BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="W" parameterTypeRef="U16"/>
          <Parameter name="V" parameterTypeRef="T"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Builds a ParameterSegmentRefEntry.
///
/// # Arguments
///
/// * `name`   - The parameter's name.
/// * `bits`   - The segment's size in bits.
/// * `order`  - The segment's order; nothing for none.
/// * `repeat` - XML to put in the entry after its location, such as a
///              RepeatEntry.
/// * `end`    - The segment's offset in bits from the container's end;
///              nothing to leave it unlocated.
///
/// # Returns
///
/// The entry's XML.
fn seg(name: &str, bits: i64, order: &str, repeat: &str, end: &str) -> String {
    let order = if order.is_empty() {
        String::new()
    } else {
        format!(r#" order="{order}""#)
    };
    let loc = if end.is_empty() {
        String::new()
    } else {
        format!(
            r#"<LocationInContainerInBits
            referenceLocation="containerEnd">{}</LocationInContainerInBits>"#,
            fixed(end.parse().expect("a number of bits"))
        )
    };
    format!(
        r#"<ParameterSegmentRefEntry parameterRef="{name}"
        sizeInBits="{bits}"{order}>{loc}{repeat}</ParameterSegmentRefEntry>"#
    )
}

/// Builds a RepeatEntry.
///
/// # Arguments
///
/// * `count`  - The XML inside its Count.
/// * `offset` - The XML inside its Offset; nothing for none.
///
/// # Returns
///
/// Its XML.
fn repeat(count: &str, offset: &str) -> String {
    let offset = if offset.is_empty() {
        String::new()
    } else {
        format!("<Offset>{offset}</Offset>")
    };
    format!("<RepeatEntry><Count>{count}</Count>{offset}</RepeatEntry>")
}

/// Gives the segment an item holds.
///
/// # Arguments
///
/// * `it` - The item.
/// * `m`  - The mission.
///
/// # Returns
///
/// It.
///
/// # Panics
///
/// If the item is not a Segment.
fn segment<'m>(it: &Item, m: &'m Mission) -> &'m Segment {
    match it {
        Item::Segment(s) => s.get(&m.recs),
        _ => panic!("not a Segment: {it:?}"),
    }
}

/// Gives the bits of a padding item.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// Its bits.
///
/// # Panics
///
/// If the item is neither a Pad nor a TailPad of a fixed size.
fn pad_bits(it: &Item) -> i64 {
    match it {
        Item::Pad(p) => p.bits,
        Item::TailPad(TailPad {
            bits: Count::Int(n),
        }) => *n,
        _ => panic!("not padding: {it:?}"),
    }
}

/// Gives the bits a Seek goes back.
///
/// # Arguments
///
/// * `it` - The item.
///
/// # Returns
///
/// Its back.
///
/// # Panics
///
/// If the item is neither a Seek nor a TailSeek.
fn seek_back(it: &Item) -> i64 {
    match it {
        Item::Seek(s) => s.back,
        Item::TailSeek(s) => s.back,
        _ => panic!("not a Seek: {it:?}"),
    }
}

#[test]
fn segments_assembled() {
    let m = compile(&segment_mission(
        &(seg("W", 4, "", "", "") + &seg("W", 12, "", "", "")),
    ));
    let [a, b, v] = &first(&m).items[..] else {
        panic!("not three items: {:?}", first(&m).items);
    };
    let (a, b, v) = (segment(a, &m), segment(b, &m), value(v));
    assert_eq!((a.bits, a.shift, a.first), (4, 12, true));
    assert_eq!((b.bits, b.shift, b.first), (12, 0, false));
    assert_eq!(v.assembled, 16);
    assert_eq!(v.local, a.local);
}

#[test]
fn segment_order() {
    let m = compile(&segment_mission(
        &(seg("W", 4, "2", "", "") + &seg("W", 12, "1", "", "")),
    ));
    let items = &first(&m).items;
    let (a, b) = (segment(&items[0], &m), segment(&items[1], &m));
    assert_eq!((a.shift, b.shift), (0, 4));
    assert!(a.first);
}

#[test]
fn segments_have_no_order_option() {
    // The first part of the value comes first, as the schema's segment
    // entries say (contradictory 20), with no option for the other end,
    // and this version's defaults take the segments.
    let m = compile_with(
        &[&segment_mission(
            &(seg("W", 4, "", "", "") + &seg("W", 12, "", "", "")),
        )],
        &Options::current(""),
    );
    let items = &first(&m).items;
    let (a, b) = (segment(&items[0], &m), segment(&items[1], &m));
    assert_eq!((a.shift, b.shift), (12, 0));
    let e = Resolutions::parse(["segment-order:lsb-first"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'segment-order'"), "{e}");
}

#[test]
fn segment_order_below_1_is_invalid() {
    // The schema makes order a PositiveLongType, at least 1, though its
    // annotations call the first segment order="0" (contradictory 20).
    for low in ["0", "-1"] {
        let doc = segment_mission(
            &(seg("W", 4, low, "", "") + &seg("W", 12, "1", "", "")),
        );
        assert_invalid(
            &doc,
            // The check against the schema refuses it, first.
            &format!(
                "attribute order of <ParameterSegmentRefEntry> is {low}, \
                 less than 1"
            ),
        );
    }
}

#[test]
fn segment_raw() {
    // Half of W, and a segment of a value that varies in size.
    let m = compile(&segment_mission(&format!(
        r#"<ParameterRefEntry parameterRef="W"/>{}{}"#,
        seg("W", 8, "", "", ""),
        seg("V", 8, "", "", "")
    )));
    let n = first(&m);
    assert_eq!(local_names(&m, n), ["W", "WSegment0", "VSegment0"]);
    assert_eq!(n.fields[1].1.get(&m.recs).vt().enc.bits(), 8);
}

/// Lists the shifts of segments and gives the value they assemble.
///
/// # Arguments
///
/// * `items` - Segments, then their value.
/// * `m`     - The mission.
///
/// # Returns
///
/// The segments' shifts and the value's assembled bits.
fn shifts(items: &[Item], m: &Mission) -> (Vec<i64>, i64) {
    let (v, segs) = items.split_last().expect("items");
    let s = segs.iter().map(|s| segment(s, m).shift).collect();
    (s, value(v).assembled)
}

#[test]
fn segments_repeated_fixed() {
    // Four 4-bit segments in a row are W's 16 bits.
    let m = compile(&segment_mission(&seg(
        "W",
        4,
        "",
        &repeat(&fixed(4), ""),
        "",
    )));
    assert_eq!(shifts(&first(&m).items, &m), (vec![12, 8, 4, 0], 16));
}

#[test]
fn segments_repeated_with_an_order() {
    // Two 4-bit segments with order 3 are W's parts 3 and 4, after the
    // 8-bit part 1 that follows them.
    let m = compile(&segment_mission(
        &(seg("W", 4, "3", &repeat(&fixed(2), ""), "")
            + &seg("W", 8, "1", "", "")),
    ));
    assert_eq!(shifts(&first(&m).items, &m), (vec![4, 0, 8], 16));
}

#[test]
fn segment_repeat_order_reads_repeats_with_an_order_as_asked() {
    // XTCE doesn't say which parts the repeats of an entry with an order
    // are (undefined 87). Two 4-bit segments with order 1, then an 8-bit
    // one with order 2: under same, parts 1, 1 and 2; under count-up the
    // repeats are parts 1 and 2, and part 2 is given twice.
    let text = segment_mission(
        &(seg("W", 4, "1", &repeat(&fixed(2), ""), "")
            + &seg("W", 8, "2", "", "")),
    );
    let got = resolved(&text, "segment-repeat-order:reject").unwrap_err();
    assert!(
        got.contains(r#"W with order="1" is repeated 2 times"#),
        "{got}"
    );
    assert!(got.contains("(undefined 87)"), "{got}");
    assert!(got.contains("other resolutions, count-up, same"), "{got}");
    // The orders count-up gives are 3, 4 and 1 here, those same gives
    // 3, 3 and 1: both read W the same.
    let both = segment_mission(
        &(seg("W", 4, "3", &repeat(&fixed(2), ""), "")
            + &seg("W", 8, "1", "", "")),
    );
    assert_default_rejects(&both, "segment-repeat-order");
    let m = compile_with(
        &[&both],
        &Options::resolving("segment-repeat-order:same"),
    );
    assert_eq!(shifts(&first(&m).items, &m), (vec![4, 0, 8], 16));
    let m = compile_with(
        &[&text],
        &Options::resolving("segment-repeat-order:same"),
    );
    assert_eq!(shifts(&first(&m).items, &m), (vec![12, 8, 0], 16));
    let got = try_compile_with(
        &[&text],
        &Options::resolving("segment-repeat-order:count-up"),
    )
    .unwrap_err()
    .to_string();
    assert!(got.contains("whose order is missing or repeated"), "{got}");
    // The readings agree on one repeat, a repeat without an order, and
    // a raw segment, which reject therefore takes.
    for entries in [
        seg("W", 4, "", &repeat(&fixed(4), ""), ""),
        seg("W", 8, "1", &repeat(&fixed(2), &fixed(1)), ""),
        seg("W", 16, "1", &repeat(&fixed(1), ""), ""),
    ] {
        let doc = segment_mission(&entries);
        assert_eq!(
            resolved(&doc, "segment-repeat-order:reject"),
            Ok(()),
            "{entries}"
        );
    }
}

#[test]
fn segments_repeated_raw() {
    // A count from W of segments of V, whose size varies, or an Offset
    // between the repeats of an entry with an order, leaves a list of raw
    // segments.
    for entries in [
        format!(
            r#"<ParameterRefEntry parameterRef="W"/>{}"#,
            seg("V", 8, "", &repeat(&dynamic("W"), ""), "")
        ),
        seg("W", 8, "1", &repeat(&fixed(2), &fixed(1)), ""),
    ] {
        let m = compile(&segment_mission(&entries));
        let n = first(&m);
        let vt = n.fields.last().expect("a field").1.get(&m.recs).vt();
        assert_eq!(
            (vt.kind.as_str(), vt.elem().enc.bits()),
            ("array", 8),
            "{entries}"
        );
    }
}

#[test]
fn segments_repeated_with_an_offset_make_up_the_value() {
    // A repeated entry's copies, without an order, are successive
    // segments of W in packet order (XTCE 1.3 schema, line 631:
    // "parameter segments happen sequentially in time"); the Offset's 4
    // bits between them aren't W's.
    let m = compile(&segment_mission(&seg(
        "W",
        8,
        "",
        &repeat(&fixed(2), &fixed(4)),
        "",
    )));
    let [a, gap, b, v] = &first(&m).items[..] else {
        panic!("not four items: {:?}", first(&m).items);
    };
    let (a, b) = (segment(a, &m), segment(b, &m));
    assert_eq!((a.shift, b.shift, value(v).assembled), (8, 0, 16));
    assert_eq!(pad_bits(gap), 4);
}

/// Builds a mission whose container P holds an 8-bit G and then the
/// given entries, which may compare G in their IncludeConditions, with a
/// 16-bit W to split into segments.
///
/// # Arguments
///
/// * `entries` - The XML of P's entries after G.
///
/// # Returns
///
/// The XTCE document.
fn guarded_mission(entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="U16" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="G" parameterTypeRef="U8"/>
          <Parameter name="W" parameterTypeRef="U16"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="G"/>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// The IncludeCondition that G is 1.
const IF_G: &str = r#"<IncludeCondition><Comparison parameterRef="G"
    value="1"/></IncludeCondition>"#;

#[test]
fn segments_under_one_condition_make_up_the_value() {
    // The copies of one entry under an IncludeCondition hold all of W:
    // W is put together under the condition. So is W held whole by one
    // segment under a condition, or by copies with an Offset.
    for (entries, shifts, pad) in [
        (
            seg("W", 8, "", &(repeat(&fixed(2), "") + IF_G), ""),
            vec![8, 0],
            0,
        ),
        (seg("W", 16, "", IF_G, ""), vec![0], 0),
        (
            seg("W", 8, "", &(repeat(&fixed(2), &fixed(4)) + IF_G), ""),
            vec![8, 0],
            4,
        ),
    ] {
        let m = compile(&guarded_mission(&entries));
        let [_, Item::Cond(c)] = &first(&m).items[..] else {
            panic!("not G and a Cond: {:?}", first(&m).items);
        };
        let (v, segs) = c.items.split_last().expect("items");
        let got: Vec<i64> = segs
            .iter()
            .filter(|it| !matches!(it, Item::Pad(_)))
            .map(|s| segment(s, &m).shift)
            .collect();
        assert_eq!((got, value(v).assembled), (shifts, 16), "{entries}");
        let gaps: Vec<i64> = segs
            .iter()
            .filter(|it| matches!(it, Item::Pad(_)))
            .map(pad_bits)
            .collect();
        let want = if pad > 0 { vec![pad] } else { Vec::new() };
        assert_eq!(gaps, want, "{entries}");
    }
}

#[test]
fn segments_under_a_condition_of_part_of_a_value_stay_raw() {
    // One 8-bit segment of W under a condition, and another without one:
    // neither holds all of W, so each is a field of its own, as before.
    let entries = seg("W", 8, "", IF_G, "") + &seg("W", 8, "", "", "");
    let m = compile_with(&[&guarded_mission(&entries)], &Options::default());
    assert_eq!(local_names(&m, first(&m)), ["G", "WSegment0", "WSegment1"]);
}

#[test]
fn segments_repeated_as_a_value_says_are_refused() {
    // Copies a value counts, or a value spaces, are successive segments
    // of W too, which tcs-xtce doesn't yet put together; until it does,
    // it refuses them rather than give W no value.
    for (rep, what) in [
        (repeat(&dynamic("G"), ""), "as many times as a value says"),
        (
            repeat(&fixed(2), &dynamic("G")),
            "as far apart as a value says",
        ),
    ] {
        let entries = seg("W", 8, "", &rep, "");
        assert_unsupported(
            &guarded_mission(&entries),
            &format!(
                "segments of /Sat/W repeated {what}: XTCE makes the repeats \
                 successive segments of its 16-bit value"
            ),
        );
    }
}

#[test]
fn segments_repeated_from_end() {
    // Four 4-bit segments a byte before the end, and two 8-bit ones 4 bits
    // apart at the end: their bits and the gaps between them.
    let m = compile(&segment_mission(&seg(
        "W",
        4,
        "",
        &repeat(&fixed(4), ""),
        "8",
    )));
    let items = &first(&m).items;
    let n = items.len();
    assert_eq!(
        (seek_back(&items[0]), n - 3, value(&items[n - 2]).assembled),
        (24, 4, 16)
    );
    assert_eq!(pad_bits(&items[n - 1]), 8);
    for s in &items[1..n - 2] {
        segment(s, &m);
    }
    let m = compile(&segment_mission(&seg(
        "W",
        8,
        "",
        &repeat(&fixed(2), &fixed(4)),
        "0",
    )));
    let [seek, a, gap, b, v, pad] = &first(&m).items[..] else {
        panic!("not six items: {:?}", first(&m).items);
    };
    let (a, b) = (segment(a, &m), segment(b, &m));
    assert_eq!((a.shift, b.shift, value(v).assembled), (8, 0, 16));
    assert_eq!((seek_back(seek), pad_bits(gap), pad_bits(pad)), (20, 4, 0));
}

#[test]
fn segments_repeated_from_end_by_a_count() {
    // W 8-bit segments of V, whose size varies, at the end: no bits are
    // known, and W's value counts the rest.
    let m = compile(&segment_mission(&format!(
        r#"<ParameterRefEntry parameterRef="W"/>{}"#,
        seg("V", 8, "", &repeat(&dynamic("W"), ""), "0")
    )));
    let items = &first(&m).items;
    let [.., seek, v, pad] = &items[..] else {
        panic!("too few items: {items:?}");
    };
    let Item::TailSeek(seek) = seek else {
        panic!("not a TailSeek: {seek:?}");
    };
    let span = seek.spans.first().expect("a span");
    assert_eq!((seek.back, span.each, pad_bits(pad)), (0, 8, 0));
    assert!(matches!(span.gap, Count::Int(0)), "{:?}", span.gap);
    let Count::Dyn(count) = &span.count else {
        panic!("not a count that varies: {:?}", span.count);
    };
    assert_eq!(name(count.local.expect("bound"), &m), "W");
    let vt = value(v).local.get(&m.recs).vt();
    let Encoding::Array(a) = &vt.enc else {
        panic!("not an array: {:?}", vt.enc);
    };
    // The same count: Python's `is`.
    assert_eq!(format!("{:?}", a.count), format!("{:?}", span.count));
}

#[test]
fn segments_rejected() {
    let cases = [
        (
            seg("W", 4, "1", &repeat(&fixed(2), ""), "")
                + &seg("W", 8, "2", "", ""),
            "segments of /Sat/W whose order is missing or repeated",
        ),
        (
            seg("W", 8, "", &repeat(&fixed(0), ""), ""),
            "RepeatEntry Count 0 is not positive",
        ),
        (
            seg("W", 8, "1", "", "") + &seg("W", 8, "1", "", ""),
            "segments of /Sat/W whose order is missing or repeated",
        ),
        (
            seg("W", 8, "", "", "") + &seg("W", 12, "", "", ""),
            "the segments of /Sat/W have 20 bits, and its encoding 16",
        ),
    ];
    for (entries, why) in cases {
        assert_refused_as(&segment_mission(&entries), why, true);
    }
}

/// Builds a mission whose packet `P` and command `Cmd` each hold a
/// ContainerSegmentRefEntry of the container `C`.
///
/// # Arguments
///
/// * `c_entries` - The XML of C's entries.
/// * `c_size`    - The XML of C's BinaryEncoding's SizeInBits; nothing for
///                 no BinaryEncoding.
/// * `p_bits`    - The sizeInBits of P's segment.
/// * `cmd_bits`  - The sizeInBits of Cmd's segment.
///
/// # Returns
///
/// The XTCE document.
fn container_segment_mission(
    c_entries: &str,
    c_size: &str,
    p_bits: i64,
    cmd_bits: i64,
) -> String {
    let be = if c_size.is_empty() {
        String::new()
    } else {
        format!(
            "<BinaryEncoding><SizeInBits>{c_size}</SizeInBits>\
             </BinaryEncoding>"
        )
    };
    let seg = |bits: i64| {
        format!(
            r#"<ContainerSegmentRefEntry containerRef="/Sat/C"
            sizeInBits="{bits}"/>"#
        )
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U16" signed="false">
          <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
          <BinaryParameterType name="T"><BinaryDataEncoding><SizeInBits>
          <DynamicValue><ParameterInstanceRef parameterRef="W"/>
          </DynamicValue></SizeInBits></BinaryDataEncoding>
          </BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="W" parameterTypeRef="U16"/>
          <Parameter name="V" parameterTypeRef="T"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="C">{be}<EntryList>{c_entries}
          </EntryList></SequenceContainer>
          <SequenceContainer name="P"><EntryList>{}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#,
            seg(p_bits)
        ),
        &format!(
            "<MetaCommandSet>{}</MetaCommandSet>",
            command("Cmd", "", &seg(cmd_bits))
        ),
    )
}

#[test]
fn container_segment_larger_than_container() {
    // The Green Book (4.3.4.8.6): "If the referenced container's size
    // underflows the specified segment, an error or warning should be
    // produced", as for a parameter's segments (4.3.4.8.4).
    let w = r#"<ParameterRefEntry parameterRef="W"/>"#;
    let wv = format!(r#"{w}<ParameterRefEntry parameterRef="V"/>"#);
    let refused = |where_: &str, size: i64| {
        format!(
            "{where_}: a segment of container /Sat/C has 24 bits, but the \
             container has only {size}; give the ContainerSegmentRefEntry \
             a sizeInBits of at most {size}"
        )
    };
    assert_refused_as(
        &container_segment_mission(w, "", 24, 16),
        &refused("container /Sat/P", 16),
        true,
    );
    assert_refused_as(
        &container_segment_mission(w, "", 16, 24),
        &refused("meta-command /Sat/Cmd", 16),
        true,
    );
    // A BinaryEncoding's SizeInBits is the container's size.
    assert_refused_as(
        &container_segment_mission(w, &fixed(20), 24, 8),
        &refused("container /Sat/P", 20),
        true,
    );
    // Segments no larger than the container are accepted.
    compile(&container_segment_mission(w, "", 16, 8));
    compile(&container_segment_mission(w, &fixed(32), 24, 32));
    // Those of a container whose size is known only when it is decoded
    // are refused, as which of its bits each holds isn't known.
    assert_unsupported(
        &container_segment_mission(&wv, "", 24, 24),
        "segments of container /Sat/C, whose size is known only when it \
         is decoded",
    );
}

#[test]
fn wide_segment_not_whole_bytes() {
    // A segment over 64 bits is binary data of its very bits,
    // right-aligned when they aren't whole bytes.
    let m = compile(&segment_mission(&seg("V", 70, "", "", "")));
    let [v] = &first(&m).items[..] else {
        panic!("not one item: {:?}", first(&m).items);
    };
    let vt = value(v).local.get(&m.recs).vt();
    let Encoding::Binary(b) = &vt.enc else {
        panic!("not binary data: {:?}", vt.enc);
    };
    assert_eq!((b.bits, b.bytes()), (70, 9));
}

// --- LsbFirstTests ------------------------------------------------------

/// Builds telemetry with least significant bit first fields: a 4-bit N, a
/// byte B, an lsbFirst 2-byte string S and lsbFirst binary L whose size B
/// gives, in a container.
///
/// # Arguments
///
/// * `names` - The names of the values the container holds, in order.
///
/// # Returns
///
/// The XTCE document.
fn lsb_mission(names: &[&str]) -> String {
    let entries = param_refs(names.iter().copied());
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U4" signed="false">
          <IntegerDataEncoding sizeInBits="4"/></IntegerParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <StringParameterType name="ST">
          <StringDataEncoding bitOrder="leastSignificantBitFirst">
          <SizeInBits><Fixed><FixedValue>16</FixedValue></Fixed>
          </SizeInBits></StringDataEncoding></StringParameterType>
          <BinaryParameterType name="LT">
          <BinaryDataEncoding bitOrder="leastSignificantBitFirst">
          <SizeInBits><DynamicValue><ParameterInstanceRef parameterRef="B"/>
          </DynamicValue></SizeInBits></BinaryDataEncoding>
          </BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U4"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="S" parameterTypeRef="ST"/>
          <Parameter name="L" parameterTypeRef="LT"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{entries}</EntryList>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Says whether a field of a mission's first node is least significant
/// bit first.
///
/// # Arguments
///
/// * `m`     - The mission.
/// * `field` - The field's place.
///
/// # Returns
///
/// Whether its encoding is.
fn lsb(m: &Mission, field: usize) -> bool {
    match &first(m).fields[field].1.get(&m.recs).vt().enc {
        Encoding::Int(e) => e.lsb,
        Encoding::Float(e) => e.lsb,
        Encoding::String(e) => e.lsb,
        Encoding::Binary(e) => e.lsb,
        e => panic!("no bit order: {e:?}"),
    }
}

#[test]
fn lsb_first_aligned() {
    // Two 4-bit values realign S; variable-size L keeps whole bytes.
    let m = compile(&lsb_mission(&["N", "N", "S", "B", "L", "S"]));
    assert!(lsb(&m, 2));
}

#[test]
fn lsb_first_misaligned() {
    // Each byte is a group of 8 bits read least significant first,
    // wherever it starts.
    for names in [&["N", "S"][..], &["B", "N", "L"][..]] {
        let m = compile(&lsb_mission(names));
        assert!(lsb(&m, first(&m).fields.len() - 1), "{names:?}");
    }
}

// --- IndirectTests ------------------------------------------------------

/// Builds telemetry for IndirectParameterRefEntry tests: parameter A, an
/// integer I, an enumeration E, and a container whose
/// IndirectParameterRefEntry is chosen by `selector`.
///
/// # Arguments
///
/// * `selector` - The parameter that names the one after it.
/// * `labels`   - E's labels, separated by spaces, valued from 0.
///
/// # Returns
///
/// The XTCE document.
fn indirect_mission(selector: &str, labels: &str) -> String {
    let enums: String = labels
        .split_whitespace()
        .enumerate()
        .map(|(i, l)| format!(r#"<Enumeration value="{i}" label="{l}"/>"#))
        .collect();
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <EnumeratedParameterType name="ET">
          <IntegerDataEncoding sizeInBits="8"/>
          <EnumerationList>{enums}</EnumerationList>
          </EnumeratedParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="I" parameterTypeRef="U8"/>
          <Parameter name="E" parameterTypeRef="ET"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="I"/>
            <ParameterRefEntry parameterRef="E"/>
            <IndirectParameterRefEntry>
            <ParameterInstance parameterRef="{selector}"/>
            </IndirectParameterRefEntry>
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn indirect_choices() {
    let m = compile(&indirect_mission("E", "A I"));
    let cs = conds(&first(&m).items);
    let first_texts: Vec<String> =
        cs.iter().map(|c| c.criteria[0].text(&m.recs)).collect();
    assert_eq!(first_texts, ["/Sat/E == A", "/Sat/E == I"]);
    let chosen: Vec<&Local> = cs
        .iter()
        .map(|c| value(&c.items[0]).local.get(&m.recs))
        .collect();
    let names: Vec<&str> = chosen.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["A", "I"]);
    assert!(chosen.iter().all(|l| l.optional));
}

#[test]
fn indirect_selector_must_be_a_label() {
    // A value that is none of E's labels fails.
    let m = compile(&indirect_mission("E", "A I"));
    let req = require(&first(&m).items);
    assert_eq!(req.text, "/Sat/E is none of its labels");
    assert_eq!(
        texts(&m, sub_terms(&req.criteria[0], &m)),
        ["/Sat/E == A", "/Sat/E == I"]
    );
}

#[test]
fn indirect_alias_must_name_a_parameter() {
    let text = indirect_mission("I", "A")
        .replace(
            r#"<Parameter name="A" parameterTypeRef="U8"/>"#,
            r#"<Parameter name="A" parameterTypeRef="U8"><AliasSet><Alias
            nameSpace="ns" alias="7"/></AliasSet></Parameter>"#,
        )
        .replace(
            "<IndirectParameterRefEntry>",
            r#"<IndirectParameterRefEntry aliasNameSpace="ns">"#,
        );
    let m = compile(&text);
    let req = require(&first(&m).items);
    assert_eq!(req.text, "/Sat/I names no parameter");
    assert_eq!(texts(&m, sub_terms(&req.criteria[0], &m)), ["/Sat/I == 7"]);
}

#[test]
fn indirect_rejected() {
    // A value that names no parameter is unsupported: no validation rule
    // requires a parameter it names to exist.
    for (text, why) in [
        (
            indirect_mission("I", "A"),
            "no parameter has a name that integer /Sat/I can hold",
        ),
        (
            indirect_mission("E", "NONE A I"),
            "unresolved parameter reference 'NONE'",
        ),
    ] {
        let got = unsupported(&text);
        assert!(got.contains(why), "{why}: {got}");
    }
    // A float can be no parameter's name, by the schema's documentation
    // and the Element Description, though no appinfo forbids it: valid,
    // and unsupported.
    let text = indirect_mission("I", "A")
        .replace(
            "<ParameterTypeSet>",
            "<ParameterTypeSet><FloatParameterType name='F'>\
             <FloatDataEncoding sizeInBits='32'/>\
             </FloatParameterType>",
        )
        .replace(
            r#"<Parameter name="I" parameterTypeRef="U8"/>"#,
            r#"<Parameter name="I" parameterTypeRef="F"/>"#,
        );
    let got = unsupported(&text);
    assert!(got.contains("chosen by float value /Sat/I"), "{got}");
}

// --- NamedIndirectTests -------------------------------------------------

/// Builds telemetry with a parameter named by a string. Container P has a
/// string N, of at most 8 bytes, that names the parameter after it, and
/// then Z. LongName12 is too long for N to name, and R, whose size Z
/// gives, can't be read there, before Z.
///
/// # Returns
///
/// The XTCE document.
fn named_mission() -> String {
    mission(
        r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="U32" signed="false">
          <IntegerDataEncoding sizeInBits="32"/></IntegerParameterType>
          <StringParameterType name="NT"><StringDataEncoding>
          <Variable maxSizeInBits="72"><LeadingSize sizeInBitsOfSizeTag="8"/>
          </Variable></StringDataEncoding></StringParameterType>
          <BinaryParameterType name="RT"><BinaryDataEncoding><SizeInBits>
          <DynamicValue><ParameterInstanceRef parameterRef="Z"/>
          </DynamicValue></SizeInBits></BinaryDataEncoding>
          </BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="NT"/>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U32"/>
          <Parameter name="LongName12" parameterTypeRef="U8"/>
          <Parameter name="R" parameterTypeRef="RT"/>
          <Parameter name="Z" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="N"/>
            <IndirectParameterRefEntry>
            <ParameterInstance parameterRef="N"/>
            </IndirectParameterRefEntry>
            <ParameterRefEntry parameterRef="Z"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
        "",
    )
}

/// Compiles [`named_mission`].
///
/// # Returns
///
/// The mission, whose first node is P.
fn named() -> Mission {
    let m = compile(&named_mission());
    assert_eq!(first(&m).name, "P");
    m
}

#[test]
fn named_any_parameter_by_name_or_path() {
    let m = named();
    let cs = conds(&first(&m).items);
    let first_texts: Vec<String> =
        cs.iter().map(|c| c.criteria[0].text(&m.recs)).collect();
    assert_eq!(
        first_texts,
        [
            "/Sat/N == N or /Sat/N == /Sat/N",
            "/Sat/N == A or /Sat/N == /Sat/A",
            "/Sat/N == B or /Sat/N == /Sat/B",
            "/Sat/N == R or /Sat/N == /Sat/R",
            "/Sat/N == Z or /Sat/N == /Sat/Z",
        ]
    );
    // Alternatives: at most one of them is there.
    assert!(cs.iter().all(|c| c.group == cs[0].group));
    assert_ne!(cs[0].group, 0);
}

#[test]
fn named_unknown_name_fails() {
    // Before any choice, N must name a parameter.
    let m = named();
    let Item::Require(req) = &first(&m).items[1] else {
        panic!("not a Require: {:?}", first(&m).items[1]);
    };
    assert_eq!(req.text, "/Sat/N names no parameter");
    assert_eq!(sub_terms(&req.criteria[0], &m).len(), 5);
}

#[test]
fn named_choices_compare_the_selector() {
    // N can name itself, but every choice, even after that one, is chosen
    // by N itself, not by the choice that is a copy of it.
    let m = named();
    let n = first(&m);
    let sel = value(&n.items[0]).local;
    for c in conds(&n.items) {
        for t in sub_terms(&c.criteria[0], &m) {
            let Term::Criterion(t) = t else {
                panic!("not a criterion: {t:?}");
            };
            assert_eq!(t.get(&m.recs).local, sel);
        }
    }
}

#[test]
fn named_one_that_cant_be_read_fails() {
    let m = named();
    let reqs: Vec<&Require> = conds(&first(&m).items)
        .into_iter()
        .filter_map(|c| match &c.items[0] {
            Item::Require(r) => Some(r),
            _ => None,
        })
        .collect();
    let [r] = &reqs[..] else {
        panic!("not one Require: {reqs:?}");
    };
    assert!(
        r.text
            .contains("/Sat/N names /Sat/R, which can't be read here"),
        "{}",
        r.text
    );
}

#[test]
fn named_largest_alternative_counts() {
    // N (a tag and 8 bytes), then the largest alternative (N again, not
    // every one added up), then Z.
    assert_eq!(first(&named()).max_bytes, 9 + 9 + 1);
}

#[test]
fn named_own_fields_keep_their_names() {
    assert_eq!(
        field_names(first(&named())),
        ["n", "n2", "a", "b", "z2", "z"]
    );
}

// --- InstanceTests ------------------------------------------------------

/// Builds telemetry with a restricted derived container whose base holds
/// A twice, then B when A is 1 there: U8 parameters A and B, an S8 S, a
/// float X, and a container Derived of abstract Base chosen by `S == 0`.
///
/// # Arguments
///
/// * `instance` - The instance of A the condition compares.
///
/// # Returns
///
/// The XTCE document.
fn instance_mission(instance: &str) -> String {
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
            <ParameterRefEntry parameterRef="A"/><ParameterRefEntry
            parameterRef="B"><IncludeCondition><Comparison parameterRef="A"
            instance="{instance}" value="1"/></IncludeCondition>
            </ParameterRefEntry>
            <ParameterRefEntry parameterRef="S"/>
            <ParameterRefEntry parameterRef="X"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="Derived"><EntryList/>
            <BaseContainer containerRef="Base">
            <RestrictionCriteria><Comparison parameterRef="S"
            value="0"/></RestrictionCriteria>
            </BaseContainer>
          </SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Compiles [`instance_mission`] and gives what its condition compares.
///
/// # Arguments
///
/// * `instance` - The instance of A the condition compares.
///
/// # Returns
///
/// The mission, the value of the condition's criterion, and the values
/// of the A entries.
fn instance(instance: &str) -> (Mission, Shared<Local>, Vec<Shared<Local>>) {
    let m = compile(&instance_mission(instance));
    let items = m.nodes[0].all_items(&m.recs);
    let a: Vec<Shared<Local>> = items
        .iter()
        .filter_map(|it| match it {
            Item::Value(v) if name(v.local, &m) == "A" => Some(v.local),
            _ => None,
        })
        .collect();
    let [c] = &conds(&items)[..] else {
        panic!("not one Cond: {items:?}");
    };
    let Term::Criterion(t) = &c.criteria[0] else {
        panic!("not a criterion: {:?}", c.criteria[0]);
    };
    let local = t.get(&m.recs).local;
    (m, local, a)
}

#[test]
fn instance_previous() {
    let (_, local, a) = instance("-1");
    assert_eq!(a.len(), 2);
    assert_eq!(local, a[0]);
    // Instance 0 is the A most recently decoded, not the first.
    let (m, local, a) = instance("0");
    assert_eq!(name(local, &m), "A");
    assert_ne!(local, a[0]);
}

#[test]
fn instance_rejected() {
    for (inst, why) in [
        ("1", "instance 1 of /Sat/A, a value yet to come"),
        (
            "-2",
            "instance -2 of /Sat/A, which the packet holds 2 times before \
             it",
        ),
    ] {
        let got = unsupported(&instance_mission(inst));
        assert!(got.contains(why), "{inst}: {got}");
    }
}

//! Tests of the container sizes, command containers, repeats and checks
//! that XTCE leaves open or that tcs-xtce once refused: each reading's
//! refusal under `--resolve-open`'s `reject`, naming its issue, and the
//! run-time codec under the readings that build them.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::Datum;
use tcsxtce_parse::resolve::{Resolutions, ISSUES};
use tcsxtce_parse::setting::Spelling;
use xtce::{
    assert_invalid, assert_rejected, assert_rejects, dim, fixed, mission,
    resolved, round_trip, runtime, try_compile_with, Options, U8_ARG,
};

/// The telemetry of the tests: 8-bit parameters N, A, S and C, a 16-bit
/// W, and the containers given.
///
/// # Arguments
///
/// * `more`       - More parameter types.
/// * `containers` - The ContainerSet's content.
///
/// # Returns
///
/// The XTCE document.
fn telemetry(more: &str, containers: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <IntegerParameterType name="U16" signed="false">
                <IntegerDataEncoding sizeInBits="16"/></IntegerParameterType>
              {more}</ParameterTypeSet>
            <ParameterSet><Parameter name="N" parameterTypeRef="U8"/>
              <Parameter name="A" parameterTypeRef="U8"/>
              <Parameter name="S" parameterTypeRef="U8"/>
              <Parameter name="C" parameterTypeRef="U8"/>
              <Parameter name="W" parameterTypeRef="U16"/></ParameterSet>
            <ContainerSet>{containers}</ContainerSet>"#
        ),
        "",
    )
}

/// A RepeatEntry of N copies, with an Offset of some bits between them.
///
/// # Arguments
///
/// * `offset` - The bits between copies, or 0 for no Offset.
///
/// # Returns
///
/// Its XML.
fn repeat_n(offset: i64) -> String {
    let offset = if offset == 0 {
        String::new()
    } else {
        format!("<Offset><FixedValue>{offset}</FixedValue></Offset>")
    };
    format!(
        r#"<RepeatEntry><Count><DynamicValue><ParameterInstanceRef
            parameterRef="N"/></DynamicValue></Count>{offset}</RepeatEntry>"#
    )
}

/// A BinaryEncoding of a fixed size.
///
/// # Arguments
///
/// * `bits` - The size.
///
/// # Returns
///
/// Its XML.
fn sized(bits: i64) -> String {
    format!(
        "<BinaryEncoding><SizeInBits><FixedValue>{bits}</FixedValue>\
         </SizeInBits></BinaryEncoding>"
    )
}

// --- L15: a container's SizeInBits ---------------------------------------

/// Hdr, a concrete container of A, and Kid, derived from it where A is
/// 1, of C, each with the BinaryEncoding given.
///
/// # Arguments
///
/// * `hdr` - Hdr's BinaryEncoding, or nothing for none.
/// * `kid` - Kid's BinaryEncoding, or nothing for none.
/// * `loc` - C's LocationInContainerInBits, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn hdr_kid(hdr: &str, kid: &str, loc: &str) -> String {
    telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Hdr">{hdr}<EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="Kid">{kid}<EntryList>
              <ParameterRefEntry parameterRef="C">{loc}</ParameterRefEntry>
              </EntryList>
              <BaseContainer containerRef="Hdr"><RestrictionCriteria>
                <Comparison parameterRef="A" value="1"/>
              </RestrictionCriteria></BaseContainer></SequenceContainer>"#
        ),
    )
}

/// Hdr, a concrete container of A and 32 bits, and Kid, derived from it
/// where A is 1, of C, with no size of its own.
///
/// # Returns
///
/// The XTCE document.
fn inherited() -> String {
    hdr_kid(&sized(32), "", "")
}

/// C's location: its last bit at Kid's containerEnd.
const AT_END: &str = r#"<LocationInContainerInBits
    referenceLocation="containerEnd"><FixedValue>0</FixedValue>
    </LocationInContainerInBits>"#;

#[test]
fn a_derived_containers_own_size_counts_its_own_entries() {
    // Q-dp-4 (660.1-G-2, 9.3.2.5): Kid's 32 bits are C and 24 bits of
    // padding, after Hdr's A, under every reading of inherited-size.
    for flags in ["inherited-size:reject", "inherited-size:whole-packet"] {
        let m = runtime(&hdr_kid("", &sized(32), ""), flags);
        let kid = [1, 0xaa, 0, 0, 0];
        assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
        // The whole packet of 32 bits is too short for it.
        assert!(round_trip(&m, "/Sat/Kid", false, &[1, 0xaa, 0, 0]).is_err());
    }
}

#[test]
fn a_derived_containers_own_size_places_its_container_end() {
    // Q-dp-6: Kid's containerEnd is the end of its own entries' span,
    // 32 bits after Hdr's A: C is its last byte.
    let m = runtime(&hdr_kid("", &sized(32), AT_END), "inherited-size:reject");
    let kid = [1, 0, 0, 0, 0xaa];
    assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
}

#[test]
fn a_concrete_bases_own_size_sizes_its_own_packet() {
    // Hdr's size counts its own entries: its packet is 32 bits under
    // every reading, no derived container matching.
    for flags in [
        "inherited-size:inherit-literally",
        "inherited-size:not-inherited",
        "inherited-size:whole-packet",
    ] {
        let m = runtime(&inherited(), flags);
        let hdr = [2, 0, 0, 0];
        assert_eq!(round_trip(&m, "/Sat/Hdr", false, &hdr).unwrap(), hdr);
        // Too short for the size: Hdr's packet is 4 bytes, not 1.
        assert!(round_trip(&m, "/Sat/Hdr", false, &[2]).is_err(), "{flags}");
    }
}

#[test]
fn an_inherited_size_is_rejected_by_default() {
    // Ambiguous 9: what Hdr's size, which Table 4-19 gives Kid, counts.
    assert_rejected(&inherited(), "inherited-size:reject");
    let got = resolved(&inherited(), "inherited-size:reject").unwrap_err();
    assert!(got.contains("container /Sat/Kid"), "{got}");
    assert!(got.contains("(ambiguous 9)"), "{got}");
    assert!(got.contains("unsupported"), "{got}");
    for reading in ["inherit-literally", "not-inherited", "whole-packet"] {
        assert!(got.contains(reading), "{got}");
    }
    // A size of Kid's own is no inherited size.
    let own = hdr_kid(&sized(32), &sized(16), "");
    assert!(resolved(&own, "inherited-size:reject").is_ok());
}

#[test]
fn an_inherited_size_counting_the_whole_packet() {
    // whole-packet, tcs-xtce 0's reading: Kid's packet, Hdr's A too, is
    // 32 bits, its containerEnd 32 bits from the packet's start.
    let m = runtime(&inherited(), "inherited-size:whole-packet");
    let kid = [1, 0xaa, 0, 0];
    assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
    let flags = "inherited-size:whole-packet";
    let m = runtime(&hdr_kid(&sized(32), "", AT_END), flags);
    let kid = [1, 0, 0, 0xaa];
    assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
}

#[test]
fn an_inherited_size_counting_the_own_entries() {
    // inherit-literally: Hdr's 32 bits count Kid's own entries, as a
    // size of its own would, and place its containerEnd so.
    let flags = "inherited-size:inherit-literally";
    let m = runtime(&inherited(), flags);
    let kid = [1, 0xaa, 0, 0, 0];
    assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
    let m = runtime(&hdr_kid(&sized(32), "", AT_END), flags);
    let kid = [1, 0, 0, 0, 0xaa];
    assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
}

#[test]
fn an_inherited_size_not_inherited() {
    // not-inherited: Kid has no size, its packet A and C alone.
    let m = runtime(&inherited(), "inherited-size:not-inherited");
    let kid = [1, 0xaa];
    assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
}

#[test]
fn a_bases_own_size_does_not_pad_its_part_of_a_derived_container() {
    // Q-dp-26, no option: Hdr's 32 bits count only where Hdr is the
    // packet. In Kid, C follows Hdr's A at once, and Kid's own 16 bits
    // pad C alone, under every reading of inherited-size.
    for flags in [
        "inherited-size:reject",
        "inherited-size:inherit-literally",
        "inherited-size:not-inherited",
        "inherited-size:whole-packet",
    ] {
        let m = runtime(&hdr_kid(&sized(32), &sized(16), ""), flags);
        let kid = [1, 0xaa, 0];
        assert_eq!(round_trip(&m, "/Sat/Kid", false, &kid).unwrap(), kid);
        let hdr = [2, 0, 0, 0];
        assert_eq!(round_trip(&m, "/Sat/Hdr", false, &hdr).unwrap(), hdr);
    }
}

/// Hdr and Kid as [`inherited`] gives them, and P, a packet of N copies
/// of Kid.
///
/// # Returns
///
/// The XTCE document.
fn repeated_kid() -> String {
    let p = format!(
        r#"<SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="N"/>
          <ContainerRefEntry containerRef="Kid">{}</ContainerRefEntry>
        </EntryList></SequenceContainer>"#,
        repeat_n(0)
    );
    inherited().replace("</ContainerSet>", &format!("{p}</ContainerSet>"))
}

#[test]
fn a_repeated_copys_inherited_size() {
    // Kid inherits Hdr's 32 bits; each copy of it in P is read as
    // inherited-size says: refused by default; under inherit-literally
    // the size counts Kid's own C; under not-inherited and, as tcs-xtce
    // 0 read a copy, which isn't a packet, under whole-packet (Q-dp-25),
    // there is none.
    assert_rejected(&repeated_kid(), "inherited-size:reject");
    let m = runtime(&repeated_kid(), "inherited-size:inherit-literally");
    let p = [2, 1, 0xaa, 0, 0, 0, 1, 0xbb, 0, 0, 0];
    assert_eq!(round_trip(&m, "/Sat/P", false, &p).unwrap(), p);
    for flags in [
        "inherited-size:not-inherited",
        "inherited-size:whole-packet",
    ] {
        let m = runtime(&repeated_kid(), flags);
        let p = [2, 1, 0xaa, 1, 0xbb];
        assert_eq!(round_trip(&m, "/Sat/P", false, &p).unwrap(), p, "{flags}");
    }
}

#[test]
fn an_abstract_included_containers_inherited_size() {
    // Base, abstract and included with X and Y, has a size that they
    // inherit: refused by default, naming the readings.
    let doc = matched_sized(&sized(32), "");
    let flags = "inherited-size:reject";
    let got = resolved(&doc, flags).unwrap_err();
    assert!(got.contains("inherited-size:reject rejects it"), "{got}");
    assert!(got.contains("abstract container /Sat/Base"), "{got}");
}

#[test]
fn an_abstract_included_containers_size_counting_the_whole_container() {
    // Under whole-packet the size counts the whole included container.
    let m = runtime(
        &matched_sized(&sized(32), ""),
        "inherited-size:whole-packet",
    );
    // C, then N, X's A and 16 bits of padding to Base's 32, then S.
    let data = [9, 1, 0xaa, 0, 0, 0x0c];
    assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
}

#[test]
fn an_abstract_included_containers_size_inherited_literally() {
    // Under inherit-literally X and Y, taken, have Base's 32 bits,
    // counting their own entries, after N.
    let flags = "inherited-size:inherit-literally";
    let m = runtime(&matched_sized(&sized(32), ""), flags);
    // C, N, X's A and 24 bits of padding, then S.
    let data = [9, 1, 0xaa, 0, 0, 0, 0x0c];
    assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
    // C, N, Y's W and 16 bits of padding, then S.
    let data = [9, 2, 0x12, 0x34, 0, 0, 0x0c];
    assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
}

#[test]
fn an_abstract_included_containers_size_not_inherited() {
    // Under not-inherited X and Y, taken, have no size.
    let m = runtime(
        &matched_sized(&sized(32), ""),
        "inherited-size:not-inherited",
    );
    let data = [9, 1, 0xaa, 0x0c];
    assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
    let data = [9, 2, 0x12, 0x34, 0x0c];
    assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
}

#[test]
fn an_abstract_included_container_alone_is_padded_to_its_size() {
    // Where neither X nor Y is taken, Base alone is its 32 bits, N and 24
    // bits of padding, under inherit-literally and not-inherited both.
    for flags in [
        "inherited-size:inherit-literally",
        "inherited-size:not-inherited",
    ] {
        let m = runtime(&matched_sized(&sized(32), ""), flags);
        let data = [9, 3, 0, 0, 0, 0x0c];
        let got = round_trip(&m, "/Sat/U", false, &data).unwrap();
        assert_eq!(got, data, "{flags}");
    }
}

#[test]
fn an_abstract_included_container_alone_past_its_size_is_refused() {
    // Base's N runs past its 4 bits where none is taken, in every packet.
    let doc = matched_sized(&sized(4), "");
    for flags in [
        "inherited-size:inherit-literally",
        "inherited-size:not-inherited",
    ] {
        let got = resolved(&doc, flags).unwrap_err();
        assert!(got.contains("/Sat/Base"), "{flags}: {got}");
        assert!(got.contains("SizeInBits"), "{flags}: {got}");
    }
}

#[test]
fn a_derived_container_with_no_criteria_leaves_no_arm_for_none() {
    // Y, with no criteria, is always taken: Base is never included alone,
    // and its size sizes Y's own entries under inherit-literally.
    let doc = telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Base" abstract="true">{}
              <EntryList><ParameterRefEntry parameterRef="N"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="Y"><EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
              <BaseContainer containerRef="Base"/></SequenceContainer>
            <SequenceContainer name="U"><EntryList>
              <ParameterRefEntry parameterRef="C"/>
              <ContainerRefEntry containerRef="Base"/>
              <ParameterRefEntry parameterRef="S"/>
            </EntryList></SequenceContainer>"#,
            sized(16)
        ),
    );
    let m = runtime(&doc, "inherited-size:inherit-literally");
    // C, N, Y's A and 8 bits of padding, then S.
    let data = [9, 3, 0xaa, 0, 0x0c];
    assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
}

#[test]
fn a_size_with_entries_that_vary() {
    // N copies of A, then padding to 32 bits.
    let doc = telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="P">{}<EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="A">{}</ParameterRefEntry>
            </EntryList></SequenceContainer>"#,
            sized(32),
            repeat_n(0)
        ),
    );
    let m = runtime(&doc, "");
    assert_eq!(
        round_trip(&m, "/Sat/P", false, &[2, 7, 8, 0]).unwrap(),
        [2, 7, 8, 0]
    );
    // Four copies go past the 32 bits.
    let e = round_trip(&m, "/Sat/P", false, &[4, 1, 2, 3, 4]).unwrap_err();
    assert!(e.contains("size"), "{e}");
}

#[test]
fn a_size_after_entries_that_overlap() {
    // A is W's first byte: the size is still from the container's start,
    // its padding after W's 16 bits.
    let doc = telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="P">{}<EntryList>
              <ParameterRefEntry parameterRef="W"/>
              <ParameterRefEntry parameterRef="A"><LocationInContainerInBits
                referenceLocation="previousEntry"><FixedValue>-16</FixedValue>
              </LocationInContainerInBits></ParameterRefEntry>
            </EntryList></SequenceContainer>"#,
            sized(32)
        ),
    );
    let m = runtime(&doc, "");
    assert_eq!(
        round_trip(&m, "/Sat/P", false, &[0xab, 0x34, 0, 0]).unwrap(),
        [0xab, 0x34, 0, 0]
    );
}

/// A mission whose U holds C, then abstract container Base, holding N,
/// then S; X, derived from Base where N is 1, holds A and is sized as
/// `x_size` says, and Y, where N is 2, holds W.
///
/// # Arguments
///
/// * `base_size` - Base's BinaryEncoding, or nothing for none.
/// * `x_size`    - X's BinaryEncoding, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn matched_sized(base_size: &str, x_size: &str) -> String {
    telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Base" abstract="true">{base_size}
              <EntryList><ParameterRefEntry parameterRef="N"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="X">{x_size}<EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
              <BaseContainer containerRef="Base"><RestrictionCriteria>
                <Comparison parameterRef="N" value="1"/>
              </RestrictionCriteria></BaseContainer></SequenceContainer>
            <SequenceContainer name="Y"><EntryList>
              <ParameterRefEntry parameterRef="W"/></EntryList>
              <BaseContainer containerRef="Base"><RestrictionCriteria>
                <Comparison parameterRef="N" value="2"/>
              </RestrictionCriteria></BaseContainer></SequenceContainer>
            <SequenceContainer name="U"><EntryList>
              <ParameterRefEntry parameterRef="C"/>
              <ContainerRefEntry containerRef="Base"/>
              <ParameterRefEntry parameterRef="S"/>
            </EntryList></SequenceContainer>"#
        ),
    )
}

#[test]
fn a_matched_container_size_varies_with_a_value() {
    // X's size from C, counting its own A: padding up to it found at run
    // time.
    let size = "<BinaryEncoding><SizeInBits><DynamicValue>\
        <ParameterInstanceRef parameterRef=\"C\"/></DynamicValue>\
        </SizeInBits></BinaryEncoding>";
    let m = runtime(&matched_sized("", size), "union-size:declared-size");
    for data in [vec![24, 1, 0xaa, 0, 0, 7], vec![8, 1, 0xaa, 7]] {
        assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
    }
}

#[test]
fn a_matched_container_size_beside_its_abstract_base_size_is_refused() {
    // Under whole-packet Base's size counts the whole included container,
    // beside X's own where X is taken: refused as unsupported, naming
    // both and the readings that read them.
    let doc = matched_sized(&sized(32), &sized(32));
    let flags = "union-size:declared-size,inherited-size:whole-packet";
    let got = resolved(&doc, flags).unwrap_err();
    assert!(got.contains("unsupported"), "{got}");
    assert!(got.contains("container /Sat/X"), "{got}");
    assert!(got.contains("/Sat/Base"), "{got}");
    assert!(got.contains("give the size to one of them only"), "{got}");
    assert!(got.contains("inherit-literally or not-inherited"), "{got}");
}

#[test]
fn a_matched_container_size_beside_its_abstract_base_size() {
    // Under inherit-literally and not-inherited X's size sizes X where it
    // is taken, Base's sizes Base where nothing is.
    for flags in [
        "inherited-size:inherit-literally",
        "inherited-size:not-inherited",
    ] {
        let m = runtime(&matched_sized(&sized(32), &sized(16)), flags);
        // C, N, X's A and 8 bits of padding, then S.
        let data = [9, 1, 0xaa, 0, 0x0c];
        let got = round_trip(&m, "/Sat/U", false, &data).unwrap();
        assert_eq!(got, data, "{flags}");
        let data = [9, 3, 0, 0, 0, 0x0c];
        let got = round_trip(&m, "/Sat/U", false, &data).unwrap();
        assert_eq!(got, data, "{flags}");
    }
}

/// The mission of the question the user decided on 2026-12-30 (union-size,
/// incomplete 41): U holds C, then abstract container Base, holding N,
/// then S. X, derived from Base where N is 1, holds A and is sized as
/// `x_size` says; Y, where N is greater than 0, holds A and the 16-bit
/// W, with no size of its own. Where N is 1 both match, and are laid
/// over one another.
///
/// # Arguments
///
/// * `x_size` - X's BinaryEncoding, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn union_sized(x_size: &str) -> String {
    telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Base" abstract="true">
              <EntryList><ParameterRefEntry parameterRef="N"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="X">{x_size}<EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
              <BaseContainer containerRef="Base"><RestrictionCriteria>
                <Comparison parameterRef="N" value="1"/>
              </RestrictionCriteria></BaseContainer></SequenceContainer>
            <SequenceContainer name="Y"><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="W"/></EntryList>
              <BaseContainer containerRef="Base"><RestrictionCriteria>
                <Comparison parameterRef="N" value="0"
                  comparisonOperator="&gt;"/>
              </RestrictionCriteria></BaseContainer></SequenceContainer>
            <SequenceContainer name="U"><EntryList>
              <ParameterRefEntry parameterRef="C"/>
              <ContainerRefEntry containerRef="Base"/>
              <ParameterRefEntry parameterRef="S"/>
            </EntryList></SequenceContainer>"#
        ),
    )
}

#[test]
fn a_matched_container_size_its_entries_may_run_past_is_rejected() {
    // union-size:reject refuses X's own size where X's 16 bits of
    // entries may run past it, as N, from which it comes, may be less
    // (incomplete 41), naming the reading that relaxes it. Where they
    // always fit, it is taken (see
    // a_matched_container_size_extends_the_overlay).
    let doc = matched_sized(
        "",
        r#"<BinaryEncoding><SizeInBits><DynamicValue>
           <ParameterInstanceRef parameterRef="N"/></DynamicValue>
           </SizeInBits></BinaryEncoding>"#,
    );
    for flags in [
        "size-overrun:runtime-error",
        "size-overrun:runtime-error,union-size:reject",
    ] {
        let got = resolved(&doc, flags).unwrap_err();
        assert!(got.contains("container /Sat/X"), "{got}");
        assert!(got.contains("union-size:reject rejects it"), "{got}");
        assert!(got.contains("other resolution, declared-size"), "{got}");
        assert!(got.contains("incomplete 41"), "{got}");
        assert!(got.contains("a SizeInBits its entries may run past"));
    }
    let flags = "size-overrun:runtime-error,union-size:declared-size";
    assert_eq!(resolved(&doc, flags), Ok(()));
}

#[test]
fn a_matched_container_size_extends_the_overlay() {
    // X takes 40 bits from the start of its own entries, after Base's N
    // (Q-dp-4), more than its entries reach, by this version's defaults,
    // which used to refuse it, given how its padding is read (undefined
    // 6), and tcs-xtce 0's (incomplete 41); Y, laid over it, 24 bits (A,
    // W): where N is 1, both match, X's padding follows Y's W, and S
    // follows the furthest.
    assert_eq!(
        try_compile_with(
            &[&union_sized(&sized(40))],
            &Options::current("unused-bits:unchecked")
        )
        .map(|_| ())
        .map_err(|e| e.render(Spelling::CommandLine)),
        Ok(())
    );
    let m = runtime(&union_sized(&sized(40)), "");
    let u = m.container(m.top(), "/Sat/U").unwrap();
    let s = m.parameter(m.top(), "/Sat/S").unwrap();
    for (data, want) in [
        (vec![9, 1, 0x0a, 0x0b, 0x00, 0, 0, 0x0c], 0x0c),
        (vec![9, 1, 0x0a, 0x0b, 0x0d, 0, 0, 0x0c], 0x0c),
        (vec![9, 2, 0x0a, 0x0b, 0x0d, 0x0e], 0x0e),
    ] {
        let mut scratch = m.scratch();
        m.unpack(u, &data, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        assert_eq!(store.get(s), Some(Datum::Int(want)), "{data:02x?}");
        assert_eq!(round_trip(&m, "/Sat/U", false, &data).unwrap(), data);
    }
}

// --- L16: CommandContainers named from elsewhere -------------------------

#[test]
fn telemetry_naming_a_command_container_is_refused() {
    // Contradictory 23: M's container is private to M (XTCE 1.3 schema,
    // line 2039).
    let doc = mission(
        r#"<ContainerSet><SequenceContainer name="P"><EntryList>
          <ContainerRefEntry containerRef="MC"/></EntryList>
          </SequenceContainer></ContainerSet>"#,
        &format!(
            r#"{U8_ARG}<MetaCommandSet><MetaCommand name="M"><ArgumentList>
              <Argument name="X" argumentTypeRef="U8"/></ArgumentList>
              <CommandContainer name="MC"><EntryList>
              <ArgumentRefEntry argumentRef="X"/></EntryList>
              </CommandContainer></MetaCommand></MetaCommandSet>"#
        ),
    );
    let got = resolved(&doc, "").unwrap_err();
    assert!(got.contains("private to that meta-command"), "{got}");
    assert!(got.contains("line 2039"), "{got}");
}

/// M1, abstract, whose container holds its A, and M2, of A and B, whose
/// container holds B and extends M1's, without a BaseMetaCommand.
///
/// # Arguments
///
/// * `args` - M2's arguments.
///
/// # Returns
///
/// The XTCE document.
fn foreign(args: &str) -> String {
    mission(
        "",
        &format!(
            r#"{U8_ARG}<MetaCommandSet>
              <MetaCommand name="M1" abstract="true"><ArgumentList>
                <Argument name="A" argumentTypeRef="U8"/></ArgumentList>
                <CommandContainer name="M1C"><EntryList>
                <ArgumentRefEntry argumentRef="A"/></EntryList>
                </CommandContainer></MetaCommand>
              <MetaCommand name="M2"><ArgumentList>{args}</ArgumentList>
                <CommandContainer name="M2C"><EntryList>
                <ArgumentRefEntry argumentRef="B"/></EntryList>
                <BaseContainer containerRef="M1C"/></CommandContainer>
              </MetaCommand></MetaCommandSet>"#
        ),
    )
}

/// M2's arguments A and B.
const A_B: &str = r#"<Argument name="A" argumentTypeRef="U8"/>
    <Argument name="B" argumentTypeRef="U8"/>"#;

#[test]
fn another_commands_container_is_private_to_it() {
    // Undefined 73: M1's container is private to M1, and M2 doesn't
    // name M1 as its BaseMetaCommand (XTCE 1.3 schema, line 2039).
    let got = resolved(&foreign(A_B), "").unwrap_err();
    assert!(got.contains("private to that meta-command"), "{got}");
}

// --- L17: nextEntry with nothing after it --------------------------------

#[test]
fn next_entry_with_no_entry_after_it_is_an_issue() {
    let doc = telemetry(
        "",
        r#"<SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="A"><LocationInContainerInBits
            referenceLocation="nextEntry"><FixedValue>0</FixedValue>
          </LocationInContainerInBits></ParameterRefEntry>
        </EntryList></SequenceContainer>"#,
    );
    assert_invalid(&doc, "which is an issue in the document");
}

// --- L18: repeats ----------------------------------------------------------

/// P: N, then N copies of Q, which has A and the sum8 of the copy in S.
///
/// # Returns
///
/// The XTCE document.
fn checked_copies() -> String {
    telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Q" abstract="true"><BinaryEncoding>
              <ErrorDetectCorrect><Checksum name="sum8" parameterRef="S"/>
              </ErrorDetectCorrect></BinaryEncoding><EntryList>
              <ParameterRefEntry parameterRef="A"/>
              <ParameterRefEntry parameterRef="S"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ContainerRefEntry containerRef="Q">{}</ContainerRefEntry>
            </EntryList></SequenceContainer>"#,
            repeat_n(0)
        ),
    )
}

#[test]
fn a_repeated_checksum_field_is_rejected() {
    // Undefined 31: which copy would hold the check's one value.
    let doc = telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="P"><BinaryEncoding>
              <ErrorDetectCorrect><Checksum name="sum8" parameterRef="S"/>
              </ErrorDetectCorrect></BinaryEncoding><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="S">{}</ParameterRefEntry>
            </EntryList></SequenceContainer>"#,
            repeat_n(0)
        ),
    );
    assert_rejected(&doc, "repeated-check-field:reject");
}

#[test]
fn each_copy_is_checked_on_its_own() {
    // Undefined 31, settled by the schema: a check is "based on this
    // container", and each copy is a whole instance of it with its own
    // field, so each copy's check covers that copy, with no option.
    // Before 1.0 the check was left out: decoding checked nothing and
    // encoding wrote whatever S held.
    let m = runtime(&checked_copies(), "");
    let good = [2, 1, 1, 0x12, 0x12];
    assert_eq!(round_trip(&m, "/Sat/P", false, &good).unwrap(), good);
    let e =
        round_trip(&m, "/Sat/P", false, &[2, 1, 1, 0x12, 0x13]).unwrap_err();
    assert!(e.contains("check"), "{e}");
    let e = Resolutions::parse(["repeated-check:reject"]).unwrap_err();
    assert!(e.to_string().contains("no issue 'repeated-check'"), "{e}");
}

#[test]
fn a_count_from_a_discrete_lookup_is_the_number_of_entries() {
    // N 0 gives 2 copies of A, XTCE 1.3's count (contradictory 15).
    let doc = telemetry(
        "",
        r#"<SequenceContainer name="P"><EntryList>
          <ParameterRefEntry parameterRef="N"/>
          <ParameterRefEntry parameterRef="A"><RepeatEntry><Count>
            <DiscreteLookupList defaultValue="1">
              <DiscreteLookup value="2"><Comparison
              parameterRef="N" value="0"/></DiscreteLookup>
            </DiscreteLookupList></Count></RepeatEntry></ParameterRefEntry>
          <ParameterRefEntry parameterRef="C"/>
        </EntryList></SequenceContainer>"#,
    );
    let m = runtime(&doc, "");
    let data = [0, 1, 2, 9];
    assert_eq!(round_trip(&m, "/Sat/P", false, &data).unwrap(), data);
}

/// P: N, E, an enumeration of labels A and C, and N copies of whichever
/// parameter E names.
///
/// # Returns
///
/// The XTCE document.
fn indirect_doc() -> String {
    telemetry(
        r#"<EnumeratedParameterType name="ET"><IntegerDataEncoding
            sizeInBits="8"/><EnumerationList><Enumeration value="0"
            label="A"/><Enumeration value="1" label="C"/></EnumerationList>
          </EnumeratedParameterType>"#,
        &format!(
            r#"<SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="E"/>
              <IndirectParameterRefEntry>{}
              <ParameterInstance parameterRef="E"/>
              </IndirectParameterRefEntry>
            </EntryList></SequenceContainer>"#,
            repeat_n(0)
        ),
    )
    .replace(
        r#"<Parameter name="N""#,
        r#"<Parameter name="E" parameterTypeRef="ET"/><Parameter name="N""#,
    )
}

#[test]
fn a_repeated_indirect_entry() {
    // N, then N copies of whichever parameter E names: A, then C.
    let m = runtime(&indirect_doc(), "");
    let data = [2, 0, 5, 6];
    assert_eq!(round_trip(&m, "/Sat/P", false, &data).unwrap(), data);
    let data = [1, 1, 7];
    assert_eq!(round_trip(&m, "/Sat/P", false, &data).unwrap(), data);
}

#[test]
fn copies_with_no_entries_take_only_their_offsets() {
    let doc = telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Q" abstract="true"><EntryList/>
            </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ContainerRefEntry containerRef="Q">{}</ContainerRefEntry>
              <ParameterRefEntry parameterRef="C"/>
            </EntryList></SequenceContainer>"#,
            repeat_n(8)
        ),
    );
    let m = runtime(&doc, "");
    // Three copies, 8 bits between each.
    let data = [3, 0, 0, 5];
    assert_eq!(round_trip(&m, "/Sat/P", false, &data).unwrap(), data);
}

#[test]
fn a_chosen_indirect_entry_without_its_copies_is_refused() {
    // E chooses A, but only C's copy is set: A is there, with none of
    // the N copies it needs.
    let doc = indirect_doc();
    let m = runtime(&doc, "");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let got = m.unpack(p, &[1, 1, 7], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let e = m.parameter(m.top(), "/Sat/E").unwrap();
    store.set(e, Datum::Enum(0)).unwrap();
    let mut out = Buffer::with_capacity(64);
    assert!(m.pack(got, &store, &mut out).is_err());
}

/// A mission whose parameter Xa is an array of 8-bit elements, held by
/// abstract container P, from which R and Q derive: R needs one of Xa's
/// elements to be 4, Q the same element to be 2. Its name has two
/// characters, so that a reference to an element of it is one every
/// reading of contradictory 89 takes.
///
/// # Arguments
///
/// * `dims`  - The array type's Dimension elements.
/// * `index` - The indices of the element Q's criterion compares.
/// * `init`  - Xa's initialValue, or nothing for none.
///
/// # Returns
///
/// The document.
fn grid(dims: &str, index: &str, init: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet><IntegerParameterType name="U8"
                 signed="false"><IntegerDataEncoding sizeInBits="8"/>
               </IntegerParameterType><ArrayParameterType name="A"
                 arrayTypeRef="U8"><DimensionList>{dims}</DimensionList>
               </ArrayParameterType></ParameterTypeSet>
               <ParameterSet><Parameter name="Xa" parameterTypeRef="A"
                 {init}/></ParameterSet>
               <ContainerSet><SequenceContainer name="P" abstract="true">
                 <EntryList><ParameterRefEntry parameterRef="Xa"/></EntryList>
               </SequenceContainer><SequenceContainer name="R"><EntryList/>
                 <BaseContainer containerRef="P"><RestrictionCriteria>
                 <Comparison parameterRef="Xa{index}" value="4"/>
                 </RestrictionCriteria></BaseContainer></SequenceContainer>
               <SequenceContainer name="Q"><EntryList/>
                 <BaseContainer containerRef="P"><RestrictionCriteria>
                 <Comparison parameterRef="Xa{index}" value="2"/>
                 </RestrictionCriteria></BaseContainer></SequenceContainer>
               </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn a_multi_dimensional_array_follows_array_order() {
    // Contradictory 50: Xa is 2 by 3, its elements 1 to 6 in the packet.
    let two = dim(&fixed(0), &fixed(1)) + &dim(&fixed(0), &fixed(2));
    let text = grid(&two, "[1][0]", "");
    let flat = grid(&dim(&fixed(0), &fixed(5)), "[1]", "");
    assert_rejects(&text, &flat, "array-order:reject");
    // The default is row-major, which the document means (contradictory
    // 50).
    try_compile_with(&[&text], &Options::current(""))
        .map_err(|e| e.render(Spelling::CommandLine))
        .unwrap();
    let data = [1u8, 2, 3, 4, 5, 6];
    for (reading, at10, at01, node) in [
        // The last index fastest: [1][0] is the 4th, [0][1] the 2nd.
        ("array-order:row-major", 4, 2, "/Sat/R"),
        // The first fastest: [1][0] is the 2nd, so Q matches; [0][1] the
        // 3rd.
        ("array-order:column-major", 2, 3, "/Sat/Q"),
    ] {
        let m = runtime(&text, reading);
        let top = m.top();
        let p = m.container(top, "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        let got = m.unpack(p, &data, &mut scratch).unwrap();
        assert_eq!(m.path_of_node(got), node, "{reading}");
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        let slot = |n: &str| m.parameter(top, n).unwrap();
        assert_eq!(
            store.get(slot("/Sat/Xa[1][0]")),
            Some(Datum::Int(at10)),
            "{reading}"
        );
        assert_eq!(
            store.get(slot("/Sat/Xa[0][1]")),
            Some(Datum::Int(at01)),
            "{reading}"
        );
    }
    // An initialValue nests the dimensions in the document's order: in
    // column order, [[1, 2, 3], [4, 5, 6]] is laid out 1 4 2 5 3 6.
    let init = r#"initialValue="[[1, 2, 3], [4, 5, 6]]""#;
    let text = grid(&two, "[1][0]", init);
    let m = runtime(&text, "array-order:column-major,json-dimensions:nested");
    let top = m.top();
    let p = m.container(top, "/Sat/R").unwrap();
    let store = m.store();
    let mut out = Buffer::with_capacity(8);
    assert_eq!(m.pack(p, &store, &mut out).unwrap(), &[1, 4, 2, 5, 3, 6]);
}

#[test]
fn an_alarm_names_an_element_in_array_order() {
    // Contradictory 50: the run-time codec's alarms give an element's
    // indices in the document's order, the 3rd element being [0][2] in
    // row order and [0][1] in column order.
    let two = dim(&fixed(0), &fixed(1)) + &dim(&fixed(0), &fixed(2));
    let text = grid(&two, "[0][0]", "").replace(
        r#"<IntegerDataEncoding sizeInBits="8"/>"#,
        r#"<IntegerDataEncoding sizeInBits="8"/><DefaultAlarm>
           <StaticAlarmRanges><WarningRange minInclusive="0"
           maxInclusive="5"/></StaticAlarmRanges></DefaultAlarm>"#,
    );
    for (reading, want) in [
        ("array-order:row-major", vec![0, 2]),
        ("array-order:column-major", vec![0, 1]),
    ] {
        let m = runtime(&text, reading);
        let p = m.container(m.top(), "/Sat/P").unwrap();
        let mut scratch = m.scratch();
        m.unpack(p, &[4, 1, 9, 1, 1, 1], &mut scratch).unwrap();
        let mut warned = Vec::new();
        m.alarms(&scratch, |_, ix, level| {
            if format!("{level:?}").contains("Warning") {
                warned.push(ix.to_vec());
            }
        })
        .unwrap();
        assert_eq!(warned, [want], "{reading}");
    }
}

/// A mission whose packet P holds N, then A only where N is 1, then a
/// container Q only where N is 2, holding S, then C.
///
/// # Returns
///
/// The XTCE document.
fn excluded() -> String {
    telemetry(
        "",
        r#"<SequenceContainer name="Q"><EntryList>
             <ParameterRefEntry parameterRef="S"/></EntryList>
           </SequenceContainer>
           <SequenceContainer name="P"><EntryList>
             <ParameterRefEntry parameterRef="N"/>
             <ParameterRefEntry parameterRef="A"><IncludeCondition>
               <Comparison parameterRef="N" value="1"/>
             </IncludeCondition></ParameterRefEntry>
             <ContainerRefEntry containerRef="Q"><IncludeCondition>
               <Comparison parameterRef="N" value="2"/>
             </IncludeCondition></ContainerRefEntry>
             <ParameterRefEntry parameterRef="C"/>
           </EntryList></SequenceContainer>"#,
    )
}

/// Packs P of [`excluded`] with the run-time codec, the parameters given
/// set.
///
/// # Arguments
///
/// * `m`   - The mission.
/// * `set` - Each parameter's name and value.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// What the codec says of the packet refused.
fn pack_excluded(
    m: &tcsxtce_parse::dynxtce::Mission,
    set: &[(&str, i64)],
) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    for (name, v) in set {
        let s = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
        store.set(s, Datum::Int(*v as i128)).unwrap();
    }
    let mut out = Buffer::with_capacity(16);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| m.describe(&e))
}

#[test]
fn a_value_for_an_entry_left_out_is_refused_or_dropped() {
    // Undefined 97. Where the condition holds, every reading writes the
    // entry; where it doesn't, and the entry has no value, it is left out.
    let text = excluded();
    for r in ["", "excluded-value:runtime-error", "excluded-value:ignore"] {
        let m = runtime(&text, r);
        let got = pack_excluded(&m, &[("N", 1), ("A", 0xaa), ("C", 0xbb)]);
        assert_eq!(got, Ok(vec![1, 0xaa, 0xbb]), "{r}");
        let got = pack_excluded(&m, &[("N", 2), ("S", 0xcc), ("C", 0xbb)]);
        assert_eq!(got, Ok(vec![2, 0xcc, 0xbb]), "{r}");
        let got = pack_excluded(&m, &[("N", 0), ("C", 0xbb)]);
        assert_eq!(got, Ok(vec![0, 0xbb]), "{r}");
    }
    // A value given where it doesn't: refused by default, naming the
    // field, the condition and the reading that drops it, in an entry of
    // its own or inside an included container.
    for r in ["", "excluded-value:runtime-error"] {
        let m = runtime(&text, r);
        let got = pack_excluded(&m, &[("N", 0), ("A", 0xaa), ("C", 0xbb)]);
        let got = got.unwrap_err();
        assert!(got.starts_with("A has a value"), "{r}: {got}");
        assert!(got.contains("/Sat/N == 1"), "{r}: {got}");
        // A codec read at run time names the library's setting.
        assert!(
            got.contains(r#"Resolutions::parse(["excluded-value:ignore"])"#),
            "{r}: {got}"
        );
        let set = [("N", 1), ("A", 1), ("S", 0xcc), ("C", 2)];
        let got = pack_excluded(&m, &set).unwrap_err();
        assert!(got.starts_with("S has a value"), "{r}: {got}");
        assert!(got.contains("/Sat/N == 2"), "{r}: {got}");
    }
    // Or dropped.
    let m = runtime(&text, "excluded-value:ignore");
    let got = pack_excluded(&m, &[("N", 0), ("A", 0xaa), ("C", 0xbb)]);
    assert_eq!(got, Ok(vec![0, 0xbb]));
    let got = pack_excluded(&m, &[("N", 1), ("A", 1), ("S", 0xcc), ("C", 2)]);
    assert_eq!(got, Ok(vec![1, 1, 2]));
}

#[test]
fn a_value_unpacking_left_for_an_entry_left_out_is_no_value_given() {
    // A value an earlier packet left in the store isn't one the program
    // gave: changing N leaves A out without an error.
    let m = runtime(&excluded(), "");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, &[1, 0xaa, 0xbb], &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let n = m.parameter(m.top(), "/Sat/N").unwrap();
    store.set(n, Datum::Int(0)).unwrap();
    let mut out = Buffer::with_capacity(16);
    let got = m.pack(p, &store, &mut out).map(|b| b.to_vec());
    assert_eq!(got.map_err(|e| m.describe(&e)), Ok(vec![0, 0xbb]));
    // Set again by the program, it is refused.
    let a = m.parameter(m.top(), "/Sat/A").unwrap();
    store.set(a, Datum::Int(0xaa)).unwrap();
    let got = m.pack(p, &store, &mut out).map(|b| b.to_vec());
    let got = got.map_err(|e| m.describe(&e)).unwrap_err();
    assert!(got.starts_with("A has a value"), "{got}");
}

/// A mission whose 8-bit enumeration Sel, labels A (1) and S (2), chooses
/// the parameter of an IndirectParameterRefEntry: P holds Sel, the entry
/// and C. With them, U, which includes abstract container Base, holding
/// N, and the containers derived from it, then C: X, where N is 1,
/// holding A and S, and Y, where N is 2, holding W and S.
///
/// # Returns
///
/// The XTCE document.
fn not_chosen() -> String {
    mission(
        r#"<ParameterTypeSet>
             <IntegerParameterType name="U8" signed="false">
               <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
             <EnumeratedParameterType name="Pick">
               <IntegerDataEncoding sizeInBits="8"/><EnumerationList>
                 <Enumeration value="1" label="A"/>
                 <Enumeration value="2" label="S"/>
               </EnumerationList></EnumeratedParameterType>
           </ParameterTypeSet>
           <ParameterSet><Parameter name="Sel" parameterTypeRef="Pick"/>
             <Parameter name="N" parameterTypeRef="U8"/>
             <Parameter name="A" parameterTypeRef="U8"/>
             <Parameter name="S" parameterTypeRef="U8"/>
             <Parameter name="W" parameterTypeRef="U8"/>
             <Parameter name="C" parameterTypeRef="U8"/></ParameterSet>
           <ContainerSet>
             <SequenceContainer name="P"><EntryList>
               <ParameterRefEntry parameterRef="Sel"/>
               <IndirectParameterRefEntry>
                 <ParameterInstance parameterRef="Sel"/>
               </IndirectParameterRefEntry>
               <ParameterRefEntry parameterRef="C"/>
             </EntryList></SequenceContainer>
             <SequenceContainer name="Base" abstract="true"><EntryList>
               <ParameterRefEntry parameterRef="N"/></EntryList>
             </SequenceContainer>
             <SequenceContainer name="X"><EntryList>
               <ParameterRefEntry parameterRef="A"/>
               <ParameterRefEntry parameterRef="S"/></EntryList>
               <BaseContainer containerRef="Base"><RestrictionCriteria>
                 <Comparison parameterRef="N" value="1"/>
               </RestrictionCriteria></BaseContainer>
             </SequenceContainer>
             <SequenceContainer name="Y"><EntryList>
               <ParameterRefEntry parameterRef="W"/>
               <ParameterRefEntry parameterRef="S"/></EntryList>
               <BaseContainer containerRef="Base"><RestrictionCriteria>
                 <Comparison parameterRef="N" value="2"/>
               </RestrictionCriteria></BaseContainer>
             </SequenceContainer>
             <SequenceContainer name="U"><EntryList>
               <ContainerRefEntry containerRef="Base"/>
               <ParameterRefEntry parameterRef="C"/>
             </EntryList></SequenceContainer>
           </ContainerSet>"#,
        "",
    )
}

/// Packs a container of [`not_chosen`] with the run-time codec, the
/// parameters given set.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `name` - The container's name.
/// * `set`  - Each parameter's name and value, Sel's as its label's value.
///
/// # Returns
///
/// The packet's bytes.
///
/// # Errors
///
/// What the codec says of the packet refused.
fn pack_not_chosen(
    m: &tcsxtce_parse::dynxtce::Mission,
    name: &str,
    set: &[(&str, i64)],
) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), &format!("/Sat/{name}")).unwrap();
    let mut store = m.store();
    for (name, v) in set {
        let s = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
        let d = match *name {
            "Sel" => Datum::Enum(i128::from(*v)),
            _ => Datum::Int(*v as i128),
        };
        store.set(s, d).unwrap();
    }
    let mut out = Buffer::with_capacity(16);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| m.describe(&e))
}

#[test]
fn a_value_for_a_parameter_not_chosen_is_refused_or_dropped() {
    // An IndirectParameterRefEntry's choices (undefined 97). The value of
    // the parameter Sel chooses is written by every reading.
    // An entry of a parameter elsewhere in the packet is a field of its
    // own in the run-time codec, with no slots, and so a value given for
    // the parameter is never written there.
    let text = not_chosen();
    for r in ["", "excluded-value:runtime-error", "excluded-value:ignore"] {
        let m = runtime(&text, r);
        let got = pack_not_chosen(&m, "P", &[("Sel", 1), ("A", 9), ("C", 7)]);
        assert_eq!(got, Ok(vec![1, 9, 7]), "{r}");
        let got = pack_not_chosen(&m, "P", &[("Sel", 2), ("S", 5), ("C", 7)]);
        assert_eq!(got, Ok(vec![2, 5, 7]), "{r}");
    }
    // A value given for one it didn't choose: refused by default, naming
    // the field, what chose which parameter instead and the reading that
    // drops it.
    let set = [("Sel", 2), ("A", 9), ("S", 5), ("C", 7)];
    for r in ["", "excluded-value:runtime-error"] {
        let m = runtime(&text, r);
        let got = pack_not_chosen(&m, "P", &set).unwrap_err();
        assert!(got.starts_with("A has a value"), "{r}: {got}");
        assert!(
            got.contains(
                "/Sat/Sel == S chose parameter /Sat/S for the \
                 IndirectParameterRefEntry"
            ),
            "{r}: {got}"
        );
        assert!(got.contains("excluded-value:ignore"), "{r}: {got}");
    }
    // Or dropped.
    let m = runtime(&text, "excluded-value:ignore");
    assert_eq!(pack_not_chosen(&m, "P", &set), Ok(vec![2, 5, 7]));
}

#[test]
fn a_value_for_a_derived_container_not_chosen_is_refused_or_dropped() {
    // The containers derived from an included abstract one (undefined
    // 97), laid over one another. Base's own N is always written. X's S
    // and Y's are one field, which the program sets once, and whichever
    // is chosen writes it.
    let text = not_chosen();
    for r in ["", "excluded-value:runtime-error", "excluded-value:ignore"] {
        let m = runtime(&text, r);
        let set = [("N", 1), ("A", 9), ("S", 5), ("C", 7)];
        let got = pack_not_chosen(&m, "U", &set);
        assert_eq!(got, Ok(vec![1, 9, 5, 7]), "{r}");
        let set = [("N", 2), ("W", 8), ("S", 5), ("C", 7)];
        let got = pack_not_chosen(&m, "U", &set);
        assert_eq!(got, Ok(vec![2, 8, 5, 7]), "{r}");
        let got = pack_not_chosen(&m, "U", &[("N", 3), ("C", 7)]);
        assert_eq!(got, Ok(vec![3, 7]), "{r}");
    }
    // A value given for one not chosen: refused by default.
    for r in ["", "excluded-value:runtime-error"] {
        let m = runtime(&text, r);
        let set = [("N", 1), ("A", 9), ("W", 8), ("S", 5), ("C", 7)];
        let got = pack_not_chosen(&m, "U", &set).unwrap_err();
        assert!(got.starts_with("W has a value"), "{r}: {got}");
        assert!(
            got.contains(
                "container /Sat/X, derived from abstract container \
                 /Sat/Base, was chosen instead of the one holding it, \
                 as its restriction criteria /Sat/N == 1 hold"
            ),
            "{r}: {got}"
        );
        assert!(got.contains("excluded-value:ignore"), "{r}: {got}");
        let set = [("N", 3), ("S", 5), ("C", 7)];
        let got = pack_not_chosen(&m, "U", &set).unwrap_err();
        assert!(got.starts_with("S has a value"), "{r}: {got}");
        assert!(
            got.contains(
                "no container derived from abstract container /Sat/Base \
                 was chosen"
            ),
            "{r}: {got}"
        );
    }
    // Or dropped.
    let m = runtime(&text, "excluded-value:ignore");
    let set = [("N", 1), ("A", 9), ("W", 8), ("S", 5), ("C", 7)];
    assert_eq!(pack_not_chosen(&m, "U", &set), Ok(vec![1, 9, 5, 7]));
    let set = [("N", 3), ("S", 5), ("C", 7)];
    assert_eq!(pack_not_chosen(&m, "U", &set), Ok(vec![3, 7]));
}

/// A mission whose U includes abstract container Base, holding N and W,
/// then C; X, derived from Base where N is 1, holds A and S, and Y, where N
/// is at least 1, holds A and, only where W is 1, S. Laid over one another,
/// X's and Y's A and S are one field each.
///
/// # Returns
///
/// The XTCE document.
fn written_elsewhere() -> String {
    telemetry(
        "",
        r#"<SequenceContainer name="Base" abstract="true"><EntryList>
             <ParameterRefEntry parameterRef="N"/>
             <ParameterRefEntry parameterRef="W"/></EntryList>
           </SequenceContainer>
           <SequenceContainer name="X"><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="S"/></EntryList>
             <BaseContainer containerRef="Base"><RestrictionCriteria>
               <Comparison parameterRef="N" value="1"/>
             </RestrictionCriteria></BaseContainer>
           </SequenceContainer>
           <SequenceContainer name="Y"><EntryList>
             <ParameterRefEntry parameterRef="A"/>
             <ParameterRefEntry parameterRef="S"><IncludeCondition>
               <Comparison parameterRef="W" value="1"/>
             </IncludeCondition></ParameterRefEntry></EntryList>
             <BaseContainer containerRef="Base"><RestrictionCriteria>
               <Comparison parameterRef="N" value="1"
                           comparisonOperator="&gt;="/>
             </RestrictionCriteria></BaseContainer>
           </SequenceContainer>
           <SequenceContainer name="U"><EntryList>
             <ContainerRefEntry containerRef="Base"/>
             <ParameterRefEntry parameterRef="C"/>
           </EntryList></SequenceContainer>"#,
    )
}

#[test]
fn a_value_another_entry_writes_is_not_refused() {
    // Undefined 97: Y's S is left out, as W isn't 1, but X, laid over Y,
    // writes S, so its value isn't lost and isn't refused. With N 2, X
    // isn't chosen, nothing writes S, and it is refused.
    let m = runtime(&written_elsewhere(), "");
    let set = [("N", 1), ("W", 0), ("A", 9), ("S", 5), ("C", 7)];
    assert_eq!(pack_not_chosen(&m, "U", &set), Ok(vec![1, 0, 0, 9, 5, 7]));
    let set = [("N", 2), ("W", 0), ("A", 9), ("S", 5), ("C", 7)];
    let got = pack_not_chosen(&m, "U", &set).unwrap_err();
    assert!(got.starts_with("S has a value"), "{got}");
    assert!(got.contains("include condition /Sat/W == 1"), "{got}");
}

/// A mission whose packet P holds N, then A only where N is 1, then a
/// container Q only where N is 2, holding S; A and S of types that may
/// have initialValues.
///
/// # Arguments
///
/// * `a` - A's attributes after its type.
/// * `s` - The attributes of S's type, after its name.
///
/// # Returns
///
/// The XTCE document.
fn left_out(a: &str, s: &str) -> String {
    mission(
        &format!(
            r#"<ParameterTypeSet>
              <IntegerParameterType name="U8" signed="false">
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              <IntegerParameterType name="S8" signed="false" {s}>
                <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
              </ParameterTypeSet>
            <ParameterSet><Parameter name="N" parameterTypeRef="U8"/>
              <Parameter name="A" parameterTypeRef="U8" {a}/>
              <Parameter name="S" parameterTypeRef="S8"/></ParameterSet>
            <ContainerSet><SequenceContainer name="Q"><EntryList>
              <ParameterRefEntry parameterRef="S"/></EntryList>
              </SequenceContainer>
            <SequenceContainer name="P"><EntryList>
              <ParameterRefEntry parameterRef="N"/>
              <ParameterRefEntry parameterRef="A"><IncludeCondition>
                <Comparison parameterRef="N" value="1"/>
              </IncludeCondition></ParameterRefEntry>
              <ContainerRefEntry containerRef="Q"><IncludeCondition>
                <Comparison parameterRef="N" value="2"/>
              </IncludeCondition></ContainerRefEntry>
            </EntryList></SequenceContainer></ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn an_initial_value_left_out_follows_absent_initial() {
    // Undefined 37: nothing says whether a packet that leaves A out gives
    // it no value or its initialValue.
    let own = left_out(r#"initialValue="5""#, "");
    assert_rejects(&own, &left_out("", ""), "absent-initial:reject");
    let got = resolved(&own, "absent-initial:reject").unwrap_err();
    assert!(got.contains("container /Sat/P"), "{got}");
    assert!(
        got.contains("parameter /Sat/A, which has an initialValue"),
        "{got}"
    );
    assert!(got.contains("(undefined 37)"), "{got}");
    // So is the type's initialValue of one in a container a condition
    // includes.
    let typed = left_out("", r#"initialValue="6""#);
    assert_rejected(&typed, "absent-initial:reject");
    // absent: a packet that leaves A out gives it no value; the store of
    // current values keeps the one it had, A's initialValue until a packet
    // gives one.
    let m = runtime(&own, "absent-initial:absent");
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let a = m.parameter(m.top(), "/Sat/A").unwrap();
    let mut store = m.store();
    let mut scratch = m.scratch();
    m.unpack(p, &[0], &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(a), Some(Datum::Int(5)));
    m.unpack(p, &[1, 9], &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    m.unpack(p, &[0], &mut scratch).unwrap();
    store.commit(&scratch).unwrap();
    assert_eq!(store.get(a), Some(Datum::Int(9)));
}

// --- NextContainer in telemetry --------------------------------------------

/// Hdr, a packet of its own with A; Kid, derived from it where A is 1,
/// with C; and Fol, derived from it where A is 2, with S, and naming Kid
/// as its NextContainer when `next` is true.
///
/// # Arguments
///
/// * `next` - Whether Fol's RestrictionCriteria has the NextContainer.
///
/// # Returns
///
/// The XTCE document.
fn followed(next: bool) -> String {
    let nc = if next {
        r#"<NextContainer containerRef="Kid"/>"#
    } else {
        ""
    };
    telemetry(
        "",
        &format!(
            r#"<SequenceContainer name="Hdr"><EntryList>
              <ParameterRefEntry parameterRef="A"/></EntryList>
            </SequenceContainer>
            <SequenceContainer name="Kid"><EntryList>
              <ParameterRefEntry parameterRef="C"/></EntryList>
              <BaseContainer containerRef="Hdr"><RestrictionCriteria>
                <Comparison parameterRef="A" value="1"/>
              </RestrictionCriteria></BaseContainer></SequenceContainer>
            <SequenceContainer name="Fol"><EntryList>
              <ParameterRefEntry parameterRef="S"/></EntryList>
              <BaseContainer containerRef="Hdr"><RestrictionCriteria>
                <Comparison parameterRef="A" value="2"/>{nc}
              </RestrictionCriteria></BaseContainer></SequenceContainer>"#
        ),
    )
}

#[test]
fn next_container_readings_are_listed() {
    let is = ISSUES
        .iter()
        .find(|i| i.tag == "next-container")
        .expect("next-container is an issue");
    assert_eq!(is.resolutions, ["reject", "direct-only"]);
    // tcs-xtce 0 read it as direct-only, with no choice.
    assert_eq!(is.versions, ["direct-only"]);
}

#[test]
fn a_telemetry_next_container_is_rejected_by_default() {
    // Contradictory 18: which packet must follow, and what happens when
    // another does, are unsaid.
    assert_rejects(&followed(true), &followed(false), "next-container:reject");
    // This version's defaults name next-container itself; Hdr's packet
    // of its own is another issue's, read as tcs-xtce 0 read it.
    let opts = Options::current("non-abstract-base:derived");
    let Err(e) = try_compile_with(&[&followed(true)], &opts) else {
        panic!("a NextContainer was taken by default");
    };
    let got = e.render(Spelling::CommandLine);
    assert!(got.contains("next-container:reject rejects it"), "{got}");
    assert!(got.contains("container /Sat/Fol"), "{got}");
    assert!(got.contains("a NextContainer"), "{got}");
    assert!(got.contains("naming Kid"), "{got}");
    assert!(got.contains("(contradictory 18)"), "{got}");
    assert!(got.contains("leave the NextContainer out"), "{got}");
    assert!(got.contains("its other resolution, direct-only"), "{got}");
}

#[test]
fn a_telemetry_next_container_under_direct_only() {
    let m = runtime(&followed(true), "next-container:direct-only");
    let hdr = m.container(m.top(), "/Sat/Hdr").unwrap();
    let kid = m.container(m.top(), "/Sat/Kid").unwrap();
    let mut scratch = m.scratch();
    // Through the base, A of 1 is Kid, but A of 2 is Hdr, not Fol.
    assert_eq!(m.classify(hdr, &[1, 7], &mut scratch).unwrap(), kid);
    assert_eq!(m.classify(hdr, &[2], &mut scratch).unwrap(), hdr);
    // Fol is decoded when asked for by name.
    assert_eq!(round_trip(&m, "/Sat/Fol", false, &[2, 9]).unwrap(), [2, 9]);
}

#[test]
fn a_rate_whose_bounds_are_out_of_order_is_refused() {
    // Incomplete 39, rate-bounds-order, whose only resolution is reject
    // (the user, 2026-12-22, suite Q202), as the suite's
    // named-rate-bounds-order has it, in a DefaultRateInStream or a
    // RateInStream, of a telemetry container or a command's.
    let tm = |rates: &str| {
        telemetry(
            "",
            &format!(
                r#"<SequenceContainer name="P">{rates}<EntryList>
                <ParameterRefEntry parameterRef="A"/></EntryList>
                </SequenceContainer>"#
            ),
        )
    };
    let tc = |rates: &str| {
        mission(
            "",
            &format!(
                r#"{U8_ARG}<MetaCommandSet><MetaCommand name="C">
                <ArgumentList><Argument name="a" argumentTypeRef="U8"/>
                </ArgumentList><CommandContainer name="CC">{rates}
                <EntryList><ArgumentRefEntry argumentRef="a"/></EntryList>
                </CommandContainer></MetaCommand></MetaCommandSet>"#
            ),
        )
    };
    let default = r#"<DefaultRateInStream minimumValue="2"
        maximumValue="1"/>"#;
    let named = r#"<RateInStreamSet><RateInStream streamRef="S"
        minimumValue="2" maximumValue="1.5"/></RateInStreamSet>"#;
    for (text, what) in [
        (tm(default), "its DefaultRateInStream has minimumValue 2.0"),
        (tm(named), "its RateInStream has minimumValue 2.0"),
        (tc(default), "its DefaultRateInStream has minimumValue 2.0"),
    ] {
        let e = resolved(&text, "").unwrap_err();
        xtce::assert_reject_only(&e, "rate-bounds-order");
        assert!(e.contains(what), "{e}");
        assert!(e.contains("(incomplete 39)"), "{e}");
        // tcs-xtce 0's pins refuse it too: it has no other reading.
        let pinned = try_compile_with(&[&text], &Options::default());
        assert!(pinned.is_err(), "{what}");
    }
    // Bounds in order, equal, or one alone are read, as nothing else
    // reads them.
    for rates in [
        r#"<DefaultRateInStream minimumValue="1" maximumValue="2"/>"#,
        r#"<DefaultRateInStream minimumValue="1" maximumValue="1"/>"#,
        r#"<DefaultRateInStream minimumValue="2"/>"#,
    ] {
        resolved(&tm(rates), "").unwrap();
        resolved(&tc(rates), "").unwrap();
    }
}

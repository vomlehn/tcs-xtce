//! Tests of the SizeInBits of the containers a command's container
//! extends and of the one it inherits: a base's size pads its part of a
//! command only as `--resolve-open base-size-pads` says (the user's
//! decisions Q-dp-26, 2027-01-01, and Q-dp-27, 2027-01-02), and a
//! CommandContainer without a BinaryEncoding has the size of the
//! container it extends, as the Element Description's Table 4-19 says
//! (660.1-G-2, p. 4-153, and 4.4.5.2.3.4 c) and 4.4.5.2.4.9), read as
//! `--resolve-open inherited-size` says (ambiguous 9).

mod xtce;

use xtce::{mission, resolved, round_trip, runtime};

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

/// The commands of the tests: B, whose container BC holds X; D, extending
/// B, whose container DC extends BC with Y; E, extending B with no
/// container of its own; P, whose container includes DC; S, whose
/// container extends Head, a container of the CommandContainerSet
/// holding K, with X; and Q, whose container includes SC. Each argument
/// and K are 8 bits.
///
/// # Arguments
///
/// * `bc`   - BC's BinaryEncoding, or nothing for none.
/// * `dc`   - DC's BinaryEncoding, or nothing for none.
/// * `head` - Head's BinaryEncoding, or nothing for none.
/// * `sc`   - SC's BinaryEncoding, or nothing for none.
///
/// # Returns
///
/// The XTCE document.
fn commands(bc: &str, dc: &str, head: &str, sc: &str) -> String {
    mission(
        "",
        &format!(
            r#"<ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet><Parameter name="K" parameterTypeRef="U8"/>
        </ParameterSet>
        <ArgumentTypeSet>
          <IntegerArgumentType name="A8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerArgumentType>
        </ArgumentTypeSet>
        <MetaCommandSet>
          <MetaCommand name="B">
            <ArgumentList><Argument name="X" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="BC">{bc}<EntryList>
              <ArgumentRefEntry argumentRef="X"/></EntryList>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="D"><BaseMetaCommand metaCommandRef="B"/>
            <ArgumentList><Argument name="Y" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="DC">{dc}<EntryList>
              <ArgumentRefEntry argumentRef="Y"/></EntryList>
              <BaseContainer containerRef="BC"/>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="E"><BaseMetaCommand metaCommandRef="B"/>
          </MetaCommand>
          <MetaCommand name="P">
            <CommandContainer name="PC"><EntryList>
              <ContainerRefEntry containerRef="DC"/></EntryList>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="S">
            <ArgumentList><Argument name="X" argumentTypeRef="A8"/>
            </ArgumentList>
            <CommandContainer name="SC">{sc}<EntryList>
              <ArgumentRefEntry argumentRef="X"/></EntryList>
              <BaseContainer containerRef="Head"/>
            </CommandContainer>
          </MetaCommand>
          <MetaCommand name="Q">
            <CommandContainer name="QC"><EntryList>
              <ContainerRefEntry containerRef="SC"/></EntryList>
            </CommandContainer>
          </MetaCommand>
        </MetaCommandSet>
        <CommandContainerSet>
          <CommandContainer name="Head">{head}<EntryList>
            <ParameterRefEntry parameterRef="K"/></EntryList>
          </CommandContainer>
        </CommandContainerSet>"#
        ),
    )
}

/// Asserts that the run-time codec decodes each command's packet and
/// encodes it again unchanged.
///
/// # Arguments
///
/// * `doc`     - The XTCE document.
/// * `flags`   - The `--resolve-open` value, after tcs-xtce 0's defaults.
/// * `packets` - Each command's name and packet.
///
/// # Panics
///
/// If a packet isn't taken, or comes back otherwise.
fn assert_packets(doc: &str, flags: &str, packets: &[(&str, &[u8])]) {
    let m = runtime(doc, flags);
    for (name, data) in packets {
        let got = round_trip(&m, &format!("/Sat/{name}"), true, data);
        assert_eq!(got.as_deref(), Ok(*data), "{flags}: {name}");
    }
}

/// Asserts that `base-size-pads:reject` refuses a document, naming the
/// point and the readings that take it.
///
/// # Arguments
///
/// * `doc` - The XTCE document.
///
/// # Panics
///
/// If the document is taken, or the message says something else.
fn assert_base_pads_rejected(doc: &str) {
    let got = resolved(doc, "base-size-pads:reject").unwrap_err();
    assert!(got.contains("base-size-pads:reject rejects it"), "{got}");
    assert!(got.contains("resolutions, not-padded, padded"), "{got}");
    assert!(got.contains("Q-dp-27"), "{got}");
}

#[test]
fn a_base_meta_commands_size_does_not_pad_its_part() {
    // Q-dp-27: BC's 32 bits count only where B is the packet; D's own 16
    // count Y alone, from where X ends.
    let doc = commands(&sized(32), &sized(16), "", "");
    assert_packets(
        &doc,
        "base-size-pads:not-padded",
        &[("B", &[1, 0, 0, 0]), ("D", &[1, 2, 0])],
    );
}

#[test]
fn a_base_meta_commands_size_is_its_packet_without_a_container() {
    // E has no CommandContainer of its own: its packet is BC, padded to
    // BC's size, whatever extends BC.
    let doc = commands(&sized(32), &sized(16), "", "");
    for flags in ["base-size-pads:not-padded", "base-size-pads:padded"] {
        assert_packets(&doc, flags, &[("E", &[1, 0, 0, 0])]);
    }
}

#[test]
fn a_base_meta_commands_size_pads_its_part_when_padded() {
    // As tcs-xtce 0 read it, which its pin gives.
    let doc = commands(&sized(32), &sized(16), "", "");
    for flags in ["base-size-pads:padded", "base-size-pads:tcsxtce-0"] {
        assert_packets(
            &doc,
            flags,
            &[("B", &[1, 0, 0, 0]), ("D", &[1, 0, 0, 0, 2, 0])],
        );
    }
}

#[test]
fn a_base_meta_commands_size_that_would_pad_is_rejected() {
    assert_base_pads_rejected(&commands(&sized(32), &sized(16), "", ""));
}

#[test]
fn a_base_meta_commands_filled_size_is_not_rejected() {
    // BC's 8 bits are X's alone: no reading pads D's packet, so none is
    // refused.
    let doc = commands(&sized(8), &sized(16), "", "");
    resolved(&doc, "base-size-pads:reject").unwrap();
    assert_packets(&doc, "base-size-pads:reject", &[("D", &[1, 2, 0])]);
}

#[test]
fn an_extended_containers_size_does_not_pad_its_part() {
    // Q-dp-27: Head's 32 bits don't pad K in S's command; SC's own 16
    // count X alone.
    let doc = commands("", "", &sized(32), &sized(16));
    assert_packets(&doc, "base-size-pads:not-padded", &[("S", &[7, 1, 0])]);
    assert_packets(
        &doc,
        "base-size-pads:padded",
        &[("S", &[7, 0, 0, 0, 1, 0])],
    );
    assert_base_pads_rejected(&doc);
}

#[test]
fn an_included_containers_base_does_not_pad_its_part() {
    // P includes DC: BC's 32 bits don't pad X there, and DC's 16 count Y.
    let doc = commands(&sized(32), &sized(16), "", "");
    assert_packets(&doc, "base-size-pads:not-padded", &[("P", &[1, 2, 0])]);
    assert_packets(
        &doc,
        "base-size-pads:padded",
        &[("P", &[1, 0, 0, 0, 2, 0])],
    );
    // Q includes SC, which extends Head.
    let doc = commands("", "", &sized(32), &sized(16));
    assert_packets(&doc, "base-size-pads:not-padded", &[("Q", &[7, 1, 0])]);
    assert_packets(
        &doc,
        "base-size-pads:padded",
        &[("Q", &[7, 0, 0, 0, 1, 0])],
    );
}

#[test]
fn a_command_container_inherits_its_base_meta_commands_size() {
    // Table 4-19, by 4.4.5.2.3.4 c) and 4.4.5.2.4.9: DC, with no
    // BinaryEncoding, has BC's 32 bits, read as inherited-size says.
    let doc = commands(&sized(32), "", "", "");
    let err = resolved(&doc, "inherited-size:reject").unwrap_err();
    assert!(err.contains("inherited-size:reject rejects it"), "{err}");
    assert!(err.contains("meta-command /Sat/D"), "{err}");
    let pads = "base-size-pads:not-padded";
    // Its own entries, Y, padded to 32 bits from their start.
    assert_packets(
        &doc,
        &format!("{pads},inherited-size:inherit-literally"),
        &[("D", &[1, 2, 0, 0, 0])],
    );
    // None.
    assert_packets(
        &doc,
        &format!("{pads},inherited-size:not-inherited"),
        &[("D", &[1, 2])],
    );
    // The whole command, X too: a command's container is its packet.
    assert_packets(
        &doc,
        &format!("{pads},inherited-size:whole-packet"),
        &[("D", &[1, 2, 0, 0])],
    );
}

#[test]
fn a_command_container_inherits_an_extended_containers_size() {
    // SC, with no BinaryEncoding, has Head's 32 bits.
    let doc = commands("", "", &sized(32), "");
    let err = resolved(&doc, "inherited-size:reject").unwrap_err();
    assert!(err.contains("inherited-size:reject rejects it"), "{err}");
    let pads = "base-size-pads:not-padded";
    for (reading, s) in [
        ("inherit-literally", &[7u8, 1, 0, 0, 0][..]),
        ("not-inherited", &[7, 1][..]),
        ("whole-packet", &[7, 1, 0, 0][..]),
    ] {
        assert_packets(
            &doc,
            &format!("{pads},inherited-size:{reading}"),
            &[("S", s)],
        );
    }
}

#[test]
fn an_included_command_container_inherits_its_bases_size() {
    // DC, which P includes, has BC's 32 bits: its own Y under
    // inherit-literally; none under not-inherited, nor under whole-packet,
    // as DC isn't P's packet (Q-dp-25).
    let doc = commands(&sized(32), "", "", "");
    let err = resolved(&doc, "inherited-size:reject").unwrap_err();
    assert!(err.contains("inherited-size:reject rejects it"), "{err}");
    let pads = "base-size-pads:not-padded";
    for (reading, p) in [
        ("inherit-literally", &[1u8, 2, 0, 0, 0][..]),
        ("not-inherited", &[1, 2][..]),
        ("whole-packet", &[1, 2][..]),
    ] {
        assert_packets(
            &doc,
            &format!("{pads},inherited-size:{reading}"),
            &[("P", p)],
        );
    }
}

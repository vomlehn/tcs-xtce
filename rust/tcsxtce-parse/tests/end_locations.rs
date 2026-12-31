//! Checks, through the run-time codec, the `--resolve-open` choices for
//! entries located from the end of their container where XTCE leaves
//! that undefined (undefined 28), and for entries located from the next
//! entry whose size varies (undefined 55), and entries located from the
//! next entry where values give the distance or the next entry is
//! located some other way.

mod xtce;

use tcsxtce_parse::buffer::Buffer;
use tcsxtce_parse::dynxtce::numbered;
use tcsxtce_parse::dynxtce::{Datum, Mission, Options, RunError};
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::setting::Spelling;
use xtce::mission;

/// Gives a mission whose packet P holds `entries`, with parameters N, A,
/// B and D of 8 bits, Text, a string ended by a zero byte, and Blob,
/// binary data of as many bits as N gives, and abstract containers: Rec
/// of Text then B, B located from Rec's end; Sized of A, as many bits as
/// N gives; and Pair of A then Blob.
///
/// # Arguments
///
/// * `entries` - The XML of P's entries.
///
/// # Returns
///
/// The XTCE document.
fn doc(entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <StringParameterType name="S"><StringDataEncoding>
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar></Variable>
            </StringDataEncoding></StringParameterType>
          <BinaryParameterType name="Bits"><BinaryDataEncoding>
            <SizeInBits><DynamicValue>
              <ParameterInstanceRef parameterRef="N"/>
            </DynamicValue></SizeInBits></BinaryDataEncoding>
          </BinaryParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="D" parameterTypeRef="U8"/>
          <Parameter name="Text" parameterTypeRef="S"/>
          <Parameter name="Blob" parameterTypeRef="Bits"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{entries}
          </EntryList></SequenceContainer>
          <SequenceContainer name="Rec" abstract="true"><EntryList>
            <ParameterRefEntry parameterRef="Text"/>
            <ParameterRefEntry parameterRef="B">
              <LocationInContainerInBits referenceLocation="containerEnd">
              <FixedValue>0</FixedValue></LocationInContainerInBits>
            </ParameterRefEntry>
          </EntryList></SequenceContainer>
          <SequenceContainer name="Sized" abstract="true"><BinaryEncoding>
            <SizeInBits><DynamicValue>
              <ParameterInstanceRef parameterRef="N"/>
            </DynamicValue></SizeInBits></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="A"/>
          </EntryList></SequenceContainer>
          <SequenceContainer name="Pair" abstract="true"><EntryList>
            <ParameterRefEntry parameterRef="A"/>
            <ParameterRefEntry parameterRef="Blob"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Gives a ParameterRefEntry located from its container's end.
///
/// # Arguments
///
/// * `name` - The parameter.
/// * `bits` - The bits from the end.
///
/// # Returns
///
/// The entry's XML.
fn from_end(name: &str, bits: i64) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}">"#)
        + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
        + &format!("<FixedValue>{bits}</FixedValue>")
        + "</LocationInContainerInBits></ParameterRefEntry>"
}

/// Gives a ParameterRefEntry located from the start of its container or
/// from the next entry.
///
/// # Arguments
///
/// * `name`      - The parameter.
/// * `reference` - `containerStart`, `nextEntry` or `previousEntry`.
/// * `bits`      - The bits from there.
///
/// # Returns
///
/// The entry's XML.
fn located(name: &str, reference: &str, bits: i64) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}">"#)
        + &format!(
            r#"<LocationInContainerInBits referenceLocation="{reference}">"#
        )
        + &format!("<FixedValue>{bits}</FixedValue>")
        + "</LocationInContainerInBits></ParameterRefEntry>"
}

/// Gives a ParameterRefEntry located as many bits from somewhere as N
/// gives.
///
/// # Arguments
///
/// * `name`      - The parameter.
/// * `reference` - Where from: `previousEntry`, `nextEntry` and so on.
///
/// # Returns
///
/// The entry's XML.
fn by_n(name: &str, reference: &str) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}">"#)
        + &format!(
            r#"<LocationInContainerInBits referenceLocation="{reference}">"#
        )
        + &xtce::dynamic("N")
        + "</LocationInContainerInBits></ParameterRefEntry>"
}

/// Gives a ContainerRefEntry located from the next entry, no bits before
/// it.
///
/// # Arguments
///
/// * `name` - The container.
///
/// # Returns
///
/// The entry's XML.
fn container_before_next(name: &str) -> String {
    format!(r#"<ContainerRefEntry containerRef="{name}">"#)
        + r#"<LocationInContainerInBits referenceLocation="nextEntry">"#
        + "<FixedValue>0</FixedValue>"
        + "</LocationInContainerInBits></ContainerRefEntry>"
}

/// Reads a mission with `--resolve-open` choices.
///
/// # Arguments
///
/// * `text`    - The document.
/// * `resolve` - The choices.
///
/// # Returns
///
/// The mission.
///
/// # Errors
///
/// The error's text, or the unsupported constructs joined, when the
/// mission can't be read.
fn read(text: &str, resolve: &str) -> Result<Mission, String> {
    let opts = Options {
        // tcs-xtce 0's defaults, which these tests were written for.
        resolve: Resolutions::parse(xtce::given(["all:tcsxtce-0", resolve]))
            .unwrap(),
        ..Options::default()
    };
    let m = Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
        .map_err(|e| e.render(Spelling::CommandLine))?;
    match m.unsupported() {
        u if u.is_empty() => Ok(m),
        u => Err(u.join("; ")),
    }
}

/// Decodes P from `data`, then encodes what was decoded.
///
/// # Arguments
///
/// * `m`    - The mission.
/// * `data` - The packet.
/// * `name` - A parameter to give the value of.
///
/// # Returns
///
/// The parameter's value and the encoded packet.
///
/// # Errors
///
/// The decoding error, when P doesn't decode.
fn round_trip(
    m: &Mission,
    data: &[u8],
    name: &str,
) -> Result<(Option<String>, Vec<u8>), RunError> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let x = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
    let mut scratch = m.scratch();
    m.unpack(p, data, &mut scratch)?;
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let got = store.get(x).map(|d| match d {
        Datum::Str(s) => s.to_string(),
        d => format!("{d:?}"),
    });
    let mut out = Buffer::with_capacity(16);
    let packed = m.pack(p, &store, &mut out).unwrap().to_vec();
    Ok((got, packed))
}

#[test]
fn an_entry_sized_only_by_decoding_after_the_previous_one() {
    let text = doc(&(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + &from_end("Text", 8)));
    let why = read(&text, "").unwrap_err();
    assert!(why.contains("end-self-sized:after-previous"), "{why}");
    let m = read(&text, "end-self-sized:after-previous").unwrap();
    // Text follows N and ends a byte before the packet's end.
    let data = [1, b'h', b'i', 0, 0];
    let (got, packed) = round_trip(&m, &data, "Text").unwrap();
    assert_eq!(got.as_deref(), Some("hi"));
    assert_eq!(packed, data);
    // Text ends after that place.
    let late = [1, b'h', b'i', 0];
    let e = round_trip(&m, &late, "Text").unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
}

#[test]
fn the_end_of_an_included_container_without_a_size_is_the_packets() {
    let text = doc(r#"<ContainerRefEntry containerRef="Rec"/>"#);
    let why = read(&text, "").unwrap_err();
    assert!(why.contains("end-unsized-container:packet-end"), "{why}");
    let m = read(&text, "end-unsized-container:packet-end").unwrap();
    let data = [b'h', 0, 0x33];
    let (got, packed) = round_trip(&m, &data, "B").unwrap();
    assert_eq!(got.as_deref(), Some("Int(51)"));
    assert_eq!(packed, data);
}

#[test]
fn entries_after_one_located_from_the_end_fit_before_it() {
    let text = doc(&(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + &from_end("B", 16)
        + r#"<ParameterRefEntry parameterRef="A"/>"#));
    let why = read(&text, "").unwrap_err();
    assert!(why.contains("is not its last"), "{why}");
    let m = read(&text, "end-not-last:fit").unwrap();
    // B ends 16 bits before the end; A takes 8 of them, and 8 are padding.
    let data = [1, 0x22, 0x33, 0];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(51)"));
    assert_eq!(packed, data);
    // A packet one byte shorter leaves A no room unless, under
    // overlap:overwrite, B is read again over N: see
    // an_entry_from_the_packets_end_overlaps_as_overlap_says.
    let m = read(&text, "end-not-last:fit,overlap:runtime-error").unwrap();
    let e = round_trip(&m, &data[..3], "A").unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
}

/// Gives a mission whose packet P holds `entries`, with parameters N, A,
/// B and D of 8 bits and Text, a string ended by a zero byte, and no other
/// container: [`doc`]'s Rec, an entry
/// located from its end after another, is refused under overlap:reject.
///
/// # Arguments
///
/// * `entries` - The XML of P's entries.
///
/// # Returns
///
/// The XTCE document.
fn bytes_doc(entries: &str) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <StringParameterType name="S"><StringDataEncoding>
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar></Variable>
            </StringDataEncoding></StringParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="D" parameterTypeRef="U8"/>
          <Parameter name="Text" parameterTypeRef="S"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>{entries}
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

/// Gives the mission of
/// [`entries_after_one_located_from_the_end_fit_before_it`]: N, then B
/// ending 16 bits before the packet's end, then A.
///
/// # Returns
///
/// The XTCE document.
fn fitted_doc() -> String {
    bytes_doc(
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + &from_end("B", 16)
            + r#"<ParameterRefEntry parameterRef="A"/>"#),
    )
}

/// Decodes P from `data` and gives the values of N, B and A, then encodes
/// them.
///
/// # Arguments
///
/// * `m`    - The mission of [`fitted_doc`].
/// * `data` - The packet.
///
/// # Returns
///
/// The values, and the packet encoded from them.
///
/// # Errors
///
/// The decoding error, when P doesn't decode.
fn fitted(
    m: &Mission,
    data: &[u8],
) -> Result<([String; 3], Vec<u8>), RunError> {
    let mut got: [String; 3] = Default::default();
    let mut packed = Vec::new();
    for (i, name) in ["N", "B", "A"].into_iter().enumerate() {
        let (v, p) = round_trip(m, data, name)?;
        got[i] = v.unwrap_or_default();
        packed = p;
    }
    Ok((got, packed))
}

#[test]
fn an_entry_from_the_packets_end_overlaps_as_overlap_says() {
    // Under end-not-last:fit, decoding places B back from the packet's
    // real end, and encoding lays it out after N, the packet ending the
    // 16 bits after B that A fits in (the user, 2026-12-27). In a packet
    // too short for both, B lies over N: overlap decides.
    let text = fitted_doc();
    let short = [1, 0x22, 0x33];
    // reject can't rule that out from the document, so refuses it.
    let why = read(&text, "end-not-last:fit,overlap:reject").unwrap_err();
    assert!(why.contains("overlap:reject rejects it"), "{why}");
    assert!(
        why.contains(
            "container /Sat/P: an entry in it is located a fixed distance \
             from the end of the packet, whose size varies, with bits \
             placed before it"
        ),
        "{why}"
    );
    // runtime-error fails on such a packet, not on one long enough.
    let m = read(&text, "end-not-last:fit,overlap:runtime-error").unwrap();
    let e = fitted(&m, &short).unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
    let (got, packed) = fitted(&m, &[1, 0x22, 0x33, 0]).unwrap();
    assert_eq!(got, ["Int(1)", "Int(34)", "Int(51)"]);
    assert_eq!(packed, [1, 0x22, 0x33, 0]);
    // overwrite reads N's bits again as B; encoding then lays B out after
    // N, where decoding finds it again.
    let m = read(&text, "end-not-last:fit,overlap:overwrite").unwrap();
    let (got, packed) = fitted(&m, &short).unwrap();
    assert_eq!(got, ["Int(1)", "Int(1)", "Int(34)"]);
    assert_eq!(packed, [1, 1, 0x22, 0]);
    let (again, repacked) = fitted(&m, &packed).unwrap();
    assert_eq!(again, got);
    assert_eq!(repacked, packed);
}

#[test]
fn an_entry_from_the_packets_end_with_nothing_before_it_cant_overlap() {
    // As the packet's first entry it lies over nothing, whatever its
    // size, and overlap:reject takes it; as the last, with N before it,
    // it is refused as under end-not-last:fit.
    let first = bytes_doc(
        &(from_end("B", 8) + r#"<ParameterRefEntry parameterRef="A"/>"#),
    );
    read(&first, "end-not-last:fit,overlap:reject").unwrap();
    let last = bytes_doc(
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + &from_end("B", 0)),
    );
    let why = read(&last, "overlap:reject").unwrap_err();
    assert!(why.contains("container /Sat/P: an entry in it is"), "{why}");
    assert!(why.contains("overlap:reject rejects it"), "{why}");
    // Under end-self-sized:after-previous the place only checks that the
    // entry ended in time, which fails at run time under every reading.
    let text = bytes_doc(
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + &from_end("Text", 8)),
    );
    read(&text, "end-self-sized:after-previous,overlap:reject").unwrap();
}

#[test]
fn an_entry_a_value_places_from_the_packets_end_fails_on_overlap() {
    // B ends as many bits before the packet's end as N gives. overlap
    // doesn't cover a place a value gives (the user's decision Q-333-1,
    // 2026-12-27), so no reading of it refuses the document; a packet
    // that puts B back over N fails with BadPosition under every one of
    // them, overwrite reading nothing again.
    let text = bytes_doc(
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + &by_n("B", "containerEnd")),
    );
    for overlap in ["reject", "overwrite", "runtime-error"] {
        let m = read(&text, &format!("overlap:{overlap}")).unwrap();
        let data = [8, 0x22, 0];
        let (got, packed) = round_trip(&m, &data, "B").unwrap();
        assert_eq!(got.as_deref(), Some("Int(34)"), "{overlap}");
        assert_eq!(packed, data, "{overlap}");
        let e = round_trip(&m, &[8, 0x22], "B").unwrap_err();
        assert!(format!("{e:?}").contains("BadPosition"), "{overlap}: {e:?}");
    }
}

#[test]
fn bits_around_an_entry_from_the_packets_end_are_unused_bits() {
    // A gap before B, or bits after A that it doesn't fill, are bits no
    // entry occupies: unused-bits decides.
    let text = fitted_doc();
    let why = read(&text, "end-not-last:fit,unused-bits:reject").unwrap_err();
    assert!(why.contains("unused-bits:reject rejects it"), "{why}");
    let checked = "end-not-last:fit,unused-bits:must-be-zero";
    let m = read(&text, checked).unwrap();
    assert!(fitted(&m, &[1, 0x22, 0x33, 0]).is_ok());
    for bad in [[1, 0x22, 0x33, 0x44].as_slice(), &[1, 9, 0x22, 0x33, 0]] {
        let e = fitted(&m, bad).unwrap_err();
        assert!(format!("{e:?}").contains("Unused"), "{bad:?}: {e:?}");
    }
    let m = read(&text, "end-not-last:fit,unused-bits:unchecked").unwrap();
    let (got, packed) = fitted(&m, &[1, 9, 0x22, 0x33, 0x44]).unwrap();
    assert_eq!(got, ["Int(1)", "Int(34)", "Int(51)"]);
    assert_eq!(packed, [1, 0x22, 0x33, 0]);
}

#[test]
fn an_entry_from_the_packets_end_in_a_repeated_container_is_refused() {
    // Each copy of Rec would place B on the packet's last byte.
    let text = doc(r#"<ContainerRefEntry containerRef="Rec">
        <RepeatEntry><Count><FixedValue>2</FixedValue></Count>
        </RepeatEntry></ContainerRefEntry>"#);
    // S, a terminated string, is read as tcs-xtce 0 read it.
    let opts = Options {
        resolve: Resolutions::parse([
            "end-unsized-container:packet-end,string-size-includes:counted-in",
        ])
        .unwrap(),
        ..Options::default()
    };
    // Refused as invalid, so the mission is not read at all, rather
    // than read with P listed as unsupported.
    let Err(e) = Mission::read_from_opts(numbered([text.as_bytes()]), &opts)
    else {
        panic!("read, where it should be refused as invalid");
    };
    let e = e.render(Spelling::CommandLine);
    assert!(
        e.contains("every copy would place it on the same bits"),
        "{e}"
    );
}

#[test]
fn an_entry_sized_by_a_value_goes_back_from_the_next_entry() {
    let text = doc(&(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + &located("Blob", "nextEntry", 0)
        + &located("B", "containerStart", 32)));
    let m = read(&text, "").unwrap();
    // Blob, 16 bits as N says, ends at bit 32, where B starts.
    let data = [16, 0, 0xbb, 0xcc, 0x33];
    let (got, packed) = round_trip(&m, &data, "B").unwrap();
    assert_eq!(got.as_deref(), Some("Int(51)"));
    assert_eq!(packed, data);
    let (blob, _) = round_trip(&m, &data, "Blob").unwrap();
    assert!(blob.unwrap().contains("187, 204"), "Blob is BB CC");
    // Too big a Blob would start before the bits already read.
    assert!(round_trip(&m, &[32, 0, 0, 0, 0x33], "B").is_err());
}

#[test]
fn a_self_sized_entry_before_the_next_is_read_on_request() {
    let text = doc(&(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + &located("Text", "nextEntry", 8)
        + &located("B", "containerStart", 48)));
    let why = read(&text, "").unwrap_err();
    assert!(why.contains("next-self-sized:after-previous"), "{why}");
    let m = read(&text, "next-self-sized:after-previous").unwrap();
    // Text follows N, and ends with 8 bits to spare before B at bit 48.
    let data = [1, b'h', b'i', 0, 0, 0, 0x33];
    let (got, packed) = round_trip(&m, &data, "Text").unwrap();
    assert_eq!(got.as_deref(), Some("hi"));
    assert_eq!(packed, data);
    // A Text that leaves no 8 bits before B is refused.
    let late = [1, b'h', b'i', b'y', b'a', 0, 0x33];
    let e = round_trip(&m, &late, "Text").unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
}

/// The start of the refusal of an entry located from the next entry
/// whose next entry has no fixed address of its own, as 660.1-G-2
/// 5.3.2.2.5 requires one (the user's decision Q215, 2026-12-22).
const NO_FIXED: &str = "an entry located from the next entry \
    (referenceLocation=\"nextEntry\"), where the next entry has no fixed \
    address of its own";

#[test]
fn a_self_sized_entry_before_one_that_follows_it_is_refused() {
    // B follows Text with no location of its own, so Text's location has
    // nothing fixed to count back from: refused under every reading of
    // next-self-sized (undefined 55). tcs-xtce read the 8 bits as the gap
    // between them before.
    let text = doc(&(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
        + &located("Text", "nextEntry", 8)
        + r#"<ParameterRefEntry parameterRef="B"/>"#));
    for reading in ["next-self-sized:reject", "next-self-sized:after-previous"]
    {
        let why = read(&text, reading).unwrap_err();
        assert!(why.contains(NO_FIXED), "{reading}: {why}");
    }
}

#[test]
fn a_next_entry_location_is_warned_of() {
    let text = doc(&(located("A", "nextEntry", 0)
        + &located("N", "containerStart", 8)
        + &located("B", "nextEntry", 0)
        + &located("D", "containerStart", 24)));
    let m = read(&text, "").unwrap();
    let w: Vec<_> = m
        .warnings()
        .iter()
        .filter(|w| w.contains("propose for deprecation"))
        .collect();
    // Once for the container, however many of its entries.
    assert_eq!(w.len(), 1, "{:?}", m.warnings());
}

/// N, the first entry of each packet below.
const N: &str = r#"<ParameterRefEntry parameterRef="N"/>"#;

/// B, an entry located after the entry before it.
const B: &str = r#"<ParameterRefEntry parameterRef="B"/>"#;

#[test]
fn a_distance_a_value_gives_before_an_entry_that_follows_on_is_refused() {
    // B follows A with no location of its own: A's location, N bits
    // before B, has nothing fixed to count back from. tcs-xtce read it as
    // a gap of N bits before.
    let why = read(&(doc(&(N.to_string() + &by_n("A", "nextEntry") + B))), "")
        .unwrap_err();
    assert!(why.contains(NO_FIXED), "{why}");
}

#[test]
fn an_entry_goes_back_by_a_distance_a_value_gives() {
    let text = doc(&(N.to_string()
        + &by_n("A", "nextEntry")
        + &located("B", "containerStart", 40)));
    let m = read(&text, "").unwrap();
    // B is at bit 40; A ends N bits before it: at bit 32 or 24.
    for data in [&[8, 0, 0, 0x11, 0, 0x22][..], &[16, 0, 0x11, 0, 0, 0x22]] {
        let (got, packed) = round_trip(&m, data, "A").unwrap();
        assert_eq!(got.as_deref(), Some("Int(17)"));
        assert_eq!(packed, data);
    }
}

#[test]
fn an_included_container_a_value_sizes_goes_back_from_the_next_entry() {
    let text = doc(&(N.to_string()
        + &container_before_next("Sized")
        + &located("B", "containerStart", 40)));
    let m = read(&text, "").unwrap();
    // Sized takes N bits, A and padding, and ends at bit 40, where B is.
    for data in [&[16, 0, 0, 0x11, 0, 0x22][..], &[24, 0, 0x11, 0, 0, 0x22]] {
        let (got, packed) = round_trip(&m, data, "A").unwrap();
        assert_eq!(got.as_deref(), Some("Int(17)"));
        assert_eq!(packed, data);
    }
}

#[test]
fn included_entries_values_size_go_back_from_the_next_entry() {
    // Before, only a single value was placed back from the next entry.
    let text = doc(&(N.to_string()
        + &container_before_next("Pair")
        + &located("B", "containerStart", 48)));
    let m = read(&text, "").unwrap();
    // Pair is A, then Blob of N bits, and ends at bit 48, where B is.
    for data in [
        &[16, 0, 0, 0x11, 0xbb, 0xcc, 0x22][..],
        &[8, 0, 0, 0, 0x11, 0xbb, 0x22],
    ] {
        let (got, packed) = round_trip(&m, data, "A").unwrap();
        assert_eq!(got.as_deref(), Some("Int(17)"));
        assert_eq!(packed, data);
    }
}

#[test]
fn an_entry_a_value_places_back_from_one_at_the_end_fails_on_overlap() {
    // A ends N bits before B, the packet's last byte: a place from the
    // packet's end that a value gives, which overlap doesn't cover (the
    // user's decision Q-333-1, 2026-12-27). A packet that puts A back
    // over N fails with BadPosition, where overwrite once read N's bits
    // again as A.
    let text = bytes_doc(
        &(N.to_string() + &by_n("A", "nextEntry") + &from_end("B", 0)),
    );
    // reject refused the document for the gap N gives between A and B,
    // which can't be negative, as a value that would make it so fails
    // with BadSize; overlap doesn't cover a nextEntry location a value
    // gives (the user's decision Q-200-1, 2026-12-30).
    for overlap in ["reject", "overwrite", "runtime-error"] {
        let m = read(&text, &format!("overlap:{overlap}")).unwrap();
        let data = [8, 0x11, 0, 0x22];
        let (got, packed) = round_trip(&m, &data, "A").unwrap();
        assert_eq!(got.as_deref(), Some("Int(17)"), "{overlap}");
        assert_eq!(packed, data, "{overlap}");
        let e = round_trip(&m, &[8, 0, 0x22], "A").unwrap_err();
        assert!(format!("{e:?}").contains("BadPosition"), "{overlap}: {e:?}");
    }
}

#[test]
fn an_entry_goes_back_from_one_at_the_packets_end() {
    // Before, the next entry's location from the end was refused.
    let text = doc(&(N.to_string()
        + r#"<ParameterRefEntry parameterRef="Text"/>"#
        + &located("A", "nextEntry", 8)
        + &from_end("B", 0)));
    let m = read(&text, "").unwrap();
    // B is the last byte, and A ends 8 bits before it.
    let data = [1, b'h', b'i', 0, 0x11, 0, 0x22];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, data);
}

#[test]
fn a_chain_of_entries_goes_back_from_the_first_placed_otherwise() {
    // Before, an entry located from a next entry located from the one
    // after it was refused.
    let text = doc(&(N.to_string()
        + &located("A", "nextEntry", 0)
        + &located("D", "nextEntry", 8)
        + &located("B", "containerStart", 40)));
    let m = read(&text, "").unwrap();
    // B is at bit 40, D ends 8 bits before it, and A where D starts.
    let data = [1, 0, 0x11, 0x44, 0, 0x22];
    let (got, packed) = round_trip(&m, &data, "D").unwrap();
    assert_eq!(got.as_deref(), Some("Int(68)"));
    assert_eq!(packed, data);
}

#[test]
fn an_entry_located_from_the_one_before_it_is_no_fixed_address() {
    // B is located from A's end, and A from B's start: neither has a
    // fixed address, so A's location is refused, whether a value gives
    // B's distance or not. tcs-xtce once took them as one gap, when both
    // were fixed and agreed.
    for b in [by_n("B", "previousEntry"), located("B", "previousEntry", 8)] {
        let text = doc(&(N.to_string() + &located("A", "nextEntry", 8) + &b));
        let why = read(&text, "").unwrap_err();
        assert!(why.contains(NO_FIXED), "{why}");
    }
}

/// Gives a ParameterRefEntry located from the next entry, there only when
/// N is 1.
///
/// # Arguments
///
/// * `name` - The parameter.
/// * `bits` - The bits before the next entry.
///
/// # Returns
///
/// The entry's XML.
fn located_if_n(name: &str, bits: i64) -> String {
    format!(r#"<ParameterRefEntry parameterRef="{name}">"#)
        + r#"<LocationInContainerInBits referenceLocation="nextEntry">"#
        + &format!("<FixedValue>{bits}</FixedValue>")
        + "</LocationInContainerInBits><IncludeCondition>"
        + r#"<Comparison parameterRef="N" value="1"/>"#
        + "</IncludeCondition></ParameterRefEntry>"
}

#[test]
fn a_conditional_entry_goes_back_from_one_from_the_start() {
    // Before, A was refused as having no entry after it, although B
    // follows it.
    let text = doc(&(N.to_string()
        + &located_if_n("A", 0)
        + &located("B", "containerStart", 16)));
    let m = read(&text, "").unwrap();
    // N 1: A ends where B starts, bit 16.
    let data = [1, 0x11, 0x22];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, data);
    // N 0: A isn't there, and B is still at bit 16.
    let data = [0, 0, 0x22];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got, None);
    assert_eq!(packed, data);
    let (got, _) = round_trip(&m, &data, "B").unwrap();
    assert_eq!(got.as_deref(), Some("Int(34)"));
}

#[test]
fn a_conditional_entry_before_one_that_follows_on_is_refused() {
    // B follows A with no location of its own, so A's location has
    // nothing fixed to count back from, whether A is there or not.
    // tcs-xtce left the 8 bits only when A was there before.
    let text = doc(&(N.to_string() + &located_if_n("A", 8) + B));
    let why = read(&text, "").unwrap_err();
    assert!(why.contains(NO_FIXED), "{why}");
}

#[test]
fn a_conditional_entry_before_one_at_the_packets_end_is_refused() {
    // tcs-xtce places one entry, and those located from it, from the
    // end; B's place would be another when A isn't there.
    let text = doc(&(N.to_string()
        + r#"<ParameterRefEntry parameterRef="Text"/>"#
        + &located_if_n("A", 8)
        + &from_end("B", 0)));
    let why = read(&text, "").unwrap_err();
    assert!(
        why.contains("located from the end of its container"),
        "{why}"
    );
}

/// Gives a mission whose packet P holds Sel, an enumeration whose labels
/// A and W name parameters, then an IndirectParameterRefEntry that Sel
/// names the parameter of, ending 8 bits before Z at bit 24. A and Z are
/// 8 bits; W is as many bits as `w_bits` says.
///
/// # Arguments
///
/// * `w_bits` - The size of W.
///
/// # Returns
///
/// The XTCE document.
fn indirect_doc(w_bits: i64) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <EnumeratedParameterType name="Names"><IntegerDataEncoding
            sizeInBits="1"/><EnumerationList>
            <Enumeration value="0" label="A"/>
            <Enumeration value="1" label="W"/></EnumerationList>
          </EnumeratedParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="UW" signed="false">
          <IntegerDataEncoding sizeInBits="{w_bits}"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="Sel" parameterTypeRef="Names"/>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="W" parameterTypeRef="UW"/>
          <Parameter name="Z" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="Sel"/>
            <IndirectParameterRefEntry>
              <LocationInContainerInBits referenceLocation="nextEntry">
              <FixedValue>8</FixedValue></LocationInContainerInBits>
              <ParameterInstance parameterRef="Sel"/>
            </IndirectParameterRefEntry>
            {}
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
            located("Z", "containerStart", 24)
        ),
        "",
    )
}

#[test]
fn an_indirect_entry_whose_choices_share_a_size_goes_back_from_the_next() {
    // A and W are both 8 bits: whichever Sel names ends 8 bits before Z,
    // at bit 24, so it starts at bit 8. tcs-xtce once refused it, as an
    // included container or segment whose size varies.
    let m = read(&indirect_doc(8), "").unwrap();
    for (data, name) in
        [([0x00, 0x11, 0, 0x22], "A"), ([0x80, 0x11, 0, 0x22], "W")]
    {
        let (got, packed) = round_trip(&m, &data, name).unwrap();
        assert_eq!(got.as_deref(), Some("Int(17)"), "{name}");
        assert_eq!(packed, data, "{name}");
    }
}

#[test]
fn an_indirect_entry_goes_back_by_the_size_of_the_parameter_it_chooses() {
    // A is 8 bits and W 4: whichever Sel names ends 8 bits before Z, at
    // bit 24, so A starts at bit 8 and W at bit 12. tcs-xtce once refused
    // the entry, as its choices aren't all of one size.
    let m = read(&indirect_doc(4), "").unwrap();
    for (data, name, want) in [
        ([0x00, 0x11, 0, 0x22], "A", "Int(17)"),
        ([0x80, 0x0b, 0, 0x22], "W", "Int(11)"),
    ] {
        let (got, packed) = round_trip(&m, &data, name).unwrap();
        assert_eq!(got.as_deref(), Some(want), "{name}");
        assert_eq!(packed, data, "{name}");
    }
}

/// Encodes P of `indirect_doc` with Sel naming W.
///
/// # Arguments
///
/// * `m` - The mission.
/// * `w` - W's value.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// The encoding error, when P doesn't encode.
fn pack_w(m: &Mission, w: i64) -> Result<Vec<u8>, RunError> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    // Sel's value 1 is its label W.
    for (name, v) in [
        ("Sel", Datum::Enum(1)),
        ("W", Datum::Int(w.into())),
        ("Z", Datum::Int(0x22)),
    ] {
        let x = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
        store.set(x, v).unwrap();
    }
    let mut out = Buffer::with_capacity(16);
    Ok(m.pack(p, &store, &mut out)?.to_vec())
}

#[test]
fn an_indirect_entry_encodes_back_by_the_size_of_the_parameter_it_chooses() {
    // W, 4 bits, ends 8 bits before Z at bit 24: bits 12 to 16.
    let m = read(&indirect_doc(4), "").unwrap();
    assert_eq!(pack_w(&m, 11).unwrap(), [0x80, 0x0b, 0, 0x22]);
}

#[test]
fn an_indirect_choice_that_would_start_before_the_entry_before_it_fails() {
    // W, 16 bits, would end 8 bits before Z at bit 24, starting at bit 0,
    // over Sel. Where it starts is a value's (Sel's) doing, so that
    // overlap doesn't cover it: it fails with BadPosition when Sel names
    // it, in decoding and in encoding, and never overwrites Sel (the
    // user's decision Q-333-1, 2026-12-27). A, 8 bits, still fits.
    let m = read(&indirect_doc(16), "").unwrap();
    let (got, packed) = round_trip(&m, &[0x00, 0x11, 0, 0x22], "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, [0x00, 0x11, 0, 0x22]);
    let e = round_trip(&m, &[0x80, 0x11, 0, 0x22], "W").unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
    let e = pack_w(&m, 0x11).unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
}

#[test]
fn an_indirect_entry_with_a_choice_of_varying_size_is_refused() {
    // W is a string ended by a zero byte: only decoding it tells its
    // size, so where it starts can't be worked out back from Z.
    let text = indirect_doc(8).replace(
        r#"<IntegerParameterType name="UW" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>"#,
        r#"<StringParameterType name="UW"><StringDataEncoding>
          <Variable maxSizeInBits="64">
            <TerminationChar>00</TerminationChar></Variable>
            </StringDataEncoding></StringParameterType>"#,
    );
    assert!(text.contains("TerminationChar"));
    let why = read(&text, "").unwrap_err();
    assert!(
        why.contains(
            "an IndirectParameterRefEntry located from the next entry, \
             which can choose /Sat/W, whose size isn't fixed"
        ),
        "{why}"
    );
}

/// The document of the conformance suite's test interaction-containers-34
/// (tcs-xtce-conformance, suite/interaction-containers-34), in a
/// SpaceSystem of its own: C, derived from A, holds d, s, a one-character
/// string naming a parameter, then an IndirectParameterRefEntry naming
/// the parameter s gives, ending d bits before z at bit 40, then q, 7
/// bits, and p, 1 bit, the odd parity of A's BinaryEncoding.
const SUITE_34: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<SpaceSystem xmlns="http://www.omg.org/spec/XTCE/20250214" name="Demo">
 <TelemetryMetaData>
  <ParameterTypeSet>
   <IntegerParameterType name="U8" signed="false" sizeInBits="8">
    <IntegerDataEncoding sizeInBits="8"/>
   </IntegerParameterType>
   <StringParameterType name="Sel">
    <StringDataEncoding encoding="US-ASCII"><SizeInBits><Fixed>
     <FixedValue>8</FixedValue></Fixed></SizeInBits></StringDataEncoding>
   </StringParameterType>
   <IntegerParameterType name="U7" signed="false" sizeInBits="7">
    <IntegerDataEncoding sizeInBits="7"/>
   </IntegerParameterType>
   <IntegerParameterType name="U1" signed="false" sizeInBits="1">
    <IntegerDataEncoding sizeInBits="1"/>
   </IntegerParameterType>
  </ParameterTypeSet>
  <ParameterSet>
   <Parameter name="h" parameterTypeRef="U8"/>
   <Parameter name="v" parameterTypeRef="U8"/>
   <Parameter name="d" parameterTypeRef="U8"/>
   <Parameter name="s" parameterTypeRef="Sel"/>
   <Parameter name="x" parameterTypeRef="U8"/>
   <Parameter name="z" parameterTypeRef="U8"/>
   <Parameter name="q" parameterTypeRef="U7"/>
   <Parameter name="p" parameterTypeRef="U1"/>
  </ParameterSet>
  <ContainerSet>
   <SequenceContainer name="A" abstract="true">
    <BinaryEncoding><ErrorDetectCorrect>
     <Parity type="Odd" parameterRef="p"/>
    </ErrorDetectCorrect></BinaryEncoding>
    <EntryList>
     <ParameterRefEntry parameterRef="h"/>
     <ParameterRefEntry parameterRef="v"/>
    </EntryList>
   </SequenceContainer>
   <SequenceContainer name="C">
    <EntryList>
     <ParameterRefEntry parameterRef="d"/>
     <ParameterRefEntry parameterRef="s"/>
     <IndirectParameterRefEntry>
      <LocationInContainerInBits referenceLocation="nextEntry">
       <DynamicValue><ParameterInstanceRef parameterRef="d"/></DynamicValue>
      </LocationInContainerInBits>
      <ParameterInstance parameterRef="s"/>
     </IndirectParameterRefEntry>
     <ParameterRefEntry parameterRef="z">
      <LocationInContainerInBits referenceLocation="containerStart">
       <FixedValue>40</FixedValue>
      </LocationInContainerInBits>
     </ParameterRefEntry>
     <ParameterRefEntry parameterRef="q"/>
     <ParameterRefEntry parameterRef="p"/>
    </EntryList>
    <BaseContainer containerRef="A"/>
   </SequenceContainer>
  </ContainerSet>
 </TelemetryMetaData>
</SpaceSystem>
"#;

#[test]
fn the_suites_indirect_entry_of_parameters_of_8_7_and_1_bits_is_placed() {
    // s may name any parameter of Demo: h, v, d, s, x and z, 8 bits, q, 7,
    // or p, 1. tcs-xtce once refused the document, as their sizes differ.
    // The suite's case gives check-field:raw-bits; tcs-xtce 0's defaults
    // stand for the issues it leaves open.
    let m = read(SUITE_34, "check-field:raw-bits").unwrap();
    let c = m.container(m.top(), "/Demo/C").unwrap();
    // Decodes a packet, checks the values named and encodes them again.
    let check = |data: &[u8], want: &[(&str, &str)]| {
        let mut scratch = m.scratch();
        m.unpack(c, data, &mut scratch).unwrap();
        let mut store = m.store();
        store.commit(&scratch).unwrap();
        for (name, want) in want {
            let x = m.parameter(m.top(), &format!("/Demo/{name}")).unwrap();
            let got = format!("{:?}", store.get(x).unwrap());
            assert_eq!(got, *want, "{name}");
        }
        let mut out = Buffer::with_capacity(16);
        assert_eq!(m.pack(c, &store, &mut out).unwrap(), data);
    };
    // The suite's packet: s names x, which ends d (0) bits before z, at
    // bit 40, so that x is the fifth byte.
    check(
        &[0x01, 0x01, 0x00, b'x', 0x2a, 0x5a, 0x42],
        &[
            ("x", "Int(42)"),
            ("z", "Int(90)"),
            ("q", "Int(33)"),
            ("p", "Int(0)"),
        ],
    );
    // d 8: x would end 8 bits before z, at bit 32, starting over s, and
    // fails (Q-333-1).
    let mut scratch = m.scratch();
    let data = [0x01, 0x01, 0x08, b'x', 0x2a, 0x5a, 0x42];
    let e = m.unpack(c, &data, &mut scratch).unwrap_err();
    assert!(format!("{e:?}").contains("BadPosition"), "{e:?}");
}

/// Gives a mission whose packet P holds G, Sel, an 8-bit enumeration whose
/// labels A and W name parameters of 8 bits, then an
/// IndirectParameterRefEntry that Sel names the parameter of, ending 16
/// bits before the packet's end, then `after`.
///
/// # Arguments
///
/// * `cond`  - Whether the indirect entry has an IncludeCondition: that G
///             is 1.
/// * `after` - The XML of the entries after it.
///
/// # Returns
///
/// The XTCE document.
fn indirect_end_doc(cond: bool, after: &str) -> String {
    let cond = if cond {
        r#"<IncludeCondition><Comparison parameterRef="G" value="1"/>
        </IncludeCondition>"#
    } else {
        ""
    };
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <EnumeratedParameterType name="Names"><IntegerDataEncoding
            sizeInBits="8"/><EnumerationList>
            <Enumeration value="0" label="A"/>
            <Enumeration value="1" label="W"/></EnumerationList>
          </EnumeratedParameterType>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="G" parameterTypeRef="U8"/>
          <Parameter name="Sel" parameterTypeRef="Names"/>
          <Parameter name="A" parameterTypeRef="U8"/>
          <Parameter name="W" parameterTypeRef="U8"/>
          <Parameter name="Z" parameterTypeRef="U8"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><EntryList>
            <ParameterRefEntry parameterRef="G"/>
            <ParameterRefEntry parameterRef="Sel"/>
            <IndirectParameterRefEntry>
              <LocationInContainerInBits referenceLocation="containerEnd">
              <FixedValue>16</FixedValue></LocationInContainerInBits>
              {cond}
              <ParameterInstance parameterRef="Sel"/>
            </IndirectParameterRefEntry>
            {after}
          </EntryList></SequenceContainer>
        </ContainerSet>"#
        ),
        "",
    )
}

#[test]
fn entries_after_an_indirect_one_from_the_end_fit_before_it() {
    // Under end-not-last:fit, Z fits in the 16 bits after whichever
    // parameter Sel names, and 8 are padding. tcs-xtce once panicked,
    // looking for the end of the parameter within its choice.
    let text = indirect_end_doc(
        false,
        r#"<ParameterRefEntry
        parameterRef="Z"/>"#,
    );
    let why = read(&text, "").unwrap_err();
    assert!(why.contains("is not its last"), "{why}");
    let m = read(&text, "end-not-last:fit").unwrap();
    for (data, name) in
        [([1, 0, 0x11, 0x22, 0], "A"), ([1, 1, 0x11, 0x22, 0], "W")]
    {
        let (got, packed) = round_trip(&m, &data, name).unwrap();
        assert_eq!(got.as_deref(), Some("Int(17)"), "{name}");
        assert_eq!(packed, data, "{name}");
        let (got, _) = round_trip(&m, &data, "Z").unwrap();
        assert_eq!(got.as_deref(), Some("Int(34)"), "{name}");
    }
    // As the last entry, it ends 16 bits before the packet's end.
    let m = read(&indirect_end_doc(false, ""), "end-not-last:fit").unwrap();
    let data = [1, 1, 0x11, 0, 0];
    let (got, packed) = round_trip(&m, &data, "W").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, data);
}

#[test]
fn fit_says_an_indirect_entry_under_a_condition_must_still_be_last() {
    // The conformance suite's row 2 of the area containers: an indirect
    // entry from the end under an IncludeCondition, with Z after it, is
    // refused under end-not-last:fit, as it would be were it a
    // ParameterRefEntry. tcs-xtce once panicked here.
    let text = indirect_end_doc(
        true,
        r#"<ParameterRefEntry
        parameterRef="Z"/>"#,
    );
    let why = read(&text, "end-not-last:fit").unwrap_err();
    assert!(
        why.contains(
            "is not its last; --resolve-open end-not-last:fit lets entries \
             follow one located from the end, but not one with an \
             IncludeCondition"
        ),
        "{why}"
    );
    // As the last entry it is read, there or not.
    let m = read(&indirect_end_doc(true, ""), "end-not-last:fit").unwrap();
    let data = [1, 0, 0x11, 0, 0];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, data);
    let data = [0, 0];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got, None);
    assert_eq!(packed, data);
}

/// Gives a mission whose packet P, checked by an odd parity in Par, holds
/// N, then B ending 8 bits before the packet's end, then Q of `q_bits`
/// bits and Par, of 1.
///
/// # Arguments
///
/// * `q_bits` - Q's size in bits.
///
/// # Returns
///
/// The XTCE document.
fn parity_doc(q_bits: u32) -> String {
    mission(
        &format!(
            r#"
        <ParameterTypeSet>
          <IntegerParameterType name="U8" signed="false">
          <IntegerDataEncoding sizeInBits="8"/></IntegerParameterType>
          <IntegerParameterType name="UQ" signed="false">
          <IntegerDataEncoding sizeInBits="{q_bits}"/></IntegerParameterType>
          <IntegerParameterType name="U1" signed="false">
          <IntegerDataEncoding sizeInBits="1"/></IntegerParameterType>
        </ParameterTypeSet>
        <ParameterSet>
          <Parameter name="N" parameterTypeRef="U8"/>
          <Parameter name="B" parameterTypeRef="U8"/>
          <Parameter name="Q" parameterTypeRef="UQ"/>
          <Parameter name="Par" parameterTypeRef="U1"/>
        </ParameterSet>
        <ContainerSet>
          <SequenceContainer name="P"><BinaryEncoding><ErrorDetectCorrect>
            <Parity type="Odd" parameterRef="Par"/>
            </ErrorDetectCorrect></BinaryEncoding><EntryList>
            <ParameterRefEntry parameterRef="N"/>
            {}
            <ParameterRefEntry parameterRef="Q"/>
            <ParameterRefEntry parameterRef="Par"/>
          </EntryList></SequenceContainer>
        </ContainerSet>"#,
            from_end("B", 8)
        ),
        "",
    )
}

#[test]
fn fields_that_fill_the_distance_end_where_the_packet_does() {
    // The conformance suite's row 3 of the area containers: Q and Par
    // fill the 8 bits after B, so that Par ends at the packet's end, the
    // end of the data when decoding and where encoding puts it, and
    // check-span's readings agree. tcs-xtce once took up to 8 bits of
    // padding to follow Par, and refused the document.
    let readings = "end-not-last:fit,check-span:reject,check-field:raw-bits";
    let m = read(&parity_doc(7), readings).unwrap();
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut scratch = m.scratch();
    let data = [1, 0x22, 0x42];
    m.unpack(p, &data, &mut scratch).unwrap();
    let mut store = m.store();
    store.commit(&scratch).unwrap();
    let mut out = Buffer::with_capacity(16);
    assert_eq!(m.pack(p, &store, &mut out).unwrap(), data);
    // With a bit of the distance left after Par, the readings differ.
    let why = read(&parity_doc(6), readings).unwrap_err();
    assert!(why.contains("check-span:reject rejects it"), "{why}");
}

/// Gives A, repeated as many times as N says, located from the next entry
/// as many bits before it as D gives.
///
/// # Returns
///
/// The entry's XML.
fn repeated_by_d() -> String {
    repeated_at(&xtce::dynamic("D"))
}

/// Gives A, repeated as many times as N says, located from the next entry.
///
/// # Arguments
///
/// * `distance` - The XML of the distance: a FixedValue, a DynamicValue.
///
/// # Returns
///
/// The entry's XML.
fn repeated_at(distance: &str) -> String {
    r#"<ParameterRefEntry parameterRef="A">"#.to_string()
        + r#"<LocationInContainerInBits referenceLocation="nextEntry">"#
        + distance
        + "</LocationInContainerInBits><RepeatEntry><Count>"
        + &xtce::dynamic("N")
        + "</Count></RepeatEntry></ParameterRefEntry>"
}

/// Gives A located from the next entry as many bits before it as D
/// gives, with an IncludeCondition that N is 1, or none.
///
/// # Arguments
///
/// * `cond` - Whether A has the IncludeCondition.
///
/// # Returns
///
/// The entry's XML.
fn a_by_d(cond: bool) -> String {
    let cond = if cond {
        r#"<IncludeCondition><Comparison parameterRef="N" value="1"/>"#
            .to_string()
            + "</IncludeCondition>"
    } else {
        String::new()
    };
    r#"<ParameterRefEntry parameterRef="A">"#.to_string()
        + r#"<LocationInContainerInBits referenceLocation="nextEntry">"#
        + &xtce::dynamic("D")
        + "</LocationInContainerInBits>"
        + &cond
        + "</ParameterRefEntry>"
}

/// What overlap:reject says of P when a location in it may place an entry
/// over bits already placed.
const OVER_IN_P: &str = "container /Sat/P: a location in it may place an entry";

/// D, an entry located after the entry before it.
const D: &str = r#"<ParameterRefEntry parameterRef="D"/>"#;

#[test]
fn overlap_doesnt_cover_a_next_entry_location_a_value_gives() {
    // A ends D bits before B, at bit 32: a start a value gives, which
    // overlap doesn't cover (the user's decision Q-200-1, 2026-12-30), and
    // B, after A, lies over none of A's bits. overlap:reject refused the
    // document for B's place.
    let text = bytes_doc(
        &(N.to_string()
            + D
            + &a_by_d(false)
            + &located("B", "containerStart", 32)),
    );
    for overlap in ["reject", "overwrite", "runtime-error"] {
        let m = read(&text, &format!("overlap:{overlap}")).unwrap();
        // D 0 puts A at bit 24, D 8 at bit 16.
        for data in [[0, 0, 0, 0x11, 0x22], [0, 8, 0x11, 0, 0x22]] {
            let (got, packed) = round_trip(&m, &data, "A").unwrap();
            assert_eq!(got.as_deref(), Some("Int(17)"), "{overlap}");
            assert_eq!(packed, data, "{overlap}");
        }
        // D 24 puts A over N and D: BadPosition, under every reading.
        let e = round_trip(&m, &[0, 24, 0x11, 0, 0x22], "A").unwrap_err();
        assert!(format!("{e:?}").contains("BadPosition"), "{overlap}: {e:?}");
    }
}

#[test]
fn overlap_doesnt_cover_a_conditional_next_entry_location_a_value_gives() {
    // As overlap_doesnt_cover_a_next_entry_location_a_value_gives, with A
    // there only when N is 1; when it isn't, B at bit 32 is after N and
    // D, at a place no value gives.
    let text = bytes_doc(
        &(N.to_string()
            + D
            + &a_by_d(true)
            + &located("B", "containerStart", 32)),
    );
    let m = read(&text, "overlap:reject").unwrap();
    let data = [1, 8, 0x11, 0, 0x22];
    let (got, packed) = round_trip(&m, &data, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, data);
    let data = [0, 8, 0, 0, 0x22];
    let (got, _) = round_trip(&m, &data, "B").unwrap();
    assert_eq!(got.as_deref(), Some("Int(34)"));
}

#[test]
fn a_fixed_place_over_bits_before_a_conditional_entry_is_still_refused() {
    // When A, under its condition, isn't there, B at bit 8 lies over D,
    // placed at a fixed place: overlap still covers that.
    let text = bytes_doc(
        &(N.to_string()
            + D
            + &a_by_d(true)
            + &located("B", "containerStart", 8)),
    );
    let why = read(&text, "overlap:reject").unwrap_err();
    assert!(why.contains(OVER_IN_P), "{why}");
}

#[test]
fn a_fixed_place_over_a_value_placed_entry_is_still_refused() {
    // A's N copies, whose start N gives, end 8 bits after B starts, at a
    // negative fixed distance: B lies over A's last copy whatever N is.
    // Whether overlap covers B there is a question for the user (Q-200-1's
    // scope); it is kept as it was.
    let text = bytes_doc(
        &(N.to_string()
            + &repeated_at("<FixedValue>-8</FixedValue>")
            + &located("B", "containerStart", 48)),
    );
    let why = read(&text, "overlap:reject").unwrap_err();
    assert!(why.contains(OVER_IN_P), "{why}");
}

#[test]
fn copies_a_value_counts_go_back_from_the_next_entry() {
    // Under count-extra, N 2 makes three copies of A, ending D bits before
    // B, at bit 40; N 3 makes four, which would lie over N and D, and
    // fail with BadPosition. overlap:reject refused the document.
    let text = bytes_doc(
        &(N.to_string()
            + D
            + &repeated_by_d()
            + &located("B", "containerStart", 40)),
    );
    for overlap in ["reject", "overwrite", "runtime-error"] {
        let m = read(
            &text,
            &format!(
                "repeat-count:count-extra,repeat-back-location:last-copy,\
                 overlap:{overlap}"
            ),
        )
        .unwrap();
        let data = [2, 0, 0x11, 0x12, 0x13, 0x22];
        let (got, packed) = round_trip(&m, &data, "B").unwrap();
        assert_eq!(got.as_deref(), Some("Int(34)"), "{overlap}");
        assert_eq!(packed, data, "{overlap}");
        let e =
            round_trip(&m, &[3, 0, 0x11, 0x12, 0x13, 0x22], "B").unwrap_err();
        assert!(format!("{e:?}").contains("BadPosition"), "{overlap}: {e:?}");
    }
}

/// Gives a ParameterRefEntry there only when another parameter is 1,
/// located from its container's start or, with no bits, following on from
/// the entry before it.
///
/// # Arguments
///
/// * `name` - The parameter.
/// * `bits` - Its bits from its container's start, or `None`.
/// * `on`   - The parameter its IncludeCondition compares with 1.
///
/// # Returns
///
/// The entry's XML.
fn if_one(name: &str, bits: Option<i64>, on: &str) -> String {
    let at = bits.map_or(String::new(), |b| {
        r#"<LocationInContainerInBits referenceLocation="containerStart">"#
            .to_string()
            + &format!("<FixedValue>{b}</FixedValue>")
            + "</LocationInContainerInBits>"
    });
    format!(r#"<ParameterRefEntry parameterRef="{name}">{at}"#)
        + &format!(r#"<IncludeCondition><Comparison parameterRef="{on}""#)
        + r#" value="1"/></IncludeCondition></ParameterRefEntry>"#
}

/// P's entries for a nextEntry location whose next entry has an
/// IncludeCondition: N, then A, located 8 bits before the next entry,
/// then B, there when N is 1 and placed at bit 32, then D, at bit 48.
/// With N 1, A ends 8 bits before B, at bit 24; with N 0, B isn't there,
/// and A ends 8 bits before D, at bit 40.
///
/// # Returns
///
/// The entries' XML.
fn absent_next() -> String {
    N.to_string()
        + &located("A", "nextEntry", 8)
        + &if_one("B", Some(32), "N")
        + &located("D", "containerStart", 48)
}

/// The packet absent_next's P holds with N 1: A 0x11 at bit 16, B 0x22,
/// D 0x44.
const ABSENT_HELD: [u8; 7] = [1, 0, 0x11, 0, 0x22, 0, 0x44];

/// Encodes P from values set by name.
///
/// # Arguments
///
/// * `m`      - The mission.
/// * `values` - Each parameter's name and value.
///
/// # Returns
///
/// The packet.
///
/// # Errors
///
/// The encoding error.
fn pack_values(m: &Mission, values: &[(&str, i64)]) -> Result<Vec<u8>, String> {
    let p = m.container(m.top(), "/Sat/P").unwrap();
    let mut store = m.store();
    for (name, v) in values {
        let x = m.parameter(m.top(), &format!("/Sat/{name}")).unwrap();
        store.set(x, Datum::Int(i128::from(*v))).unwrap();
    }
    let mut out = Buffer::with_capacity(16);
    m.pack(p, &store, &mut out)
        .map(|b| b.to_vec())
        .map_err(|e| format!("{e:?}: {}", m.describe(&e)))
}

#[test]
fn a_next_entry_location_counts_from_the_next_entry_there() {
    // An entry left out is "as if the entry does not exist" (xtce-1.3.xsd
    // line 689). tcs-xtce 0.8.1 counted A from where B would be when N
    // was 0, decoding A as 0.
    let m = read(&doc(&absent_next()), "").unwrap();
    // N 1: A ends 8 bits before B, at bit 24.
    let (got, packed) = round_trip(&m, &ABSENT_HELD, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, ABSENT_HELD);
    // N 0: A ends 8 bits before D, at bit 40.
    let left_out = [0, 0, 0, 0, 0x11, 0, 0x44];
    let (got, packed) = round_trip(&m, &left_out, "A").unwrap();
    assert_eq!(got.as_deref(), Some("Int(17)"));
    assert_eq!(packed, left_out);
    let (got, _) = round_trip(&m, &left_out, "B").unwrap();
    assert_eq!(got, None);
    let packed =
        pack_values(&m, &[("N", 0), ("A", 0x11), ("D", 0x44)]).unwrap();
    assert_eq!(packed, left_out);
}

#[test]
fn a_conditional_entry_from_a_conditional_next_entry_is_not_yet_placed() {
    let text = N.to_string()
        + &located_if_n("A", 8)
        + &if_one("B", Some(32), "N")
        + &located("D", "containerStart", 48);
    let why = read(&doc(&text), "").unwrap_err();
    assert!(why.contains("which has one too"), "{why}");
    assert!(why.contains("doesn't yet place"), "{why}");
}

#[test]
fn entries_in_a_row_before_a_conditional_next_entry_are_not_yet_placed() {
    let text = N.to_string()
        + &located("A", "nextEntry", 8)
        + &located("B", "nextEntry", 8)
        + &if_one("D", Some(32), "N")
        + &located("Text", "containerStart", 64);
    let why = read(&doc(&text), "").unwrap_err();
    assert!(
        why.contains("entries in a row located from the next entry"),
        "{why}"
    );
}

#[test]
fn a_conditional_next_entry_with_no_fixed_place_is_not_yet_counted_from() {
    let text = N.to_string()
        + &located("A", "nextEntry", 8)
        + &if_one("B", None, "N")
        + &located("D", "containerStart", 48);
    let why = read(&doc(&text), "").unwrap_err();
    assert!(why.contains("isn't placed a fixed number of bits"), "{why}");
}

#[test]
fn a_condition_reading_the_located_entry_is_not_yet_placed() {
    let text = N.to_string()
        + &located("A", "nextEntry", 8)
        + &if_one("B", Some(32), "A")
        + &located("D", "containerStart", 48);
    let why = read(&doc(&text), "").unwrap_err();
    assert!(
        why.contains("reads a value of the entry located from it"),
        "{why}"
    );
}

/// Gives a ParameterRefEntry for B, or a ContainerRefEntry for Two, a
/// container of A then D, ending `bits` before its container's end, with
/// as many copies as N gives.
///
/// # Arguments
///
/// * `container` - Whether it is the ContainerRefEntry.
/// * `bits`      - The bits from the end.
///
/// # Returns
///
/// The entry's XML.
fn counted_from_end(container: bool, bits: i64) -> String {
    let (open, close) = if container {
        (
            r#"<ContainerRefEntry containerRef="Two">"#,
            "</ContainerRefEntry>",
        )
    } else {
        (
            r#"<ParameterRefEntry parameterRef="B">"#,
            "</ParameterRefEntry>",
        )
    };
    open.to_string()
        + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
        + &format!("<FixedValue>{bits}</FixedValue>")
        + "</LocationInContainerInBits><RepeatEntry><Count>"
        + &xtce::dynamic("N")
        + "</Count><Offset><FixedValue>0</FixedValue></Offset>"
        + "</RepeatEntry>"
        + close
}

/// Gives a mission whose packet P holds N, then the entry of
/// [`counted_from_end`], with no size of its own, or one of `size` bits.
///
/// # Arguments
///
/// * `container` - Whether the entry is the ContainerRefEntry.
/// * `bits`      - The bits from the end.
/// * `size`      - P's SizeInBits, if any.
///
/// # Returns
///
/// The XTCE document.
fn counted_doc(container: bool, bits: i64, size: Option<i64>) -> String {
    let text = bytes_doc(
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + &counted_from_end(container, bits)),
    )
    .replace(
        "</ContainerSet>",
        r#"<SequenceContainer name="Two"><EntryList>
          <ParameterRefEntry parameterRef="A"/>
          <ParameterRefEntry parameterRef="D"/>
          </EntryList></SequenceContainer></ContainerSet>"#,
    );
    match size {
        None => text,
        Some(n) => text.replace(
            r#"<SequenceContainer name="P">"#,
            &format!(
                r#"<SequenceContainer name="P"><BinaryEncoding><SizeInBits>
                <FixedValue>{n}</FixedValue></SizeInBits></BinaryEncoding>"#
            ),
        ),
    }
}

/// One case of copies a value counts, laid back from a fixed distance
/// before the end of the packet.
struct CountedCase {
    /// Whether the copies are of the container Two, else of B.
    container: bool,
    /// The packet's `SizeInBits`, if it has one.
    size: Option<i64>,
    /// A packet whose copies fit after N.
    good: &'static [u8],
    /// A packet whose copies, as many as N gives, run back over N.
    bad: &'static [u8],
}

#[test]
fn copies_a_value_counts_back_from_a_fixed_end_distance_dont_overlap() {
    // B's copies, or Two's, as many as N gives, end a fixed distance
    // before the end of P, whose size varies or is fixed. The copies'
    // bits, and so where the first starts, are a value's doing, which
    // overlap doesn't cover (the user's decisions of 2026-12-27, and of
    // 2026-12-31, Q-ov-1, that an entry's own size includes the count of
    // its copies): no reading refuses the document, and copies that a
    // packet puts back over N fail with BadPosition under every one of
    // them, overwrite reading nothing again.
    let case = |container, size, good, bad| CountedCase {
        container,
        size,
        good,
        bad,
    };
    let cases = [
        case(false, None, &[2, 0x11, 0x22], &[3, 0x11, 0x22]),
        case(false, Some(32), &[2, 0, 0x11, 0x22], &[4, 0, 0x11, 0x22]),
        case(true, None, &[1, 0x11, 0x22], &[2, 0x11, 0x22]),
        case(true, Some(32), &[1, 0, 0x11, 0x22], &[2, 0, 0x11, 0x22]),
    ];
    for CountedCase {
        container,
        size,
        good,
        bad,
    } in cases
    {
        let text = counted_doc(container, 0, size);
        for overlap in ["reject", "overwrite", "runtime-error"] {
            let what = format!("{container} {size:?} overlap:{overlap}");
            let m = read(
                &text,
                &format!(
                    "overlap:{overlap},repeat-back-location:last-copy,\
                     size-overrun:runtime-error,unused-bits:unchecked"
                ),
            )
            .unwrap_or_else(|e| panic!("{what}: {e}"));
            let (_, packed) = round_trip(&m, good, "N")
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            assert_eq!(packed, good, "{what}");
            let e = round_trip(&m, bad, "N").unwrap_err();
            assert!(format!("{e:?}").contains("BadPosition"), "{what}: {e:?}");
        }
    }
}

#[test]
fn copies_a_fixed_count_lays_back_over_bits_placed_still_overlap() {
    // Two copies of B, a fixed count, ending at the end of P, whose size
    // varies, lie over N in a packet too short for both: overlap covers
    // that, as Q-200-1 kept it, and overlap:reject refuses the document.
    let text = bytes_doc(
        &(r#"<ParameterRefEntry parameterRef="N"/>"#.to_string()
            + r#"<ParameterRefEntry parameterRef="B">"#
            + r#"<LocationInContainerInBits referenceLocation="containerEnd">"#
            + "<FixedValue>0</FixedValue></LocationInContainerInBits>"
            + "<RepeatEntry><Count><FixedValue>2</FixedValue></Count>"
            + "<Offset><FixedValue>0</FixedValue></Offset></RepeatEntry>"
            + "</ParameterRefEntry>"),
    );
    let why = read(&text, "overlap:reject,repeat-back-location:last-copy")
        .unwrap_err();
    assert!(why.contains("overlap:reject rejects it"), "{why}");
    read(&text, "overlap:overwrite,repeat-back-location:last-copy").unwrap();
}

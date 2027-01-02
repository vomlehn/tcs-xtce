//! Tests of the codecs generated from `tests/mission/demo-assigned.xtce`
//! with `--resolve-open included-assignment:fixed`: every copy of an
//! included container that an argument assignment fixes is written by the
//! codec, and has no field; and with `--match-implementation
//! negative-size:yamcs`, which reads binary data of size -1 as Yamcs
//! 5.14.2 does.

#[path = "mission/demo_assigned.rs"]
mod demo_assigned;
/// The same codecs, generated with `absent-compare:absent-lowest` in place of
/// `absent-compare:false`.
#[path = "mission/demo_assigned_absent_lowest.rs"]
mod demo_assigned_absent_lowest;

use demo_assigned::*;
use tcsxtce::packet::{Packet, PacketError};

#[test]
fn a_conditional_copy_writes_what_it_is_fixed_at() {
    let both = SetLimits {
        both: true,
        lo: 1,
        hi: 2,
        lo2: Some(3),
        hi2: Some(4),
    };
    let bytes = both.to_bytes().unwrap();
    assert_eq!(bytes, [1, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4]);
    assert_eq!(SetLimits::decode(&bytes).unwrap(), both);
    let one = SetLimits {
        both: false,
        lo2: None,
        hi2: None,
        ..both
    };
    assert_eq!(one.to_bytes().unwrap(), [0, 7, 0, 1, 0, 2]);
    // Decoding checks each copy's.
    let mut bad = bytes.clone();
    bad[6] = 8;
    assert!(matches!(
        SetLimits::decode(&bad),
        Err(PacketError::Mismatch {
            container: "/Asg/Limits",
            criterion: "LimitKind = 7",
        })
    ));
}

#[test]
fn a_repeated_copy_writes_what_it_is_fixed_at() {
    // No LimitKind is set: the copies have none.
    let many = SetMany {
        limits_container: vec![
            LimitsContainer { lo: 1, hi: 2 },
            LimitsContainer { lo: 3, hi: 4 },
        ],
    };
    let bytes = many.to_bytes().unwrap();
    assert_eq!(bytes, [2, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4]);
    assert_eq!(SetMany::decode(&bytes).unwrap(), many);
    let mut bad = bytes.clone();
    bad[6] = 8;
    assert!(matches!(
        SetMany::decode(&bad),
        Err(PacketError::Mismatch {
            container: "/Asg/Limits",
            criterion: "LimitKind = 7",
        })
    ));
}

#[test]
fn a_fixed_count_gives_a_fixed_size() {
    // Len, fixed at 3, gives each copy's Values count and Blob bytes.
    let samples = SetSamples {
        samples_container: vec![
            SamplesContainer {
                values: vec![1, 2, 3],
                blob: b"abc".to_vec(),
            },
            SamplesContainer {
                values: vec![4, 5, 6],
                blob: b"def".to_vec(),
            },
        ],
    };
    let bytes = samples.to_bytes().unwrap();
    assert_eq!(
        bytes,
        [2, 3, 1, 2, 3, b'a', b'b', b'c', 3, 4, 5, 6, b'd', b'e', b'f']
    );
    assert_eq!(SetSamples::decode(&bytes).unwrap(), samples);
    let mut bad = bytes.clone();
    bad[1] = 2;
    assert!(matches!(
        SetSamples::decode(&bad),
        Err(PacketError::Mismatch {
            container: "/Asg/Samples",
            criterion: "Len = 3",
        })
    ));
    // A copy of another size can't be encoded.
    let short = SetSamples {
        samples_container: vec![SamplesContainer {
            values: vec![1, 2],
            blob: b"abc".to_vec(),
        }],
    };
    assert!(short.to_bytes().is_err());
}

#[test]
fn a_condition_inside_a_condition_holds_only_when_both_do() {
    let all = SetNested {
        outer: 1,
        mid: Some(2),
        extra: Some(9),
    };
    let bytes = all.to_bytes().unwrap();
    assert_eq!(bytes, [1, 2, 9]);
    assert_eq!(SetNested::decode(&bytes).unwrap(), all);
    let inner = SetNested {
        mid: Some(3),
        extra: None,
        ..all
    };
    assert_eq!(inner.to_bytes().unwrap(), [1, 3]);
    assert_eq!(SetNested::decode(&[1, 3]).unwrap(), inner);
    let none = SetNested {
        outer: 0,
        mid: None,
        extra: None,
    };
    assert_eq!(none.to_bytes().unwrap(), [0]);
    assert_eq!(SetNested::decode(&[0]).unwrap(), none);
}

#[test]
fn a_gap_before_an_entry_is_skipped_ahead() {
    let p = SetGapped { early: 5, late: 6 };
    assert_eq!(p.to_bytes().unwrap(), [5, 0, 6]);
    assert_eq!(SetGapped::decode(&[5, 0xff, 6]).unwrap(), p);
}

#[test]
fn binary_data_of_size_minus_one_is_written_whole_and_read_as_none() {
    // As Yamcs 5.14.2: DataEncodingEncoder.encodeRawBinary writes all of
    // it, DataEncodingDecoder.extractRawBinary reads -1 / 8, 0, bytes.
    let p = SetNegative {
        head: 9,
        blob: vec![1, 2, 3],
        tail: 7,
    };
    assert_eq!(p.to_bytes().unwrap(), [9, 1, 2, 3, 7]);
    let got = SetNegative::decode(&[9, 7]).unwrap();
    assert_eq!((got.head, got.blob.len(), got.tail), (9, 0, 7));
    // Blob's bytes aren't read back: the packet is too long.
    assert!(SetNegative::decode(&[9, 1, 2, 3, 7]).is_err());
}

#[test]
fn each_element_of_a_negative_size_is_read_as_yamcs_reads_one() {
    // SequenceEntryProcessor.extractArray and doEncodeRawValue read and
    // write each element as a lone value: all its bytes encoded, -1 / 8,
    // 0, bytes decoded.
    let p = SetNegativePair {
        pair: vec![vec![1, 2], vec![3]],
        tail: 7,
    };
    assert_eq!(p.to_bytes().unwrap(), [1, 2, 3, 7]);
    let got = SetNegativePair::decode(&[7]).unwrap();
    assert_eq!(got.pair, [Vec::<u8>::new(), Vec::new()]);
    assert_eq!(got.tail, 7);
}

#[test]
fn a_member_of_size_minus_eight_is_written_but_not_read() {
    // -8 / 8 is -1 bytes, which Yamcs's decoding can't make; encoding
    // still writes all of it, then the member after it.
    let p = SetNegativeRecord {
        record: NegativeRecordType {
            blob: vec![1, 2],
            last: 9,
        },
    };
    assert_eq!(p.to_bytes().unwrap(), [1, 2, 9]);
    assert!(SetNegativeRecord::decode(&[9]).is_err());
}

#[test]
fn each_copy_reads_a_negative_size_as_yamcs_reads_one() {
    // SequenceContainerProcessor.extract reads each copy as the entry
    // alone: NcBlob takes no bytes when decoded, all of it when encoded.
    let p = NegCopies {
        neg_copy: vec![
            NegCopyItem {
                nc_a: 7,
                nc_blob: vec![1, 2],
            },
            NegCopyItem {
                nc_a: 8,
                nc_blob: vec![3],
            },
        ],
    };
    assert_eq!(p.to_bytes().unwrap(), [7, 1, 2, 8, 3]);
    let got = NegCopies::decode(&[7, 8]).unwrap();
    let a: Vec<u8> = got.neg_copy.iter().map(|c| c.nc_a).collect();
    assert_eq!(a, [7, 8]);
    assert!(got.neg_copy.iter().all(|c| c.nc_blob.is_empty()));
}

/// Takes a length byte and that many bytes after it, as `Uncount` does.
///
/// # Arguments
///
/// * `b`   - The rest of the packet.
/// * `out` - Where the bytes go.
///
/// # Returns
///
/// How many bytes it took and how many it made.
fn uncount(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    let n = usize::from(*b.first()?);
    out.get_mut(..n)?.copy_from_slice(b.get(1..1 + n)?);
    Some((1 + n, n))
}

/// Writes a length byte and the bytes, as `Count` does.
///
/// # Arguments
///
/// * `b`   - The bytes.
/// * `out` - Where they go.
///
/// # Returns
///
/// How many bytes it made.
fn count(b: &[u8], out: &mut [u8]) -> Option<usize> {
    *out.first_mut()? = u8::try_from(b.len()).ok()?;
    out.get_mut(1..1 + b.len())?.copy_from_slice(b);
    Some(1 + b.len())
}

#[test]
fn a_decoding_algorithm_says_how_much_of_the_rest_it_takes() {
    hooks::UNCOUNT.set(uncount).ok();
    hooks::COUNT.set(count).ok();
    let counted = SetCounted {
        counted: vec![0xaa, 0xbb],
        tail: 7,
    };
    let bytes = counted.to_bytes().unwrap();
    assert_eq!(bytes, [2, 0xaa, 0xbb, 7]);
    assert_eq!(SetCounted::decode(&bytes).unwrap(), counted);
}

/// A call sign as its packet holds it: a 32-bit length, then the UTF-8.
///
/// # Arguments
///
/// * `s` - The call sign.
///
/// # Returns
///
/// The packet.
fn call_sign_packet(s: &str) -> Vec<u8> {
    let mut b = (s.len() as u32).to_be_bytes().to_vec();
    b.extend_from_slice(s.as_bytes());
    b
}

#[test]
fn a_string_has_the_characters_its_size_range_allows() {
    // Its SizeRangeInCharacters restricts the character set (contradictory
    // 8): code points 33 to 126, whatever the string's length.
    for s in ["a", "W1AW", "K9~X-ABCDEFGHIJ"] {
        let p = SetCallSign {
            call_sign: s.into(),
        };
        let bytes = p.to_bytes().unwrap();
        assert_eq!(bytes, call_sign_packet(s), "{s}");
        assert_eq!(SetCallSign::decode(&bytes).unwrap(), p, "{s}");
    }
    // A space, code point 32, and an e with an acute accent, 233.
    for s in ["W1 AW", "\u{e9}"] {
        let p = SetCallSign {
            call_sign: s.into(),
        };
        assert!(
            matches!(p.to_bytes(), Err(PacketError::OutOfRange { .. })),
            "{s}"
        );
        assert!(
            matches!(
                SetCallSign::decode(&call_sign_packet(s)),
                Err(PacketError::OutOfRange { .. })
            ),
            "{s}"
        );
    }
}

#[test]
fn a_string_matches_its_restriction_pattern() {
    // ^[A-Z]{2}\d$: two capital letters and a digit, the whole string,
    // as the pattern anchors it at both ends.
    let p = SetTag { tag: "AB1".into() };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, call_sign_packet("AB1"));
    assert_eq!(SetTag::decode(&bytes).unwrap(), p);
    // A part that matches isn't enough, nor is a lower-case letter.
    for s in ["ab1", "AB12", "xAB1", "A1"] {
        let p = SetTag { tag: s.into() };
        assert!(
            matches!(p.to_bytes(), Err(PacketError::OutOfRange { .. })),
            "{s}"
        );
        assert!(
            matches!(
                SetTag::decode(&call_sign_packet(s)),
                Err(PacketError::OutOfRange { .. })
            ),
            "{s}"
        );
    }
}

#[test]
fn one_bit_signed_integers_follow_their_encodings_arithmetic() {
    // signed-one-bit:arithmetic: two's complement holds 0 or -1;
    // sign-magnitude and ones' complement hold 0 in either bit.
    let p = SetBits {
        twos: -1,
        sign_mag: 0,
        ones_comp: 0,
        spare: 0,
    };
    assert_eq!(p.to_bytes().unwrap(), [0x80]);
    // Both 1 bits are -0, which is 0, and 0 is written as a 0 bit.
    let q = SetBits::decode(&[0xe0]).unwrap();
    assert_eq!(q, p);
    assert_eq!(q.to_bytes().unwrap(), [0x80]);
    assert_eq!(SetBits::decode(&[0x00]).unwrap().twos, 0);
    for (sign_mag, ones_comp) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let p = SetBits {
            twos: 0,
            sign_mag,
            ones_comp,
            spare: 0,
        };
        assert!(
            matches!(p.to_bytes(), Err(PacketError::OutOfRange { .. })),
            "{sign_mag} {ones_comp}"
        );
    }
    let p = SetBits {
        twos: 1,
        sign_mag: 0,
        ones_comp: 0,
        spare: 0,
    };
    assert!(matches!(p.to_bytes(), Err(PacketError::OutOfRange { .. })));
}

#[test]
fn bcd_of_12_bits_holds_4_bit_digits() {
    // bcd-size:nibbles: BCD's 4-bit digit comes first, then its byte;
    // packed BCD has three 4-bit digits.
    let p = SetDigits {
        unpacked: 17,
        packed: 345,
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [0x10, 0x73, 0x45]);
    assert_eq!(SetDigits::decode(&bytes).unwrap(), p);
    for (unpacked, packed) in [(100, 0), (0, 1000)] {
        let p = SetDigits { unpacked, packed };
        assert!(
            matches!(p.to_bytes(), Err(PacketError::OutOfRange { .. })),
            "{unpacked} {packed}"
        );
    }
    // A byte's high bits must be zero, and each digit at most 9.
    for bad in [[0x1a, 0x73, 0x45], [0xa0, 0x73, 0x45], [0x10, 0x7a, 0x45]] {
        assert!(
            matches!(
                SetDigits::decode(&bad),
                Err(PacketError::InvalidValue { .. })
            ),
            "{bad:x?}"
        );
    }
}

#[test]
fn a_calibrated_integer_of_128_bits_is_calibrated_in_doubles() {
    // wide-calibration:double: the value is 2^40 times the raw 96 bits.
    let p = SetScaled { value_: 1 << 100 };
    let bytes = p.to_bytes().unwrap();
    let mut want = [0u8; 12];
    want[4] = 0x10;
    assert_eq!(bytes, want);
    assert_eq!(SetScaled::decode(&bytes).unwrap(), p);
    // A raw value of 2^95 is 2^135, which 128 bits can't hold.
    let mut big = [0u8; 12];
    big[0] = 0x80;
    assert!(matches!(
        SetScaled::decode(&big),
        Err(PacketError::OutOfRange { .. })
    ));
}

#[test]
fn numbers_held_as_text() {
    // number-text:decimal-text: an 8-bit size tag, then "-12"; then "1.5E0" and
    // its terminator.
    let p = SetText {
        count: -12,
        gain: 1.5,
    };
    let want = b"\x03-12"
        .iter()
        .chain(b"1.5E0\0")
        .copied()
        .collect::<Vec<u8>>();
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetText::decode(&want).unwrap(), p);
    // Leading zeros, a sign and an exponent read; the canonical form is
    // written back.
    let q = SetText::decode(b"\x04+007\x31e3\0").unwrap();
    assert_eq!((q.count, q.gain), (7, 1000.0));
    for (bad, kind) in [
        (&b"\x031.0\x31\0"[..], "InvalidValue"),
        (b"\x03 12\x31\0", "InvalidValue"),
        (b"\x0540000\x31\0", "OutOfRange"),
        (b"\x0212inf\0", "InvalidValue"),
        (b"\x02121E400\0", "OutOfRange"),
    ] {
        let got = SetText::decode(bad).unwrap_err();
        assert_eq!(got.kind(), kind, "{bad:?}");
    }
}

#[test]
fn least_significant_bit_first_groups() {
    // partial-bit-order:octet-groups: 0x123 is the group 0x12 then the group 3,
    // each least significant bit first; so is the string's 12-bit size tag, 2,
    // before "AB", each byte least significant bit first.
    let p = SetLsb {
        level: 0x123,
        pad: 0,
        name_: "AB".into(),
        pad2: 0,
    };
    let want = [0x48, 0xc0, 0x00, 0x48, 0x24, 0x20];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetLsb::decode(&want).unwrap(), p);
}

#[test]
fn little_endian_as_space_packet_parser_reads_it() {
    // --match-implementation partial-byte-order:spp: the 70 bits read big
    // endian are 0x01020304050607083f, whose 9 bytes reversed are the value.
    let p = SetSpp {
        wide: 0x003f_0807_0605_0403_0201,
        spare: 0,
    };
    let want = [0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c, 0x20, 0xfc];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetSpp::decode(&want).unwrap(), p);
    // A value whose reversed bytes need more than 70 bits isn't one.
    let p = SetSpp {
        wide: 0x40,
        spare: 0,
    };
    assert!(matches!(p.to_bytes(), Err(PacketError::OutOfRange { .. })));
}

/// Takes a byte as a time in minutes, as `Untick` does.
///
/// # Arguments
///
/// * `b` - The rest of the packet.
///
/// # Returns
///
/// How many bytes it took, and the time.
fn untick(b: &[u8]) -> Option<(usize, f64)> {
    Some((1, f64::from(*b.first()?)))
}

/// Writes a time in minutes as a byte, as `Tick` does.
///
/// # Arguments
///
/// * `t`   - The time.
/// * `out` - Where the byte goes.
///
/// # Returns
///
/// How many bytes it made.
fn tick(t: f64, out: &mut [u8]) -> Option<usize> {
    *out.first_mut()? = t as u8;
    Some(1)
}

#[test]
fn a_transformed_time_is_scaled_after_its_transform() {
    // time-scale-order:after-transform: the byte 5 is 5 minutes, then
    // (5 * 2 + 10) minutes, 1200 seconds.
    hooks::UNTICK.set(untick).ok();
    hooks::TICK.set(tick).ok();
    let p = SetTime { when: 1200.0 };
    assert_eq!(p.to_bytes().unwrap(), [5]);
    assert_eq!(SetTime::decode(&[5]).unwrap(), p);
}

#[test]
fn starting_indexes_and_dimensions_from_arguments() {
    // A1 is S to 3, A2 N by M, A3 S to E: 3, 2 and 2 elements.
    let p = SetDims {
        s: 1,
        e: 2,
        n: 2,
        m: 1,
        a1: vec![1, 2, 3],
        a2: vec![4, 5],
        a3: vec![6, 7],
    };
    let want = [1, 2, 2, 1, 1, 2, 3, 4, 5, 6, 7];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetDims::decode(&want).unwrap(), p);
    // S 4 to E 3 is no elements; to E 2, a count of -1.
    assert!(SetDims::decode(&[4, 3, 0, 0]).is_ok());
    let got = SetDims::decode(&[4, 2, 0, 0]).unwrap_err();
    assert_eq!(got.kind(), "BadSize");
    let short = SetDims { a2: vec![4], ..p };
    assert_eq!(short.to_bytes().unwrap_err().kind(), "BadSize");
}

#[test]
fn a_size_from_a_float() {
    // size-value:whole-number: 2.0 is 2 bytes; 2.5 isn't a size.
    let p = SetSized {
        size: 2.0,
        data_: vec![0xab, 0xcd],
    };
    let want = [0x40, 0, 0, 0, 0xab, 0xcd];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetSized::decode(&want).unwrap(), p);
    let got = SetSized::decode(&[0x40, 0x20, 0, 0, 1, 2]).unwrap_err();
    assert_eq!(got.kind(), "BadSize");
}

#[test]
fn a_size_from_an_absent_argument_is_an_error() {
    // size-absent:runtime-error: Len is there only when Has is 1.
    let p = SetOptional {
        has: 1,
        len_: Some(2),
        data_: vec![0xab, 0xcd],
    };
    let want = [1, 2, 0xab, 0xcd];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetOptional::decode(&want).unwrap(), p);
    let absent = SetOptional {
        has: 0,
        len_: None,
        data_: Vec::new(),
    };
    assert_eq!(absent.to_bytes().unwrap_err().kind(), "Missing");
    assert_eq!(SetOptional::decode(&[0]).unwrap_err().kind(), "Missing");
}

#[test]
fn yamcs_array_in_array_argument() {
    // Yamcs's ArrayInArrayArgTest: 0002 | 02 00AB 00CD | 01 0088.
    let p = SetBatches {
        batch: vec![
            BatchType {
                used: Some(2),
                words: vec![0xab, 0xcd],
            },
            BatchType {
                used: Some(1),
                words: vec![0x88],
            },
        ],
    };
    let want = [0, 2, 2, 0, 0xab, 0, 0xcd, 1, 0, 0x88];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetBatches::decode(&want).unwrap(), p);
    // A count that doesn't match its array.
    let wrong = SetBatches {
        batch: vec![BatchType {
            used: Some(3),
            words: vec![0xab],
        }],
    };
    assert_eq!(wrong.to_bytes().unwrap_err().kind(), "BadSize");
    // A count left out is filled in from its array's length, as Yamcs
    // does.
    let left_out = SetBatches {
        batch: vec![
            BatchType {
                used: Some(2),
                words: vec![0xab, 0xcd],
            },
            BatchType {
                used: None,
                words: vec![0x88],
            },
        ],
    };
    assert_eq!(left_out.to_bytes().unwrap(), want);
    let none = SetBatches {
        batch: left_out
            .batch
            .iter()
            .map(|b| BatchType {
                used: None,
                ..b.clone()
            })
            .collect(),
    };
    assert_eq!(none.to_bytes().unwrap(), want);
    // One its type's ValidRange (0 to 4) doesn't allow.
    let long = SetBatches {
        batch: vec![BatchType {
            used: None,
            words: vec![1; 5],
        }],
    };
    assert_eq!(long.to_bytes().unwrap_err().kind(), "OutOfRange");
}

#[test]
fn yamcs_count_from_an_enclosing_aggregate() {
    // Row's Cells is counted by Width, a member of the Group around Row.
    let p = SetGroup {
        group: GroupType {
            width: 2,
            row: RowType {
                tag: 1,
                cells: vec![0xab, 0xcd],
            },
        },
    };
    let want = [2, 1, 0, 0xab, 0, 0xcd];
    assert_eq!(p.to_bytes().unwrap(), want);
    assert_eq!(SetGroup::decode(&want).unwrap(), p);
    let mut wrong = p.clone();
    wrong.group.width = 3;
    assert_eq!(wrong.to_bytes().unwrap_err().kind(), "BadSize");
}

#[test]
fn a_signed_checksum_field_holds_the_check_in_its_raw_bits() {
    // check-field:raw-bits: RawSum's raw bits are the XOR of RawData.
    let p = Raw { raw_data: 0xf0 };
    assert_eq!(p.to_bytes().unwrap(), [0xf0, 0xf0]);
    assert_eq!(Raw::decode(&[0xf0, 0xf0]).unwrap(), p);
    assert!(matches!(
        Raw::decode(&[0xf0, 0x0f]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn a_check_wider_than_its_field_is_cut_to_its_low_bits() {
    // check-size:low-bits: CutSum is the low byte of the sum16 of CutA and
    // CutB, 0xF0 + 0x20 = 0x110.
    let p = Cut {
        cut_a: 0xf0,
        cut_b: 0x20,
    };
    assert_eq!(p.to_bytes().unwrap(), [0xf0, 0x20, 0x10]);
    assert_eq!(Cut::decode(&[0xf0, 0x20, 0x10]).unwrap(), p);
    assert!(matches!(
        Cut::decode(&[0xf0, 0x20, 0x11]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn a_check_narrower_than_its_field_needs_zeros_above_it() {
    // check-size:low-bits: PadSum's low byte is the sum8 of PadA and
    // PadB, 0xF0 + 0x20 = 0x110, its high byte zero, which decoding needs.
    let p = Padded {
        pad_a: 0xf0,
        pad_b: 0x20,
    };
    assert_eq!(p.to_bytes().unwrap(), [0xf0, 0x20, 0, 0x10]);
    assert_eq!(Padded::decode(&[0xf0, 0x20, 0, 0x10]).unwrap(), p);
    assert!(matches!(
        Padded::decode(&[0xf0, 0x20, 1, 0x10]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn reflect_data_counts_without_a_written_direction() {
    // crc-direction:direction-wins: ReflCrc's CRC-8 has reflectData and
    // no direction, so its data is reflected, data-reflect:reflect-bits
    // reflecting the bits of each byte (ambiguous 11): 01 is taken as 80,
    // whose CRC-8 (polynomial 07) is 89; unreflected it would be 07.
    let p = Reflected { refl_data: 1 };
    assert_eq!(p.to_bytes().unwrap(), [1, 0x89]);
    assert_eq!(Reflected::decode(&[1, 0x89]).unwrap(), p);
    assert!(matches!(
        Reflected::decode(&[1, 0x07]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn a_base_size_is_shared_with_derived_packets() {
    // Hdr's 32 bits size its own packet, and, under
    // inherited-size:whole-packet, the whole of Kid's, which has no size
    // of its own.
    let hdr = Hdr { hdr_i: 2 };
    assert_eq!(hdr.to_bytes().unwrap(), [2, 0, 0, 0]);
    let kid = Kid { kid_x: 0xaa };
    assert_eq!(kid.to_bytes().unwrap(), [1, 0xaa, 0, 0]);
    assert_eq!(Kid::decode(&[1, 0xaa, 0, 0]).unwrap(), kid);
    assert_eq!(Hdr::decode(&[2, 0, 0, 0]).unwrap(), hdr);
    // Decoding the base picks whichever matches, each 4 bytes.
    assert_eq!(
        HdrKind::decode_prefix(&[2, 0, 0, 0, 9]).unwrap(),
        (HdrKind::Hdr(hdr), 4)
    );
    assert_eq!(
        HdrKind::decode_prefix(&[1, 0xaa, 0, 0, 9]).unwrap(),
        (HdrKind::Kid(kid), 4)
    );
}

#[test]
fn each_copy_is_checked_on_its_own() {
    // Each copy's sum8 covers RecA (undefined 31), its byte
    // before RecS, as the check stops at its field.
    let p = Summed {
        rec: vec![
            Rec { rec_a: 1, rec_s: 0 },
            Rec {
                rec_a: 0x12,
                rec_s: 0,
            },
        ],
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [2, 1, 1, 0x12, 0x12]);
    let back = Summed::decode(&bytes).unwrap();
    assert_eq!(back.rec[0], Rec { rec_a: 1, rec_s: 1 });
    assert_eq!(back.rec[1].rec_s, 0x12);
    let mut bad = bytes.clone();
    bad[4] = 0x13;
    assert!(matches!(
        Summed::decode(&bad),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn a_boolean_names_the_parameter_an_indirect_entry_holds() {
    // indirect-boolean:string: true is PickTemp, false PickVolt.
    let temp = Picked {
        pick_sel: true,
        pick_temp: Some(0x42),
        pick_volt: None,
    };
    assert_eq!(temp.to_bytes().unwrap(), [1, 0x42]);
    assert_eq!(Picked::decode(&[1, 0x42]).unwrap(), temp);
    let volt = Picked {
        pick_sel: false,
        pick_temp: None,
        pick_volt: Some(0x1234),
    };
    assert_eq!(volt.to_bytes().unwrap(), [0, 0x12, 0x34]);
    assert_eq!(Picked::decode(&[0, 0x12, 0x34]).unwrap(), volt);
}

#[test]
fn a_comparison_with_an_absent_value_is_false() {
    // absent-compare:false: AbsOpt absent, so neither < nor != holds, with
    // AbsRef or with the constant 9.
    let none = Absent {
        abs_flag: 0,
        abs_opt: None,
        abs_ref: 5,
        abs_low: None,
        abs_diff: None,
        abs_not: None,
    };
    assert_eq!(none.to_bytes().unwrap(), [0, 5]);
    assert_eq!(Absent::decode(&[0, 5]).unwrap(), none);
    // AbsOpt 3 is below AbsRef 5, and differs from it and from 9.
    let both = Absent {
        abs_flag: 1,
        abs_opt: Some(3),
        abs_ref: 5,
        abs_low: Some(7),
        abs_diff: Some(8),
        abs_not: Some(6),
    };
    assert_eq!(both.to_bytes().unwrap(), [1, 3, 5, 7, 8, 6]);
    assert_eq!(Absent::decode(&[1, 3, 5, 7, 8, 6]).unwrap(), both);
    // AbsOpt 5 is neither below nor other than AbsRef, but isn't 9.
    let same = Absent::decode(&[1, 5, 5, 6]).unwrap();
    assert_eq!(
        (same.abs_low, same.abs_diff, same.abs_not),
        (None, None, Some(6))
    );
}

#[test]
fn a_whole_array_or_aggregate_equals_a_json_value() {
    // compare-whole:json-equal: [1, 2] and {"Lo": 3, "Hi": 4}.
    let hit = Whole {
        whole_arr: vec![1, 2],
        whole_agg: LoHi { lo: 3, hi: 4 },
        whole_hit: Some(9),
        whole_agg_hit: Some(10),
    };
    assert_eq!(hit.to_bytes().unwrap(), [1, 2, 3, 4, 9, 10]);
    assert_eq!(Whole::decode(&[1, 2, 3, 4, 9, 10]).unwrap(), hit);
    let miss = Whole::decode(&[1, 3, 3, 5]).unwrap();
    assert_eq!((miss.whole_hit, miss.whole_agg_hit), (None, None));
}

#[test]
fn strings_binary_data_and_booleans_are_ordered() {
    // order-kinds:natural: "A" < "M", 0103 > 0102, true > false and
    // "A" < "B" all hold.
    let all = Ordered {
        ord_name: "A".into(),
        ord_other: "B".into(),
        ord_blob: vec![1, 3],
        ord_flag: true,
        ord_text: Some(5),
        ord_bits: Some(6),
        ord_on: Some(7),
        ord_pair: Some(8),
    };
    let want = [0x41, 0x42, 1, 3, 1, 5, 6, 7, 8];
    assert_eq!(all.to_bytes().unwrap(), want);
    assert_eq!(Ordered::decode(&want).unwrap(), all);
    // "Z" < "M", 0102 > 0102, false > false and "Z" < "B" don't.
    let none = Ordered::decode(&[0x5a, 0x42, 1, 2, 0]).unwrap();
    assert_eq!(
        (none.ord_text, none.ord_bits, none.ord_on, none.ord_pair),
        (None, None, None, None)
    );
}

#[test]
fn a_criterion_on_a_checksum_field_reads_the_value_computed() {
    // check-criteria:computed: ChkFive's ChkSum, the XOR of ChkData, is
    // 5, checked once the check is verified or written.
    let five = ChkFive { chk_data: 5 };
    assert_eq!(five.to_bytes().unwrap(), [5, 5]);
    assert_eq!(ChkFive::decode(&[5, 5]).unwrap(), five);
    let four = ChkFive { chk_data: 4 };
    assert!(matches!(four.to_bytes(), Err(PacketError::Mismatch { .. })));
    assert!(matches!(
        ChkFive::decode(&[4, 4]),
        Err(PacketError::Mismatch { .. })
    ));
    assert!(matches!(
        ChkFive::decode(&[5, 6]),
        Err(PacketError::BadChecksum { .. })
    ));
    // Classified: the check first, then the criteria.
    assert_eq!(
        ChkBaseKind::decode(&[5, 5]).unwrap(),
        ChkBaseKind::ChkFive(five)
    );
    assert_eq!(
        ChkBaseKind::decode(&[9, 9]).unwrap(),
        ChkBaseKind::ChkNine(ChkNine {})
    );
    assert!(matches!(
        ChkBaseKind::decode(&[4, 4]),
        Err(PacketError::NoMatch { .. })
    ));
    assert!(matches!(
        ChkBaseKind::decode(&[5, 6]),
        Err(PacketError::BadChecksum { .. })
    ));
    // ChkTail, which ChkQ includes, requires ChkSum2 to be 5.
    let q = ChkQ {
        chk_data2: 5,
        chk_b: 1,
        chk_c: 2,
    };
    assert_eq!(q.to_bytes().unwrap(), [5, 5, 1, 2]);
    assert_eq!(ChkQ::decode(&[5, 5, 1, 2]).unwrap(), q);
    let wrong = ChkQ {
        chk_data2: 4,
        ..q.clone()
    };
    assert!(matches!(
        wrong.to_bytes(),
        Err(PacketError::Mismatch { .. })
    ));
    assert!(matches!(
        ChkQ::decode(&[4, 4, 1, 2]),
        Err(PacketError::Mismatch { .. })
    ));
    assert!(matches!(
        ChkQ::decode(&[5, 6, 1, 2]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn an_absent_value_is_below_any_other() {
    // absent-compare:absent-lowest: AbsOpt absent is below AbsRef, and differs
    // from it and from the constant 9.
    use demo_assigned_absent_lowest::Absent;
    let none = Absent {
        abs_flag: 0,
        abs_opt: None,
        abs_ref: 5,
        abs_low: Some(7),
        abs_diff: Some(8),
        abs_not: Some(6),
    };
    assert_eq!(none.to_bytes().unwrap(), [0, 5, 7, 8, 6]);
    assert_eq!(Absent::decode(&[0, 5, 7, 8, 6]).unwrap(), none);
    // Present, AbsOpt compares as any value does: 5 is neither below nor
    // other than AbsRef, but isn't 9.
    let same = Absent::decode(&[1, 5, 5, 6]).unwrap();
    assert_eq!(
        (same.abs_low, same.abs_diff, same.abs_not),
        (None, None, Some(6))
    );
    let both = Absent::decode(&[1, 3, 5, 7, 8, 6]).unwrap();
    assert_eq!((both.abs_low, both.abs_diff), (Some(7), Some(8)));
}

#[test]
fn copies_with_no_entries_take_only_their_offsets() {
    // Three empty copies, with 8 bits between each.
    let p = Hollow {
        empty: vec![Empty {}, Empty {}, Empty {}],
        hol_c: 5,
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [3, 0, 0, 5]);
    assert_eq!(Hollow::decode(&bytes).unwrap(), p);
}

#[test]
fn a_named_base_is_the_only_base() {
    // command-base-other:named: Named is NamedOtherContainer's NoMark, 1,
    // of the CommandContainerSet, then its own NdX; NamedBase's container
    // isn't sent.
    let p = Named { nd_x: 2 };
    assert_eq!(p.to_bytes().unwrap(), [1, 2]);
    assert_eq!(Named::decode(&[1, 2]).unwrap(), p);
}

#[test]
fn an_included_containers_check_is_made() {
    // SumBox's sum8 covers BoxA, its byte before BoxS.
    let p = SendBox {
        sb_n: 9,
        box_a: 0x21,
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [9, 0x21, 0x21]);
    assert_eq!(SendBox::decode(&bytes).unwrap(), p);
    assert!(matches!(
        SendBox::decode(&[9, 0x21, 0x20]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn a_checksum_field_is_an_operand_as_received() {
    // OpS, the sum8 of OpX, is 5; OpY is its raw 10 + 5.
    let p = OpSum::decode(&[5, 5, 10]).unwrap();
    assert_eq!((p.op_x, p.op_y), (5, 15.0));
    assert!(matches!(
        OpSum::decode(&[5, 6, 10]),
        Err(PacketError::BadChecksum { .. })
    ));
    // A MathOperationCalibrator isn't inverted.
    assert!(matches!(
        p.to_bytes(),
        Err(PacketError::NotInvertible { .. })
    ));
}

#[test]
fn an_included_containers_base_check_is_made() {
    // SumBase's sum8 covers SumKid from its start: KidA alone.
    let p = HoldSum {
        hold_n: 9,
        kid_a: 0x21,
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [9, 0x21, 0x21]);
    assert_eq!(HoldSum::decode(&bytes).unwrap(), p);
    assert!(matches!(
        HoldSum::decode(&[9, 0x21, 0x20]),
        Err(PacketError::BadChecksum { .. })
    ));
}

/// XORs every byte with a key, what each XOR transform of the tests does.
///
/// # Arguments
///
/// * `k`   - The key.
/// * `b`   - The bytes.
/// * `out` - Where the result goes, as much of it as fits.
///
/// # Returns
///
/// How many bytes it takes and makes: all of `b`.
fn xor(k: u8, b: &[u8], out: &mut [u8]) -> usize {
    for (o, &x) in out.iter_mut().zip(b) {
        *o = x ^ k;
    }
    b.len()
}

/// XORs every byte with 0x5A, as `Unflip` does.
///
/// # Arguments
///
/// * `b`   - The bytes on the wire.
/// * `out` - Where the bytes it makes go.
///
/// # Returns
///
/// How many bytes it took and how many it made.
fn unflip(b: &[u8], out: &mut [u8]) -> Option<(usize, usize)> {
    let n = xor(0x5A, b, out);
    Some((n, n))
}

/// XORs every byte with 0x5A, as `Flip` does.
///
/// # Arguments
///
/// * `b`   - The bytes before the transform.
/// * `out` - Where the bytes on the wire go.
///
/// # Returns
///
/// How many bytes it made.
fn flip(b: &[u8], out: &mut [u8]) -> Option<usize> {
    Some(xor(0x5A, b, out))
}

#[test]
fn an_included_containers_base_transform_is_made() {
    // FlipBase's transform takes FlipA alone: 1 is 0x5B on the wire.
    hooks::UNFLIP.set(unflip).ok();
    hooks::FLIP.set(flip).ok();
    let p = HoldFlip {
        hold_n: 9,
        flip_a: 1,
        flip_b: 7,
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [9, 0x5B, 7]);
    assert_eq!(HoldFlip::decode(&bytes).unwrap(), p);
}

#[test]
fn each_sized_transformed_copy_is_checked_on_its_own() {
    // Each copy checked (undefined 31), its size from FlLen, read before the
    // copies: each copy's sum8 covers its FlA before Flip XORs its two
    // bytes with 0x5A, so 01 01 is 5B 5B on the wire and 12 12 is 48 48.
    hooks::UNFLIP.set(unflip).ok();
    hooks::FLIP.set(flip).ok();
    let p = FlipSummed {
        fl_len: 2,
        flip_rec: vec![
            FlipRec { fl_a: 1, fl_s: 0 },
            FlipRec {
                fl_a: 0x12,
                fl_s: 0,
            },
        ],
    };
    let bytes = p.to_bytes().unwrap();
    assert_eq!(bytes, [2, 2, 0x5B, 0x5B, 0x48, 0x48]);
    let back = FlipSummed::decode(&bytes).unwrap();
    assert_eq!(back.flip_rec[0], FlipRec { fl_a: 1, fl_s: 1 });
    assert_eq!(back.flip_rec[1].fl_s, 0x12);
    let mut bad = bytes.clone();
    bad[5] = 0x49;
    assert!(matches!(
        FlipSummed::decode(&bad),
        Err(PacketError::BadChecksum { .. })
    ));
    // FlLen is a field the application sets: 3 bytes on the wire, where
    // Flip makes 2, fails.
    let wrong = FlipSummed { fl_len: 3, ..p };
    assert_eq!(wrong.to_bytes().unwrap_err().kind(), "BadSize");
}

#[test]
fn a_conditional_checksum_field_in_transformed_data_is_checked() {
    // GaS, the sum8 of GaC, is in GateBox when GaC is 1, and Flip XORs
    // GateBox with 0x5A: GaS 1 is 0x5B on the wire, GaF 7 is 0x5D. Before,
    // GaS's IncludeCondition was refused.
    hooks::UNFLIP.set(unflip).ok();
    hooks::FLIP.set(flip).ok();
    let p = GatedSum {
        ga_c: 1,
        ga_g: None,
        ga_f: 7,
        ga_d: 9,
    };
    assert_eq!(p.to_bytes().unwrap(), [1, 0x5B, 0x5D, 9]);
    assert_eq!(GatedSum::decode(&[1, 0x5B, 0x5D, 9]).unwrap(), p);
    assert!(matches!(
        GatedSum::decode(&[1, 0x5C, 0x5D, 9]),
        Err(PacketError::BadChecksum { .. })
    ));
    // Without GaS, GaG 3 is 0x59.
    let q = GatedSum {
        ga_c: 2,
        ga_g: Some(3),
        ..p
    };
    assert_eq!(q.to_bytes().unwrap(), [2, 0x59, 0x5D, 9]);
    assert_eq!(GatedSum::decode(&[2, 0x59, 0x5D, 9]).unwrap(), q);
}

#[test]
fn a_conditional_checksum_field_covering_later_bits_is_checked() {
    // LaS, in LateBox when GaC is 1, is the sum8 of GaD, 9, after it: 9
    // is 0x53 on the wire.
    hooks::UNFLIP.set(unflip).ok();
    hooks::FLIP.set(flip).ok();
    let p = LateSum {
        ga_c: 1,
        ga_g: None,
        ga_f: 7,
        ga_d: 9,
    };
    assert_eq!(p.to_bytes().unwrap(), [1, 0x53, 0x5D, 9]);
    assert_eq!(LateSum::decode(&[1, 0x53, 0x5D, 9]).unwrap(), p);
    assert!(matches!(
        LateSum::decode(&[1, 0x52, 0x5D, 9]),
        Err(PacketError::BadChecksum { .. })
    ));
    let q = LateSum {
        ga_c: 2,
        ga_g: Some(3),
        ..p
    };
    assert_eq!(q.to_bytes().unwrap(), [2, 0x59, 0x5D, 9]);
    assert_eq!(LateSum::decode(&[2, 0x59, 0x5D, 9]).unwrap(), q);
}

#[test]
fn a_segmented_checksum_field_is_computed_where_it_starts() {
    // segmented-check:first-segment: SpS, the sum8 of SpX's bytes 5A and
    // 01, is 5B: 5 in its first segment, B in its second, after SpY.
    let p = SplitSum {
        sp_x: 0x5A01,
        sp_y: 0x33,
    };
    assert_eq!(p.to_bytes().unwrap(), [0x5A, 0x01, 0x53, 0x3B]);
    assert_eq!(SplitSum::decode(&[0x5A, 0x01, 0x53, 0x3B]).unwrap(), p);
    assert!(matches!(
        SplitSum::decode(&[0x5A, 0x01, 0x53, 0x3C]),
        Err(PacketError::BadChecksum { .. })
    ));
    // SlS, the sum16 of F0 and 20, is 0110, little-endian 10 01.
    let q = SplitLe {
        sp_x: 0xF020,
        sp_y: 0x33,
    };
    assert_eq!(q.to_bytes().unwrap(), [0xF0, 0x20, 0x10, 0x33, 0x01]);
    assert_eq!(SplitLe::decode(&[0xF0, 0x20, 0x10, 0x33, 0x01]).unwrap(), q);
    assert!(matches!(
        SplitLe::decode(&[0xF0, 0x20, 0x10, 0x33, 0x02]),
        Err(PacketError::BadChecksum { .. })
    ));
}

#[test]
fn an_alarm_reads_a_checksum_field_as_received() {
    // SwA has a watch range to 5 when SwS, the sum8 of SwX, is 7; SwB's
    // level is SumLevel's of SwS: 2, a warning, when it is 7.
    hooks::SUM_LEVEL
        .set(|x| Some(if x.s == 7 { 2 } else { 0 }))
        .ok();
    let level = |bytes: &[u8], field: &str| {
        let p = SumWatch::decode(bytes).unwrap();
        let mut out = tcsxtce::packet::Alarms::<{ SumWatch::ALARMS }>::new();
        p.alarms(&mut out).unwrap();
        out.as_slice()
            .iter()
            .find(|a| a.pattern == field)
            .and_then(|a| a.level)
    };
    use tcsxtce::packet::AlarmLevel;
    assert_eq!(level(&[7, 7, 5, 0], "sw_a"), Some(AlarmLevel::Watch));
    assert_eq!(level(&[7, 7, 4, 0], "sw_a"), Some(AlarmLevel::Normal));
    assert_eq!(level(&[8, 8, 5, 0], "sw_a"), Some(AlarmLevel::Normal));
    assert_eq!(level(&[7, 7, 4, 0], "sw_b"), Some(AlarmLevel::Warning));
    assert_eq!(level(&[8, 8, 4, 0], "sw_b"), Some(AlarmLevel::Normal));
    // SwX is valid only when SwS is 7.
    let valid = |bytes: &[u8]| {
        let p = SumWatch::decode(bytes).unwrap();
        p.validity().unwrap().as_slice()[0].valid
    };
    assert_eq!(valid(&[7, 7, 4, 0]), Some(true));
    assert_eq!(valid(&[8, 8, 4, 0]), Some(false));
}

/// XORs every byte with the key, its input, as `Unkey` does.
///
/// # Arguments
///
/// * `i`   - The inputs: the key, KeyK.
/// * `b`   - The bytes on the wire.
/// * `out` - Where the bytes it makes go.
///
/// # Returns
///
/// How many bytes it took and how many it made.
fn unkey(
    i: &hooks::UnkeyInputs,
    b: &[u8],
    out: &mut [u8],
) -> Option<(usize, usize)> {
    let n = xor(i.key, b, out);
    Some((n, n))
}

/// XORs every byte with the key, its input, as `Key` does.
///
/// # Arguments
///
/// * `i`   - The inputs: the key, KeyK.
/// * `b`   - The bytes before the transform.
/// * `out` - Where the bytes on the wire go.
///
/// # Returns
///
/// How many bytes it made.
fn key(i: &hooks::KeyInputs, b: &[u8], out: &mut [u8]) -> Option<usize> {
    Some(xor(i.key, b, out))
}

/// Takes a byte as the key plus the seconds over the step, as `Unclock`
/// does.
///
/// # Arguments
///
/// * `i` - The inputs: the key, KeyK, and the Constant step.
/// * `b` - The bytes on the wire.
///
/// # Returns
///
/// How many bytes it took, and the seconds.
fn unclock(i: &hooks::UnclockInputs<'_>, b: &[u8]) -> Option<(usize, f64)> {
    let step: f64 = i.step.parse().ok()?;
    Some((1, f64::from(b.first()?.wrapping_sub(i.key)) * step))
}

/// Writes the seconds over the step, plus the key, as a byte, as `Clock`
/// does.
///
/// # Arguments
///
/// * `i`   - The inputs: the key, KeyK, and the Constant step.
/// * `s`   - The seconds.
/// * `out` - Where the byte goes.
///
/// # Returns
///
/// How many bytes it made.
fn clock(i: &hooks::ClockInputs<'_>, s: f64, out: &mut [u8]) -> Option<usize> {
    let step: f64 = i.step.parse().ok()?;
    *out.first_mut()? = ((s / step) as u8).wrapping_add(i.key);
    Some(1)
}

/// Sums the bytes covered, the key and the bias, as `KeySum` does.
///
/// # Arguments
///
/// * `i`     - The inputs: the key, KeyK, and the Constant bias.
/// * `d`     - The packet's bytes.
/// * `start` - The first bit covered.
/// * `end`   - The bit after the last.
///
/// # Returns
///
/// The sum, or `None`, which fails the check, when the bias isn't a
/// number.
fn key_sum(
    i: &hooks::KeySumInputs<'_>,
    d: &[u8],
    start: usize,
    end: usize,
) -> Option<u64> {
    let bias: u64 = i.bias.parse().ok()?;
    let bytes: u64 = d[start / 8..end / 8].iter().map(|&b| u64::from(b)).sum();
    Some(bytes + u64::from(i.key) + bias)
}

/// Sets the functions of Keyed's algorithms, which are given inputs.
fn keyed_hooks() {
    hooks::UNKEY.set(unkey).ok();
    hooks::KEY.set(key).ok();
    hooks::UNCLOCK.set(unclock).ok();
    hooks::CLOCK.set(clock).ok();
    hooks::KEY_SUM.set(key_sum).ok();
}

#[test]
fn transforms_and_a_checksum_are_given_their_inputs() {
    // KeyK 0x10 is the key: KeyB 01 02 is 11 12 on the wire, KeyT 6 s is
    // 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the sum of
    // 10 11 12 13 15, 5B, plus the key and the bias 3: 6E. Before, the
    // InputSets were refused.
    keyed_hooks();
    let p = Keyed {
        key_k: 0x10,
        key_b: vec![1, 2],
        key_t: 6.0,
        key_c: 5,
    };
    let bytes = [0x10, 0x11, 0x12, 0x13, 0x15, 0x6E];
    assert_eq!(p.to_bytes().unwrap(), bytes);
    assert_eq!(Keyed::decode(&bytes).unwrap(), p);
    assert!(matches!(
        Keyed::decode(&[0x10, 0x11, 0x12, 0x13, 0x15, 0x6F]),
        Err(PacketError::BadChecksum { .. })
    ));
    // Key 0x20: 21 22, 23, 25, and 20 + 21 + 22 + 23 + 25 + 20 + 3, CE.
    let q = Keyed { key_k: 0x20, ..p };
    let bytes = [0x20, 0x21, 0x22, 0x23, 0x25, 0xCE];
    assert_eq!(q.to_bytes().unwrap(), bytes);
    assert_eq!(Keyed::decode(&bytes).unwrap(), q);
}

#[test]
fn an_argument_transform_is_given_an_argument() {
    // SealData A0 0B is XORed with SealKey 0F on the wire: AF 04.
    hooks::UNSEAL
        .set(|i, b, out| {
            let n = xor(i.seal_key, b, out);
            Some((n, n))
        })
        .ok();
    hooks::SEAL
        .set(|i, b, out| Some(xor(i.seal_key, b, out)))
        .ok();
    let p = SetSealed {
        seal_key: 0x0F,
        seal_data: vec![0xA0, 0x0B],
    };
    assert_eq!(p.to_bytes().unwrap(), [0x0F, 0xAF, 0x04]);
    assert_eq!(SetSealed::decode(&[0x0F, 0xAF, 0x04]).unwrap(), p);
}

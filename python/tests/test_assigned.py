"""Tests of the codecs generated from tests/mission/demo-assigned.xtce.

They are generated with ``--resolve-open included-assignment:fixed``:
every copy of an included container that an argument assignment fixes is
written by the codec, and has no field; with ``--match-implementation
negative-size:yamcs``, which reads binary data of size -1 much as Yamcs
does; and with the other resolutions tests/mission/demo-assigned.options lists,
each tested here. """

import dataclasses
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "mission"))

import demo_assigned as asg  # noqa: E402
from tcsxtce.packet import AlarmLevel, PacketError  # noqa: E402


def xor(b, k):
    """XORs every byte with a key, what each XOR transform of the tests
    does.

    Args:
        b: The bytes.
        k: The key.

    Returns:
        The bytes it made.
    """
    return bytes(x ^ k for x in b)


def unflip(b):
    """XORs every byte with 0x5A, as Unflip does.

    Args:
        b: The bytes on the wire.

    Returns:
        How many bytes it took, and the bytes it made.
    """
    return len(b), xor(b, 0x5A)


def flip(b):
    """XORs every byte with 0x5A, as Flip does.

    Args:
        b: The bytes before the transform.

    Returns:
        The bytes on the wire.
    """
    return xor(b, 0x5A)


def unkey(b, key):
    """XORs every byte with the key, its input, as Unkey does.

    Args:
        b:   The bytes on the wire.
        key: The key, KeyK.

    Returns:
        How many bytes it took, and the bytes it made.
    """
    return len(b), xor(b, key)


def key(b, key):
    """XORs every byte with the key, its input, as Key does.

    Args:
        b:   The bytes before the transform.
        key: The key, KeyK.

    Returns:
        The bytes on the wire.
    """
    return xor(b, key)


def unclock(b, key, step):
    """Takes a byte as the key plus the seconds over the step, as Unclock
    does.

    Args:
        b:    The bytes on the wire.
        key:  The key, KeyK.
        step: The Constant step, as text.

    Returns:
        How many bytes it took, and the seconds.
    """
    return 1, ((b[0] - key) & 0xFF) * float(step)


def clock(s, key, step):
    """Writes the seconds over the step, plus the key, as a byte, as Clock
    does.

    Args:
        s:    The seconds.
        key:  The key, KeyK.
        step: The Constant step, as text.

    Returns:
        The byte.
    """
    return bytes([(int(s / float(step)) + key) & 0xFF])


def key_sum(data, start, end, key, bias):
    """Sums the bytes covered, the key and the bias, as KeySum does.

    Args:
        data:  The packet's bytes.
        start: The first bit covered.
        end:   The bit after the last.
        key:   The key, KeyK.
        bias:  The Constant bias, as text.

    Returns:
        The sum.
    """
    return sum(data[start // 8:end // 8]) + key + int(bias)

class AssignedTest(unittest.TestCase):
    """Copies of an included container that an assignment fixes."""

    def assert_mismatch(self, cls, data: bytes):
        """Checks that decoding fails, as each copy's LimitKind must be 7.

        Args:
            cls:  The packet's class.
            data: The packet.
        """
        with self.assertRaises(PacketError) as e:
            cls.decode(data)
        self.assertEqual(e.exception.kind, "Mismatch")

    def test_a_conditional_copy_writes_what_it_is_fixed_at(self):
        both = asg.SetLimits(both=True, lo=1, hi=2, lo2=3, hi2=4)
        data = both.to_bytes()
        self.assertEqual(data, bytes([1, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4]))
        self.assertEqual(asg.SetLimits.decode(data), both)
        one = asg.SetLimits(both=False, lo=1, hi=2)
        self.assertEqual(one.to_bytes(), bytes([0, 7, 0, 1, 0, 2]))
        self.assert_mismatch(asg.SetLimits, data[:6] + b"\x08" + data[7:])

    def test_a_repeated_copy_writes_what_it_is_fixed_at(self):
        many = asg.SetMany(limits_container=[asg.LimitsContainer(lo=1, hi=2),
                                             asg.LimitsContainer(lo=3, hi=4)])
        data = many.to_bytes()
        self.assertEqual(data, bytes([2, 7, 0, 1, 0, 2, 7, 0, 3, 0, 4]))
        self.assertEqual(asg.SetMany.decode(data), many)
        self.assert_mismatch(asg.SetMany, data[:6] + b"\x08" + data[7:])

    def test_a_fixed_count_gives_a_fixed_size(self):
        samples = asg.SetSamples(
            samples_container=[
                asg.SamplesContainer(values=[1, 2, 3], blob=b"abc"),
                asg.SamplesContainer(values=[4, 5, 6], blob=b"def")])
        data = samples.to_bytes()
        self.assertEqual(data,
                         bytes([2, 3, 1, 2, 3]) + b"abc" + bytes([3, 4, 5, 6])
                         + b"def")
        self.assertEqual(asg.SetSamples.decode(data), samples)
        with self.assertRaises(PacketError) as e:
            asg.SetSamples.decode(data[:1] + b"\x02" + data[2:])
        self.assertEqual(e.exception.kind, "Mismatch")
        with self.assertRaises(PacketError):
            asg.SetSamples(samples_container=[
                               asg.SamplesContainer(values=[1, 2],
                                                    blob=b"abc")]).to_bytes()


    def test_a_condition_inside_a_condition_holds_only_when_both_do(self):
        everything = asg.SetNested(outer=1, mid=2, extra=9)
        data = everything.to_bytes()
        self.assertEqual(data, bytes([1, 2, 9]))
        self.assertEqual(asg.SetNested.decode(data), everything)
        inner = asg.SetNested(outer=1, mid=3)
        self.assertEqual(inner.to_bytes(), bytes([1, 3]))
        self.assertEqual(asg.SetNested.decode(bytes([1, 3])), inner)
        self.assertEqual(asg.SetNested.decode(bytes([0])),
                         asg.SetNested(outer=0))

    def test_a_gap_before_an_entry_is_skipped_ahead(self):
        p = asg.SetGapped(early=5, late=6)
        self.assertEqual(p.to_bytes(), bytes([5, 0, 6]))
        self.assertEqual(asg.SetGapped.decode(bytes([5, 0xff, 6])), p)

    def test_a_string_has_the_characters_its_size_range_allows(self):
        def packet(s):
            """Gives a call sign as its packet holds it.

            Args:
                s: The call sign.

            Returns:
                A 32-bit length, then the UTF-8.
            """
            b = s.encode()
            return len(b).to_bytes(4, "big") + b

        # Its SizeRangeInCharacters restricts the character set
        # (contradictory 8): code points 33 to 126, whatever the length.
        for s in ["a", "W1AW", "K9~X-ABCDEFGHIJ"]:
            p = asg.SetCallSign(call_sign=s)
            self.assertEqual(p.to_bytes(), packet(s))
            self.assertEqual(asg.SetCallSign.decode(packet(s)), p)
        # A space, code point 32, and an e with an acute accent, 233.
        for s in ["W1 AW", "\u00e9"]:
            with self.assertRaises(PacketError) as e:
                asg.SetCallSign(call_sign=s).to_bytes()
            self.assertEqual(e.exception.kind, "OutOfRange")
            with self.assertRaises(PacketError) as e:
                asg.SetCallSign.decode(packet(s))
            self.assertEqual(e.exception.kind, "OutOfRange")

    def test_a_string_matches_its_restriction_pattern(self):
        def packet(s):
            """Gives a tag as its packet holds it.

            Args:
                s: The tag.

            Returns:
                A 32-bit length, then the UTF-8.
            """
            b = s.encode()
            return len(b).to_bytes(4, "big") + b

        # ^[A-Z]{2}\d$: two capital letters and a digit, the whole string,
        # as the pattern anchors it at both ends.
        p = asg.SetTag(tag="AB1")
        self.assertEqual(p.to_bytes(), packet("AB1"))
        self.assertEqual(asg.SetTag.decode(packet("AB1")), p)
        # A part that matches isn't enough, nor is a lower-case letter.
        for s in ["ab1", "AB12", "xAB1", "A1"]:
            with self.assertRaises(PacketError) as e:
                asg.SetTag(tag=s).to_bytes()
            self.assertEqual(e.exception.kind, "OutOfRange")
            with self.assertRaises(PacketError) as e:
                asg.SetTag.decode(packet(s))
            self.assertEqual(e.exception.kind, "OutOfRange")

    def test_one_bit_signed_integers_follow_their_encodings_arithmetic(self):
        # signed-one-bit:arithmetic: two's complement holds 0 or -1;
        # sign-magnitude and ones' complement hold 0 in either bit.
        p = asg.SetBits(twos=-1, sign_mag=0, ones_comp=0, spare=0)
        self.assertEqual(p.to_bytes(), bytes([0x80]))
        # Both 1 bits are -0, which is 0, and 0 is written as a 0 bit.
        q = asg.SetBits.decode(bytes([0xE0]))
        self.assertEqual(q, p)
        self.assertEqual(q.to_bytes(), bytes([0x80]))
        self.assertEqual(asg.SetBits.decode(bytes([0])).twos, 0)
        for twos, sign_mag, ones_comp in [(0, -1, 0), (0, 1, 0), (0, 0, -1),
                                          (0, 0, 1), (1, 0, 0)]:
            with self.assertRaises(PacketError) as e:
                asg.SetBits(twos=twos, sign_mag=sign_mag,
                            ones_comp=ones_comp).to_bytes()
            self.assertEqual(e.exception.kind, "OutOfRange")

    def test_bcd_of_12_bits_holds_4_bit_digits(self):
        # bcd-size:nibbles: BCD's 4-bit digit comes first, then its byte;
        # packed BCD has three 4-bit digits.
        p = asg.SetDigits(unpacked=17, packed=345)
        self.assertEqual(p.to_bytes(), bytes([0x10, 0x73, 0x45]))
        self.assertEqual(asg.SetDigits.decode(bytes([0x10, 0x73, 0x45])), p)
        for unpacked, packed in [(100, 0), (0, 1000)]:
            with self.assertRaises(PacketError) as e:
                asg.SetDigits(unpacked=unpacked, packed=packed).to_bytes()
            self.assertEqual(e.exception.kind, "OutOfRange")
        # A byte's high bits must be zero, and each digit at most 9.
        for bad in [[0x1A, 0x73, 0x45], [0xA0, 0x73, 0x45], [0x10, 0x7A, 0x45]]:
            with self.assertRaises(PacketError) as e:
                asg.SetDigits.decode(bytes(bad))
            self.assertEqual(e.exception.kind, "InvalidValue")

    def test_a_calibrated_integer_of_128_bits_is_calibrated_in_doubles(self):
        # wide-calibration:double: the value is 2^40 times the raw 96 bits.
        p = asg.SetScaled(value_=1 << 100)
        want = bytes([0, 0, 0, 0, 0x10] + [0] * 7)
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetScaled.decode(want), p)
        # A raw value of 2^95 is 2^135, which 128 bits can't hold.
        with self.assertRaises(PacketError) as e:
            asg.SetScaled.decode(bytes([0x80] + [0] * 11))
        self.assertEqual(e.exception.kind, "OutOfRange")

    def test_size_minus_one_is_written_whole_and_read_as_none(self):
        # As Yamcs 5.14.2: DataEncodingEncoder.encodeRawBinary writes all
        # of it, DataEncodingDecoder.extractRawBinary reads -1 / 8, 0,
        # bytes.
        p = asg.SetNegative(head=9, blob=bytes([1, 2, 3]), tail=7)
        self.assertEqual(p.to_bytes(), bytes([9, 1, 2, 3, 7]))
        got = asg.SetNegative.decode(bytes([9, 7]))
        self.assertEqual((got.head, got.blob, got.tail), (9, b"", 7))
        # Blob's bytes aren't read back: the packet is too long.
        with self.assertRaises(PacketError):
            asg.SetNegative.decode(bytes([9, 1, 2, 3, 7]))

    def test_each_negative_element_is_read_as_yamcs_reads_one(self):
        """Writes each element whole and reads none, as a lone value."""
        # SequenceEntryProcessor.extractArray and doEncodeRawValue.
        p = asg.SetNegativePair(pair=[bytes([1, 2]), bytes([3])], tail=7)
        self.assertEqual(p.to_bytes(), bytes([1, 2, 3, 7]))
        got = asg.SetNegativePair.decode(bytes([7]))
        self.assertEqual((got.pair, got.tail), ([b"", b""], 7))

    def test_a_member_of_size_minus_eight_is_written_but_not_read(self):
        """Writes a member of size -8 whole; decoding it fails."""
        # -8 / 8 is -1 bytes, which Yamcs's decoding can't make.
        p = asg.SetNegativeRecord(
            record=asg.NegativeRecordType(blob=bytes([1, 2]), last=9))
        self.assertEqual(p.to_bytes(), bytes([1, 2, 9]))
        with self.assertRaises(PacketError):
            asg.SetNegativeRecord.decode(bytes([9]))

    def test_each_copy_reads_a_negative_size_as_yamcs_reads_one(self):
        """Writes each copy's NcBlob whole and reads none."""
        # SequenceContainerProcessor.extract reads each copy so.
        p = asg.NegCopies(
            neg_copy=[asg.NegCopyItem(nc_a=7, nc_blob=bytes([1, 2])),
                      asg.NegCopyItem(nc_a=8, nc_blob=bytes([3]))])
        self.assertEqual(p.to_bytes(), bytes([7, 1, 2, 8, 3]))
        got = asg.NegCopies.decode(bytes([7, 8]))
        self.assertEqual([(c.nc_a, c.nc_blob) for c in got.neg_copy],
                         [(7, b""), (8, b"")])

    def test_a_decoding_algorithm_says_how_much_of_the_rest_it_takes(self):
        def uncount(b):
            """Takes a length byte and that many bytes after it.

            Args:
                b: The rest of the packet.

            Returns:
                How many bytes it took, and the bytes it made.
            """
            return 1 + b[0], bytes(b[1:1 + b[0]])

        def count(b):
            """Writes a length byte and the bytes.

            Args:
                b: The bytes.

            Returns:
                The bytes it made.
            """
            return bytes([len(b)]) + bytes(b)

        asg.HOOKS.update(uncount=uncount, count=count)
        p = asg.SetCounted(counted=bytes([0xaa, 0xbb]), tail=7)
        data = p.to_bytes()
        self.assertEqual(data, bytes([2, 0xaa, 0xbb, 7]))
        self.assertEqual(asg.SetCounted.decode(data), p)

    def test_a_base_size_is_shared_with_derived_packets(self):
        hdr = asg.Hdr(hdr_i=2)
        kid = asg.Kid(kid_x=0xaa)
        self.assertEqual(hdr.to_bytes(), bytes([2, 0, 0, 0]))
        self.assertEqual(kid.to_bytes(), bytes([1, 0xaa, 0, 0]))
        self.assertEqual(asg.HdrKind.decode_prefix(bytes([2, 0, 0, 0, 9])),
                         (hdr, 4))
        self.assertEqual(asg.HdrKind.decode_prefix(bytes([1, 0xaa, 0, 0, 9])),
                         (kid, 4))

    def test_each_copy_is_checked_on_its_own(self):
        p = asg.Summed(
            rec=[asg.Rec(rec_a=1, rec_s=0), asg.Rec(rec_a=0x12, rec_s=0)])
        data = p.to_bytes()
        self.assertEqual(data, bytes([2, 1, 1, 0x12, 0x12]))
        back = asg.Summed.decode(data)
        self.assertEqual([r.rec_s for r in back.rec], [1, 0x12])
        with self.assertRaises(PacketError) as e:
            asg.Summed.decode(data[:4] + b"\x13")
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_copies_with_no_entries_take_only_their_offsets(self):
        p = asg.Hollow(empty=[asg.Empty(), asg.Empty(), asg.Empty()], hol_c=5)
        data = p.to_bytes()
        self.assertEqual(data, bytes([3, 0, 0, 5]))
        self.assertEqual(asg.Hollow.decode(data), p)

    def test_a_named_base_is_the_only_base(self):
        p = asg.Named(nd_x=2)
        self.assertEqual(p.to_bytes(), bytes([1, 2]))
        self.assertEqual(asg.Named.decode(bytes([1, 2])), p)

    def test_an_included_containers_check_is_made(self):
        p = asg.SendBox(sb_n=9, box_a=0x21)
        data = p.to_bytes()
        self.assertEqual(data, bytes([9, 0x21, 0x21]))
        self.assertEqual(asg.SendBox.decode(data), p)
        with self.assertRaises(PacketError) as e:
            asg.SendBox.decode(bytes([9, 0x21, 0x20]))
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_a_checksum_field_is_an_operand_as_received(self):
        p = asg.OpSum.decode(bytes([5, 5, 10]))
        self.assertEqual((p.op_x, p.op_y), (5, 15.0))
        with self.assertRaises(PacketError) as e:
            asg.OpSum.decode(bytes([5, 6, 10]))
        self.assertEqual(e.exception.kind, "BadChecksum")
        with self.assertRaises(PacketError) as e:
            p.to_bytes()
        self.assertEqual(e.exception.kind, "NotInvertible")

    def test_an_included_containers_base_check_is_made(self):
        # SumBase's sum8 covers SumKid from its start: KidA alone.
        p = asg.HoldSum(hold_n=9, kid_a=0x21)
        data = p.to_bytes()
        self.assertEqual(data, bytes([9, 0x21, 0x21]))
        self.assertEqual(asg.HoldSum.decode(data), p)
        with self.assertRaises(PacketError) as e:
            asg.HoldSum.decode(bytes([9, 0x21, 0x20]))
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_an_included_containers_base_transform_is_made(self):
        asg.HOOKS.update(unflip=unflip, flip=flip)
        # FlipBase's transform takes FlipA alone: 1 is 0x5B on the wire.
        p = asg.HoldFlip(hold_n=9, flip_a=1, flip_b=7)
        data = p.to_bytes()
        self.assertEqual(data, bytes([9, 0x5B, 7]))
        self.assertEqual(asg.HoldFlip.decode(data), p)

    def test_each_sized_transformed_copy_is_checked_on_its_own(self):
        # Each copy checked (undefined 31), sized from FlLen, read before the
        # copies: each copy's sum8 covers its FlA before Flip XORs its two
        # bytes with 0x5A, so 01 01 is 5B 5B on the wire and 12 12 is 48 48.
        asg.HOOKS.update(unflip=unflip, flip=flip)
        p = asg.FlipSummed(fl_len=2,
                           flip_rec=[asg.FlipRec(fl_a=1, fl_s=0),
                                     asg.FlipRec(fl_a=0x12, fl_s=0)])
        data = p.to_bytes()
        self.assertEqual(data, bytes([2, 2, 0x5B, 0x5B, 0x48, 0x48]))
        back = asg.FlipSummed.decode(data)
        self.assertEqual([r.fl_s for r in back.flip_rec], [1, 0x12])
        self.assert_bad_checksum(asg.FlipSummed, data[:5] + b"\x49")
        # FlLen is a field the application sets: 3 bytes on the wire,
        # where Flip makes 2, fails.
        with self.assertRaises(PacketError) as e:
            dataclasses.replace(p, fl_len=3).to_bytes()
        self.assertEqual(e.exception.kind, "BadSize")

    def assert_bad_checksum(self, cls, data: bytes):
        """Checks that decoding fails on a checksum.

        Args:
            cls:  The packet's class.
            data: The packet.
        """
        with self.assertRaises(PacketError) as e:
            cls.decode(data)
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_a_conditional_checksum_field_in_transformed_data_is_checked(self):
        # GaS, the sum8 of GaC, is in GateBox when GaC is 1, and Flip XORs
        # GateBox with 0x5A: GaS 1 is 0x5B on the wire, GaF 7 is 0x5D.
        asg.HOOKS.update(unflip=unflip, flip=flip)
        p = asg.GatedSum(ga_c=1, ga_g=None, ga_f=7, ga_d=9)
        self.assertEqual(p.to_bytes(), bytes([1, 0x5B, 0x5D, 9]))
        self.assertEqual(asg.GatedSum.decode(bytes([1, 0x5B, 0x5D, 9])), p)
        self.assert_bad_checksum(asg.GatedSum, bytes([1, 0x5C, 0x5D, 9]))
        # Without GaS, GaG 3 is 0x59.
        q = asg.GatedSum(ga_c=2, ga_g=3, ga_f=7, ga_d=9)
        self.assertEqual(q.to_bytes(), bytes([2, 0x59, 0x5D, 9]))
        self.assertEqual(asg.GatedSum.decode(bytes([2, 0x59, 0x5D, 9])), q)

    def test_a_conditional_checksum_field_covering_later_bits_is_checked(self):
        # LaS, in LateBox when GaC is 1, is the sum8 of GaD, 9, after it: 9
        # is 0x53 on the wire.
        asg.HOOKS.update(unflip=unflip, flip=flip)
        p = asg.LateSum(ga_c=1, ga_g=None, ga_f=7, ga_d=9)
        self.assertEqual(p.to_bytes(), bytes([1, 0x53, 0x5D, 9]))
        self.assertEqual(asg.LateSum.decode(bytes([1, 0x53, 0x5D, 9])), p)
        self.assert_bad_checksum(asg.LateSum, bytes([1, 0x52, 0x5D, 9]))
        q = asg.LateSum(ga_c=2, ga_g=3, ga_f=7, ga_d=9)
        self.assertEqual(q.to_bytes(), bytes([2, 0x59, 0x5D, 9]))
        self.assertEqual(asg.LateSum.decode(bytes([2, 0x59, 0x5D, 9])), q)

    def test_a_segmented_checksum_field_is_computed_where_it_starts(self):
        # segmented-check:first-segment: SpS, the sum8 of SpX's bytes 5A
        # and 01, is 5B: 5 in its first segment, B in its second.
        p = asg.SplitSum(sp_x=0x5A01, sp_y=0x33)
        data = bytes([0x5A, 0x01, 0x53, 0x3B])
        self.assertEqual(p.to_bytes(), data)
        self.assertEqual(asg.SplitSum.decode(data), p)
        self.assert_bad_checksum(asg.SplitSum, bytes([0x5A, 1, 0x53, 0x3C]))
        # SlS, the sum16 of F0 and 20, is 0110, little-endian 10 01.
        q = asg.SplitLe(sp_x=0xF020, sp_y=0x33)
        data = bytes([0xF0, 0x20, 0x10, 0x33, 0x01])
        self.assertEqual(q.to_bytes(), data)
        self.assertEqual(asg.SplitLe.decode(data), q)
        self.assert_bad_checksum(asg.SplitLe,
                                 bytes([0xF0, 0x20, 0x10, 0x33, 0x02]))

    def test_an_alarm_reads_a_checksum_field_as_received(self):
        # SwA has a watch range to 5 when SwS, the sum8 of SwX, is 7; SwB's
        # level is SumLevel's of SwS: 2, a warning, when it is 7.
        asg.HOOKS.update(sum_level=lambda s: 2 if s == 7 else 0)

        def level(data, field):
            """Gives a value's alarm level in a decoded SumWatch.

            Args:
                data:  The packet.
                field: The value's field.

            Returns:
                The level.
            """
            return dict(asg.SumWatch.decode(data).alarms())[field]

        self.assertEqual(level(bytes([7, 7, 5, 0]), "sw_a"), AlarmLevel.WATCH)
        self.assertEqual(level(bytes([7, 7, 4, 0]), "sw_a"), AlarmLevel.NORMAL)
        self.assertEqual(level(bytes([8, 8, 5, 0]), "sw_a"), AlarmLevel.NORMAL)
        self.assertEqual(level(bytes([7, 7, 4, 0]), "sw_b"), AlarmLevel.WARNING)
        self.assertEqual(level(bytes([8, 8, 4, 0]), "sw_b"), AlarmLevel.NORMAL)
        # SwX is valid only when SwS is 7.
        self.assertEqual(asg.SumWatch.decode(bytes([7, 7, 4, 0])).validity(),
                         [("sw_x", True)])
        self.assertEqual(asg.SumWatch.decode(bytes([8, 8, 4, 0])).validity(),
                         [("sw_x", False)])


    def test_numbers_held_as_text(self):
        # number-text:decimal-text: an 8-bit size tag, then "-12"; then "1.5E0"
        # and its terminator.
        p = asg.SetText(count=-12, gain=1.5)
        want = b"\x03-121.5E0\0"
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetText.decode(want), p)
        q = asg.SetText.decode(b"\x04+0071e3\0")
        self.assertEqual((q.count, q.gain), (7, 1000.0))
        self.assertEqual(asg.SetText(count=0, gain=100.0).to_bytes(),
                         b"\x010" + b"1.0E2\0")
        for bad, kind in [(b"\x031.01\0", "InvalidValue"),
                          (b"\x03 121\0", "InvalidValue"),
                          (b"\x05400001\0", "OutOfRange"),
                          (b"\x0212inf\0", "InvalidValue"),
                          (b"\x02121E400\0", "OutOfRange")]:
            with self.assertRaises(PacketError) as e:
                asg.SetText.decode(bad)
            self.assertEqual(e.exception.kind, kind, bad)

    def test_least_significant_bit_first_groups(self):
        # partial-bit-order:octet-groups: 0x123 is the group 0x12 then the group
        # 3, each least significant bit first; so is the 12-bit size tag 2,
        # before "AB", each byte least significant bit first.
        p = asg.SetLsb(level=0x123, pad=0, name_="AB", pad2=0)
        want = bytes([0x48, 0xc0, 0x00, 0x48, 0x24, 0x20])
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetLsb.decode(want), p)

    def test_little_endian_as_space_packet_parser_reads_it(self):
        # --match-implementation partial-byte-order:spp: read big endian, the
        # 70 bits are 0x01020304050607083f, whose 9 bytes reversed are the
        # value.
        p = asg.SetSpp(wide=0x3f0807060504030201, spare=0)
        want = bytes([4, 8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0xfc])
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetSpp.decode(want), p)
        with self.assertRaises(PacketError) as e:
            asg.SetSpp(wide=0x40, spare=0).to_bytes()
        self.assertEqual(e.exception.kind, "OutOfRange")

    def test_a_transformed_time_is_scaled_after_its_transform(self):
        # time-scale-order:after-transform: the byte 5 is 5 minutes, then
        # (5 * 2 + 10) minutes, 1200 seconds.
        def untick(b):
            """Takes a byte as a time in minutes.

            Args:
                b: The rest of the packet.

            Returns:
                How many bytes it took, and the time.
            """
            return 1, float(b[0])

        def tick(t):
            """Writes a time in minutes as a byte.

            Args:
                t: The time.

            Returns:
                The bytes it made.
            """
            return bytes([int(t)])

        asg.HOOKS.update(untick=untick, tick=tick)
        p = asg.SetTime(when=1200.0)
        self.assertEqual(p.to_bytes(), bytes([5]))
        self.assertEqual(asg.SetTime.decode(bytes([5])), p)

    def test_starting_indexes_and_dimensions_from_arguments(self):
        # A1 is S to 3, A2 N by M, A3 S to E: 3, 2 and 2 elements.
        p = asg.SetDims(s=1, e=2, n=2, m=1, a1=[1, 2, 3], a2=[4, 5], a3=[6, 7])
        want = bytes([1, 2, 2, 1, 1, 2, 3, 4, 5, 6, 7])
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetDims.decode(want), p)
        # S 4 to E 3 is no elements; to E 2, a count of -1.
        asg.SetDims.decode(bytes([4, 3, 0, 0]))
        for bad in [lambda: asg.SetDims.decode(bytes([4, 2, 0, 0])),
                    lambda: dataclasses.replace(p, a2=[4]).to_bytes()]:
            with self.assertRaises(PacketError) as e:
                bad()
            self.assertEqual(e.exception.kind, "BadSize")

    def test_a_size_from_a_float(self):
        # size-value:whole-number: 2.0 is 2 bytes; 2.5 isn't a size.
        p = asg.SetSized(size=2.0, data_=bytes([0xab, 0xcd]))
        want = bytes([0x40, 0, 0, 0, 0xab, 0xcd])
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetSized.decode(want), p)
        with self.assertRaises(PacketError) as e:
            asg.SetSized.decode(bytes([0x40, 0x20, 0, 0, 1, 2]))
        self.assertEqual(e.exception.kind, "BadSize")

    def test_a_size_from_an_absent_argument_is_an_error(self):
        # size-absent:runtime-error: Len is there only when Has is 1.
        p = asg.SetOptional(has=1, len_=2, data_=bytes([0xab, 0xcd]))
        want = bytes([1, 2, 0xab, 0xcd])
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetOptional.decode(want), p)
        absent = asg.SetOptional(has=0, len_=None, data_=b"")
        for bad in [absent.to_bytes,
                    lambda: asg.SetOptional.decode(bytes([0]))]:
            with self.assertRaises(PacketError) as e:
                bad()
            self.assertEqual(e.exception.kind, "Missing")

    def test_yamcs_array_in_array_argument(self):
        # Yamcs's ArrayInArrayArgTest: 0002 | 02 00AB 00CD | 01 0088.
        p = asg.SetBatches(batch=[asg.BatchType(used=2, words=[0xab, 0xcd]),
                                  asg.BatchType(used=1, words=[0x88])])
        want = bytes.fromhex("00020200ab00cd010088")
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetBatches.decode(want), p)
        # A count that doesn't match its array.
        wrong = asg.SetBatches(batch=[asg.BatchType(used=3, words=[0xab])])
        with self.assertRaises(PacketError) as e:
            wrong.to_bytes()
        self.assertEqual(e.exception.kind, "BadSize")
        # Counts left out are filled in from their arrays' lengths, as
        # Yamcs does.
        none = asg.SetBatches(batch=[asg.BatchType(words=[0xab, 0xcd]),
                                     asg.BatchType(words=[0x88])])
        self.assertEqual(none.to_bytes(), want)
        # One its type's ValidRange (0 to 4) doesn't allow.
        long = asg.SetBatches(batch=[asg.BatchType(words=[1] * 5)])
        with self.assertRaises(PacketError) as e:
            long.to_bytes()
        self.assertEqual(e.exception.kind, "OutOfRange")

    def test_yamcs_count_from_an_enclosing_aggregate(self):
        # Row's Cells is counted by Width, a member of the Group around it.
        p = asg.SetGroup(
            group=asg.GroupType(width=2,
                                row=asg.RowType(tag=1, cells=[0xab, 0xcd])))
        want = bytes([2, 1, 0, 0xab, 0, 0xcd])
        self.assertEqual(p.to_bytes(), want)
        self.assertEqual(asg.SetGroup.decode(want), p)
        p.group.width = 3
        with self.assertRaises(PacketError) as e:
            p.to_bytes()
        self.assertEqual(e.exception.kind, "BadSize")

    def test_a_signed_checksum_field_holds_the_check_in_its_raw_bits(self):
        # check-field:raw-bits: RawSum's raw bits are the XOR of RawData.
        p = asg.Raw(raw_data=0xf0)
        self.assertEqual(p.to_bytes(), bytes([0xf0, 0xf0]))
        self.assertEqual(asg.Raw.decode(bytes([0xf0, 0xf0])), p)
        with self.assertRaises(PacketError) as e:
            asg.Raw.decode(bytes([0xf0, 0x0f]))
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_a_check_wider_than_its_field_is_cut_to_its_low_bits(self):
        # check-size:low-bits: CutSum is the low byte of the sum16 of CutA
        # and CutB, 0xF0 + 0x20 = 0x110.
        p = asg.Cut(cut_a=0xf0, cut_b=0x20)
        self.assertEqual(p.to_bytes(), bytes([0xf0, 0x20, 0x10]))
        self.assertEqual(asg.Cut.decode(bytes([0xf0, 0x20, 0x10])), p)
        with self.assertRaises(PacketError) as e:
            asg.Cut.decode(bytes([0xf0, 0x20, 0x11]))
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_a_check_narrower_than_its_field_needs_zeros_above_it(self):
        # check-size:low-bits: PadSum's low byte is the sum8 of PadA and
        # PadB, 0xF0 + 0x20 = 0x110, its high byte zero, which decoding
        # needs.
        p = asg.Padded(pad_a=0xf0, pad_b=0x20)
        self.assertEqual(p.to_bytes(), bytes([0xf0, 0x20, 0, 0x10]))
        self.assertEqual(asg.Padded.decode(bytes([0xf0, 0x20, 0, 0x10])), p)
        with self.assertRaises(PacketError) as e:
            asg.Padded.decode(bytes([0xf0, 0x20, 1, 0x10]))
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_reflect_data_counts_without_a_written_direction(self):
        # crc-direction:direction-wins: ReflCrc's CRC-8 has reflectData and
        # no direction, so its data is reflected, data-reflect:reflect-bits
        # reflecting the bits of each byte (ambiguous 11): 01 is taken as
        # 80, whose CRC-8 (polynomial 07) is 89; unreflected it would be
        # 07.
        p = asg.Reflected(refl_data=1)
        self.assertEqual(p.to_bytes(), bytes([1, 0x89]))
        self.assertEqual(asg.Reflected.decode(bytes([1, 0x89])), p)
        with self.assertRaises(PacketError) as e:
            asg.Reflected.decode(bytes([1, 0x07]))
        self.assertEqual(e.exception.kind, "BadChecksum")

    def test_a_boolean_names_the_parameter_an_indirect_entry_holds(self):
        # indirect-boolean:string: true is PickTemp, false PickVolt.
        temp = asg.Picked(pick_sel=True, pick_temp=0x42)
        self.assertEqual(temp.to_bytes(), bytes([1, 0x42]))
        self.assertEqual(asg.Picked.decode(bytes([1, 0x42])), temp)
        volt = asg.Picked(pick_sel=False, pick_volt=0x1234)
        self.assertEqual(volt.to_bytes(), bytes([0, 0x12, 0x34]))
        self.assertEqual(asg.Picked.decode(bytes([0, 0x12, 0x34])), volt)

    def test_a_comparison_with_an_absent_value_is_false(self):
        # absent-compare:false: AbsOpt absent, so neither < nor != holds,
        # with AbsRef or with the constant 9.
        none = asg.Absent(abs_flag=0, abs_ref=5)
        self.assertEqual(none.to_bytes(), bytes([0, 5]))
        self.assertEqual(asg.Absent.decode(bytes([0, 5])), none)
        # AbsOpt 3 is below AbsRef 5, and differs from it and from 9.
        both = asg.Absent(abs_flag=1, abs_opt=3, abs_ref=5, abs_low=7,
                          abs_diff=8, abs_not=6)
        self.assertEqual(both.to_bytes(), bytes([1, 3, 5, 7, 8, 6]))
        self.assertEqual(asg.Absent.decode(bytes([1, 3, 5, 7, 8, 6])), both)
        # AbsOpt 5 is neither below nor other than AbsRef, but isn't 9.
        same = asg.Absent.decode(bytes([1, 5, 5, 6]))
        self.assertEqual((same.abs_low, same.abs_diff, same.abs_not),
                         (None, None, 6))

    def test_a_whole_array_or_aggregate_equals_a_json_value(self):
        # compare-whole:json-equal: [1, 2] and {"Lo": 3, "Hi": 4}.
        hit = asg.Whole(whole_arr=[1, 2], whole_agg=asg.LoHi(lo=3, hi=4),
                        whole_hit=9, whole_agg_hit=10)
        want = bytes([1, 2, 3, 4, 9, 10])
        self.assertEqual(hit.to_bytes(), want)
        self.assertEqual(asg.Whole.decode(want), hit)
        miss = asg.Whole.decode(bytes([1, 3, 3, 5]))
        self.assertEqual((miss.whole_hit, miss.whole_agg_hit), (None, None))

    def test_strings_binary_data_and_booleans_are_ordered(self):
        # order-kinds:natural: "A" < "M", 0103 > 0102, true > false and
        # "A" < "B" all hold.
        every = asg.Ordered(ord_name="A", ord_other="B", ord_blob=bytes([1, 3]),
                            ord_flag=True, ord_text=5, ord_bits=6, ord_on=7,
                            ord_pair=8)
        want = bytes([0x41, 0x42, 1, 3, 1, 5, 6, 7, 8])
        self.assertEqual(every.to_bytes(), want)
        self.assertEqual(asg.Ordered.decode(want), every)
        # "Z" < "M", 0102 > 0102, false > false and "Z" < "B" don't.
        none = asg.Ordered.decode(bytes([0x5a, 0x42, 1, 2, 0]))
        self.assertEqual((none.ord_text, none.ord_bits, none.ord_on,
                          none.ord_pair), (None, None, None, None))

    def test_a_criterion_on_a_checksum_field_reads_the_value_computed(self):
        # check-criteria:computed: ChkFive's ChkSum, the XOR of ChkData, is
        # 5, checked once the check is verified or written.
        five = asg.ChkFive(chk_data=5)
        self.assertEqual(five.to_bytes(), bytes([5, 5]))
        self.assertEqual(asg.ChkFive.decode(bytes([5, 5])), five)
        for f, kind in [
                (lambda: asg.ChkFive(chk_data=4).to_bytes(), "Mismatch"),
                (lambda: asg.ChkFive.decode(bytes([4, 4])), "Mismatch"),
                (lambda: asg.ChkFive.decode(bytes([5, 6])), "BadChecksum"),
                (lambda: asg.ChkBaseKind.decode(bytes([4, 4])), "NoMatch"),
                (lambda: asg.ChkBaseKind.decode(bytes([5, 6])), "BadChecksum")]:
            with self.assertRaises(PacketError) as e:
                f()
            self.assertEqual(e.exception.kind, kind)
        # Classified: the check first, then the criteria.
        self.assertEqual(asg.ChkBaseKind.decode(bytes([5, 5])), five)
        self.assertEqual(asg.ChkBaseKind.decode(bytes([9, 9])), asg.ChkNine())
        # ChkTail, which ChkQ includes, requires ChkSum2 to be 5.
        q = asg.ChkQ(chk_data2=5, chk_b=1, chk_c=2)
        self.assertEqual(q.to_bytes(), bytes([5, 5, 1, 2]))
        self.assertEqual(asg.ChkQ.decode(bytes([5, 5, 1, 2])), q)
        for f, kind in [
                (lambda: asg.ChkQ(chk_data2=4, chk_b=1, chk_c=2).to_bytes(),
                 "Mismatch"),
                (lambda: asg.ChkQ.decode(bytes([4, 4, 1, 2])), "Mismatch"),
                (lambda: asg.ChkQ.decode(bytes([5, 6, 1, 2])), "BadChecksum")]:
            with self.assertRaises(PacketError) as e:
                f()
            self.assertEqual(e.exception.kind, kind)


    def test_transforms_and_a_checksum_are_given_their_inputs(self):
        # KeyK 0x10 is the key: KeyB 01 02 is 11 12 on the wire, KeyT 6 s
        # is 6 / 2 + 0x10, 13, KeyC 05 in KeyBox is 15, and KeyS is the
        # sum of 10 11 12 13 15, 5B, plus the key and the bias 3: 6E.
        asg.HOOKS.update(unkey=unkey, key=key, unclock=unclock, clock=clock,
                         key_sum=key_sum)
        p = asg.Keyed(key_k=0x10, key_b=bytes([1, 2]), key_t=6.0, key_c=5)
        data = bytes([0x10, 0x11, 0x12, 0x13, 0x15, 0x6E])
        self.assertEqual(p.to_bytes(), data)
        self.assertEqual(asg.Keyed.decode(data), p)
        self.assert_bad_checksum(asg.Keyed,
                                 bytes([0x10, 0x11, 0x12, 0x13, 0x15, 0x6F]))
        # Key 0x20: 21 22, 23, 25, and 20 + 21 + 22 + 23 + 25 + 20 + 3, CE.
        q = dataclasses.replace(p, key_k=0x20)
        data = bytes([0x20, 0x21, 0x22, 0x23, 0x25, 0xCE])
        self.assertEqual(q.to_bytes(), data)
        self.assertEqual(asg.Keyed.decode(data), q)

    def test_an_argument_transform_is_given_an_argument(self):
        # SealData A0 0B is XORed with SealKey 0F on the wire: AF 04.
        asg.HOOKS.update(unseal=lambda b, seal_key: (len(b), xor(b, seal_key)),
                         seal=lambda b, seal_key: xor(b, seal_key))
        p = asg.SetSealed(seal_key=0x0F, seal_data=bytes([0xA0, 0x0B]))
        self.assertEqual(p.to_bytes(), bytes([0x0F, 0xAF, 0x04]))
        self.assertEqual(asg.SetSealed.decode(bytes([0x0F, 0xAF, 0x04])), p)

if __name__ == "__main__":
    unittest.main()

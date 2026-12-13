"""Tests of the codecs generated from tests/mission/demo-assigned.xtce.

They are generated with ``--resolve-open included-assignment:fixed``:
every copy of an included container that an argument assignment fixes is
written by the codec, and has no field; and with ``negative-size:yamcs``,
which reads binary data of size -1 as Yamcs does.
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "mission"))

import demo_assigned as asg  # noqa: E402
from tcsxtce.packet import PacketError  # noqa: E402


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

        # Characters, not bytes: three in six bytes, and four in twelve.
        for s in ["ab", "\u00e9\u20acx", "\u20ac" * 4]:
            p = asg.SetCallSign(call_sign=s)
            self.assertEqual(p.to_bytes(), packet(s))
            self.assertEqual(asg.SetCallSign.decode(packet(s)), p)
        # Too few, and too many in only ten bytes.
        for s in ["a", "\u00e9" * 5]:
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

        # restriction-pattern:whole: two capital letters and a digit, the
        # whole string.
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

    def test_binary_data_of_size_minus_one_is_the_rest_of_the_packet(self):
        p = asg.SetRest(head=9, rest=bytes([1, 2, 3]))
        data = p.to_bytes()
        self.assertEqual(data, bytes([9, 1, 2, 3]))
        self.assertEqual(asg.SetRest.decode(data), p)
        self.assertEqual(asg.SetRest.decode(bytes([9])).rest, b"")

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


if __name__ == "__main__":
    unittest.main()

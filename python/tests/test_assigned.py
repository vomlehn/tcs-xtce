"""Tests of the codecs generated from tests/mission/demo-assigned.xtce.

They are generated with ``--resolve-open included-assignment:fixed``:
every copy of an included container that an argument assignment fixes is
written by the codec, and has no field.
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


if __name__ == "__main__":
    unittest.main()

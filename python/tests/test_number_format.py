"""Tests of showing values as text as a NumberFormat asks (incomplete 11):
tcsxtce.packet.NumberFormat, the runtime's, with each reading of
number-format-rounding and number-format-negative, and
tcsxtce_parse.dynxtce's Mission.format on
tests/mission/number-format.xtce."""

import math
import unittest
from pathlib import Path

from tcsxtce.packet import NumberFormat, PacketError
from tcsxtce_parse.dynxtce import Mission
from tcsxtce_parse.dynxtce import PacketError as DynPacketError

MISSION = Path(__file__).resolve().parents[2] / "tests" / "mission"


class RuntimeTest(unittest.TestCase):
    """The runtime's NumberFormat."""

    def test_defaults(self):
        """With every attribute left out, an integer shows as itself."""
        f = NumberFormat()
        self.assertEqual(f.format(0), "0")
        self.assertEqual(f.format(-42), "-42")
        self.assertEqual(f.format(2**100), str(2**100))

    def test_digits_and_affixes(self):
        """The least integer digits pad with zeros; the affixes show."""
        f = NumberFormat(minimum_integer_digits=4, negative_prefix="(",
                         negative_suffix=")")
        self.assertEqual(f.format(42), "0042")
        self.assertEqual(f.format(-42), "(0042)")

    def test_rounding(self):
        """Each reading of number-format-rounding, and reject."""
        for rounding, want in (("half-even", ["2", "4", "-2"]),
                               ("half-up", ["3", "4", "-2"]),
                               ("truncate", ["2", "3", "-2"])):
            f = NumberFormat(maximum_fraction_digits=0, rounding=rounding)
            got = [f.format(x) for x in (2.5, 3.5, -2.5)]
            self.assertEqual(got, want, rounding)
        f = NumberFormat(maximum_fraction_digits=0)
        with self.assertRaises(PacketError) as e:
            f.format(2.5, "Volts")
        self.assertEqual(e.exception.kind, "Unformattable")
        self.assertIn("Volts", str(e.exception))
        self.assertIn("number-format-rounding", str(e.exception))

    def test_negative(self):
        """Each reading of number-format-negative, and reject."""
        f = NumberFormat(number_base="Octal", negative="sign-magnitude")
        self.assertEqual(f.format(-8), "-10")
        f = NumberFormat(number_base="Binary", negative="twos-complement",
                         negative_prefix="", size_in_bits=4)
        self.assertEqual(f.format(-3), "1101")
        with self.assertRaises(PacketError) as e:
            f.format(-9)
        self.assertEqual(e.exception.kind, "OutOfRange")
        with self.assertRaises(PacketError) as e:
            NumberFormat(number_base="Octal").format(-1)
        self.assertIn("number-format-negative", str(e.exception))

    def test_not_implemented(self):
        """Points with no reading yet are refused where reached."""
        for f, x in ((NumberFormat(show_thousands_grouping=True), 1),
                     (NumberFormat(notation="scientific"), 1),
                     (NumberFormat(maximum_fraction_digits=2), 1.5),
                     (NumberFormat(), math.nan),
                     (NumberFormat(), -0.0),
                     (NumberFormat(positive_prefix="+"), 0)):
            with self.assertRaises(PacketError) as e:
                f.format(x)
            self.assertIn("not implemented", str(e.exception))

    def test_bad_names(self):
        """A name of no value is refused, listing the names."""
        with self.assertRaises(ValueError) as e:
            NumberFormat(rounding="half-down")
        self.assertIn("half-even", str(e.exception))
        with self.assertRaises(TypeError):
            NumberFormat().format("1")


class DynamicTest(unittest.TestCase):
    """Mission.format, in the run-time codec."""

    def setUp(self):
        """Reads the mission with half-even rounding."""
        doc = (MISSION / "number-format.xtce").read_bytes()
        self.m = Mission([doc], resolve_open=[
            "number-format-rounding:half-even",
            "calibrated-rounding:half-even"])

    def test_values(self):
        """Each type shows as its NumberFormat asks."""
        m = self.m
        ty = m.parameter_type
        top = m.top
        self.assertEqual(m.format(ty(top, "/Nf/Count"), 42), "00042")
        self.assertEqual(m.format(ty(top, "/Nf/Temp"), -5), "(5)")
        self.assertEqual(m.format(ty(top, "/Nf/Volts"), 2.5), "2")
        self.assertEqual(m.format(ty(top, "/Nf/Volts"), 3.5), "4")
        self.assertEqual(m.format(ty(top, "/Nf/Gain"), 12), "+12")
        self.assertEqual(m.format(ty(top, "/Nf/Count"), 10**30),
                         "1" + "0" * 30)

    def test_refusals(self):
        """No ToString, a value that isn't a number, and NaN."""
        m = self.m
        top = m.top
        with self.assertRaises(ValueError):
            m.format(m.parameter_type(top, "/Nf/Plain"), 1)
        with self.assertRaises(TypeError):
            m.format(m.parameter_type(top, "/Nf/Count"), "x")
        with self.assertRaises(DynPacketError):
            m.format(m.parameter_type(top, "/Nf/Volts"), math.nan)


if __name__ == "__main__":
    unittest.main()

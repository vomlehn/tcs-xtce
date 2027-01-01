"""Tests of showing values as text as a NumberFormat asks (incomplete 11
and the issues after it): tcsxtce.packet.NumberFormat, the runtime's,
with each reading of the --resolve-open settings of NumberFormat, and
tcsxtce_parse.dynxtce's Mission.format on
tests/mission/number-format.xtce."""

import math
import unittest
from pathlib import Path

from tcsxtce.packet import NumberFormat, PacketError
from tcsxtce_parse.dynxtce import Mission
from tcsxtce_parse.dynxtce import PacketError as DynPacketError

MISSION = Path(__file__).resolve().parents[2] / "tests" / "mission"

# The readings the mission is read with: one of each setting of
# NumberFormat, as the Makefile generates its code with.
READINGS = ["number-format-rounding:half-even", "calibrated-rounding:half-even",
            "number-format-symbols:period-comma-lower",
            "number-format-exponent:e-notation",
            "number-format-unbounded:shortest", "number-format-zero:by-sign",
            "number-format-overflow:value-error",
            "number-format-no-integer:bare-fraction",
            "number-format-negative:twos-complement",
            "number-format-twos-affixes:digits-only",
            "number-format-twos-size:type-size"]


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
        f = NumberFormat(number_base="Octal", negative="sign-magnitude",
                         symbols="period-comma-lower")
        self.assertEqual(f.format(-8), "-10")
        f = NumberFormat(number_base="Binary", negative="twos-complement",
                         negative_prefix="", size_in_bits=4,
                         symbols="period-comma-lower")
        self.assertEqual(f.format(-3), "1101")
        with self.assertRaises(PacketError) as e:
            f.format(-9)
        self.assertEqual(e.exception.kind, "OutOfRange")
        with self.assertRaises(PacketError) as e:
            NumberFormat(number_base="Octal",
                         symbols="period-comma-lower").format(-1)
        self.assertIn("number-format-negative", str(e.exception))
        f = NumberFormat(number_base="Hexadecimal", negative="twos-complement",
                         size_in_bits=8, symbols="period-comma-lower",
                         twos_affixes="digits-only")
        self.assertEqual(f.format(-1), "ff")

    def test_reject(self):
        """Each setting's reject refuses what relies on it, naming it."""
        for f, x, setting in (
                (NumberFormat(show_thousands_grouping=True), 1000,
                 "number-format-symbols"),
                (NumberFormat(notation="scientific"), 1,
                 "number-format-exponent"),
                (NumberFormat(maximum_fraction_digits=2), 1.5,
                 "number-format-symbols"),
                (NumberFormat(), math.nan, "number-format-symbols"),
                (NumberFormat(symbols="period-comma-lower"), 0.1,
                 "number-format-unbounded"),
                (NumberFormat(), -0.0, "number-format-zero"),
                (NumberFormat(positive_prefix="+"), 0, "number-format-zero"),
                (NumberFormat(maximum_integer_digits=1), 10,
                 "number-format-overflow"),
                (NumberFormat(minimum_integer_digits=0), 0,
                 "number-format-no-integer")):
            with self.assertRaises(PacketError) as e:
                f.format(x)
            self.assertIn(setting, str(e.exception))

    def test_readings(self):
        """Each setting's reading other than reject."""
        on = {"symbols": "period-comma-lower", "exponent": "e-notation",
              "unbounded": "shortest", "zero": "by-sign",
              "no_integer": "bare-fraction"}
        for f, x, want in (
                (NumberFormat(show_thousands_grouping=True, **on), 1234567,
                 "1,234,567"),
                (NumberFormat(notation="scientific", **on), 12300, "1.23E4"),
                (NumberFormat(notation="engineering", **on), 12345, "12.345E3"),
                (NumberFormat(**on), 0.1, "0.1"),
                (NumberFormat(**on), math.inf, "INF"),
                (NumberFormat(**on), -0.0, "-0"),
                (NumberFormat(positive_prefix="+", **on), 0, "+0"),
                (NumberFormat(minimum_integer_digits=0, **on), 0.5, ".5"),
                (NumberFormat(number_base="Hexadecimal", **on), 255, "ff"),
                (NumberFormat(maximum_fraction_digits=2, rounding="half-up",
                              **on), 2.675, "2.67")):
            self.assertEqual(f.format(x), want)
        f = NumberFormat(maximum_integer_digits=1, overflow="value-error")
        with self.assertRaises(PacketError) as e:
            f.format(10)
        self.assertIn("upper bound", str(e.exception))
        # maximumIntegerDigits is an upper bound (incomplete 13), so no
        # reading shows every digit.
        with self.assertRaises(ValueError):
            NumberFormat(overflow="all-digits")

    def test_changed_readings(self):
        """Single precision's digits, zeros grouped, grouping before an
        exponent, NaN without affixes, and a positive value's affixes
        under two's complement."""
        on = {"symbols": "period-comma-lower", "exponent": "e-notation",
              "unbounded": "shortest", "zero": "by-sign"}
        single = 0.10000000149011612
        for f, x, want in (
                (NumberFormat(float_bits=32, **on), single, "0.1"),
                (NumberFormat(**on), single, "0.10000000149011612"),
                (NumberFormat(float_bits=32, **on), 0.1, "0.1"),
                (NumberFormat(minimum_integer_digits=5,
                              show_thousands_grouping=True, **on), 42,
                 "00,042"),
                (NumberFormat(notation="scientific", minimum_integer_digits=4,
                              show_thousands_grouping=True, **on), 12345678,
                 "1,234.5678E4"),
                (NumberFormat(positive_prefix="+", negative_prefix="(",
                              negative_suffix=")", **on), math.nan, "NaN"),
                (NumberFormat(number_base="Hexadecimal",
                              negative="twos-complement", size_in_bits=8,
                              positive_prefix="+", negative_prefix="",
                              twos_affixes="digits-only", **on), 5, "+5")):
            self.assertEqual(f.format(x), want)
        for f, x, setting in (
                (NumberFormat(float_bits=32, symbols="period-comma-lower"),
                 single, "number-format-unbounded"),
                (NumberFormat(number_base="Hexadecimal",
                              negative="twos-complement", size_in_bits=8,
                              positive_prefix="+", negative_prefix="",
                              symbols="period-comma-lower"), 5,
                 "number-format-twos-affixes")):
            with self.assertRaises(PacketError) as e:
                f.format(x)
            self.assertIn(setting, str(e.exception))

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
        """Reads the mission with a reading of each setting."""
        doc = (MISSION / "number-format.xtce").read_bytes()
        self.m = Mission([doc], resolve_open=READINGS)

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
        self.assertEqual(m.format(ty(top, "/Nf/Count"), 10**30), "1" + "0" * 30)
        self.assertEqual(m.format(ty(top, "/Nf/Big"), 1234567), "1,234,567")
        self.assertEqual(m.format(ty(top, "/Nf/Sci"), 12300.0), "1.23E4")
        self.assertEqual(m.format(ty(top, "/Nf/Twos"), -1), "ff")
        self.assertEqual(m.format(ty(top, "/Nf/Frac"), 0.5), ".5")
        self.assertEqual(m.format(ty(top, "/Nf/Single"), 0.10000000149011612),
                         "0.1")
        self.assertEqual(m.format(ty(top, "/Nf/Padded"), 42), "00,042")
        self.assertEqual(m.format(ty(top, "/Nf/SciGroup"), 12345678.0),
                         "1,234.5678E4")
        self.assertEqual(m.format(ty(top, "/Nf/Framed"), math.nan), "NaN")
        self.assertEqual(m.format(ty(top, "/Nf/TwosPlus"), 5), "+5")
        self.assertEqual(m.format(ty(top, "/Nf/HexPlus"), 5), "+5")

    def test_refusals(self):
        """No ToString, a value that isn't a number, and too many digits."""
        m = self.m
        top = m.top
        with self.assertRaises(ValueError):
            m.format(m.parameter_type(top, "/Nf/Plain"), 1)
        with self.assertRaises(TypeError):
            m.format(m.parameter_type(top, "/Nf/Count"), "x")
        with self.assertRaises(DynPacketError):
            m.format(m.parameter_type(top, "/Nf/Short"), 123)


if __name__ == "__main__":
    unittest.main()

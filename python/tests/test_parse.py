"""Tests of reading canonical text back: generated ``parse`` on the demo
mission's packets, kinds and aggregates, and the runtime's ``Scanner``."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / "mission"))

import demo  # noqa: E402
from tcsxtce.packet import (  # noqa: E402
    ScanError, Scanner, describe_enum, enum_value)

# The demo's ModeType labels, as the generated module lists them.
MODES = (("Safe", 0, 0), ("Nominal", 1, 1), ("Science", 2, 2),
         ("Error", 16, 31))


class ParseTest(unittest.TestCase):
    """Generated ``parse`` reads what ``describe`` writes, and no more."""

    def test_round_trip(self) -> None:
        """A packet reads back equal to itself, as its kind's member too."""
        hk = demo.Housekeeping(seq_count=42, mode=enum_value(demo.ModeType, 17),
                               temperature=25.25, battery_voltage=-1e-05,
                               uptime=4294967295, attitude=float("inf"),
                               delta=-32768)
        text = hk.describe()
        self.assertIn("mode=Error(17)", text)
        self.assertEqual(demo.Housekeeping.parse(text), hk)
        self.assertEqual(demo.CCSDSPacketKind.parse(text), hk)
        targets = demo.Targets(start=demo.PositionType(x=1, y=-1),
                               targets=[demo.TargetType(name_="a, b}")],
                               home=None)
        self.assertEqual(demo.Targets.parse(targets.describe()), targets)

    def test_refusals(self) -> None:
        """Text describe wouldn't write is refused, naming where."""
        text = demo.Housekeeping(mode=enum_value(demo.ModeType, 17)).describe()
        for old, new in (("Error(17)", "Error"), ("Error(17)", "17"),
                         ("seq_count=0", "seq_count=00"),
                         ("temperature=0.0", "temperature=0"),
                         (", trim", ",trim")):
            with self.subTest(new=new):
                with self.assertRaises(ScanError):
                    demo.Housekeeping.parse(text.replace(old, new, 1))
        with self.assertRaisesRegex(ScanError, "expected the end"):
            demo.Housekeeping.parse(text + " ")
        with self.assertRaisesRegex(ScanError, "packets of `CCSDSPacketKind`"):
            demo.CCSDSPacketKind.parse(text.replace("Housekeeping", "Hk", 1))

    def test_scanner(self) -> None:
        """The runtime's scanner reads tokens strictly."""
        s = Scanner("[1, -2]")
        s.lit("[", "f")
        self.assertTrue(s.next(0, "f"))
        self.assertEqual(s.int("f", -128, 127), 1)
        self.assertTrue(s.next(1, "f"))
        self.assertEqual(s.int("f", -128, 127), -2)
        self.assertFalse(s.next(2, "f"))
        s.finish()
        with self.assertRaisesRegex(ScanError, "from 0 to 255"):
            Scanner("256").int("f", 0, 255)
        self.assertEqual(Scanner('"a\\x01"').string("f"), "a\x01")
        with self.assertRaises(ScanError):
            Scanner('"\\x41"').string("f")

    def test_describe_enum(self) -> None:
        """A label that names several values is followed by the value."""
        self.assertEqual(describe_enum(17, MODES), "Error(17)")
        self.assertEqual(describe_enum(1, MODES), "Nominal")
        self.assertEqual(describe_enum(99, MODES), "99")


if __name__ == "__main__":
    unittest.main()

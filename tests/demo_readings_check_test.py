"""Tests tests/demo_readings_check.py on files whose answer is known.

Each test makes a directory of readings with one thing wrong, or none,
and checks the failures the check names.

Run as ``python3 -I tests/demo_readings_check_test.py`` from the top of a
checkout (``make demo-readings-check`` runs it first).
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import demo_readings_check as drc  # noqa: E402


class Readings(unittest.TestCase):
    """Each file is checked as the check's head says."""

    def setUp(self) -> None:
        """Makes an empty directory for the readings."""
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)

    def tearDown(self) -> None:
        """Removes the directory."""
        self.tmp.cleanup()

    def given(self, name, text):
        """Writes a file of the directory.

        Args:
            name: The file's name.
            text: What it holds.
        """
        (self.dir / name).write_text(text, encoding="utf-8")

    def test_good(self) -> None:
        """A reading with comments before it, and the README, pass."""
        self.given("README", "Anything.\n")
        self.given("range-form.txt", "# Why.\n\nrange-form:outside\n")
        self.assertEqual(drc.check(self.dir), [])

    def test_missing_directory(self) -> None:
        """A directory that isn't there is named."""
        self.assertEqual(len(drc.check(self.dir / "none")), 1)

    def test_bad_name(self) -> None:
        """A file not named <issue>.txt is refused."""
        self.given("Range_Form.txt", "Range_Form:outside\n")
        self.given("range-form.text", "range-form:outside\n")
        self.assertEqual(len(drc.check(self.dir)), 2)

    def test_no_reading(self) -> None:
        """A file of comments only is refused."""
        self.given("range-form.txt", "# Nothing.\n")
        self.assertIn("0 lines", drc.check(self.dir)[0])

    def test_two_readings(self) -> None:
        """A file of two readings is refused."""
        self.given("range-form.txt", "range-form:outside\nrange-form:x\n")
        self.assertIn("2 lines", drc.check(self.dir)[0])

    def test_other_issue(self) -> None:
        """A reading of an issue other than the file's is refused."""
        self.given("range-form.txt", "repeat-count:count-all\n")
        self.assertIn("range-form.txt:1:", drc.check(self.dir)[0])

    def test_no_reading_name(self) -> None:
        """An issue with no reading after it is refused."""
        self.given("range-form.txt", "range-form\n")
        self.assertEqual(len(drc.check(self.dir)), 1)
        self.given("range-form.txt", "range-form: outside\n")
        self.assertEqual(len(drc.check(self.dir)), 1)


if __name__ == "__main__":
    unittest.main()

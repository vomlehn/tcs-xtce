"""Tests tests/issue_fragments.py on texts whose answer is known.

Run as ``python3 -I tests/issue_fragments_test.py`` from the top of a
checkout (``make fmt-check`` runs it first); it needs rustfmt.
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import issue_fragments as fr  # noqa: E402

# rustfmt's settings, as the check reads them.
CONFIG = Path(__file__).resolve().parents[1] / fr.RUSTFMT_TOML


class Fragments(unittest.TestCase):
    """Each text is formatted as an element of a list."""

    def test_round_trip(self) -> None:
        """unwrap() gives back what wrap() was given."""
        text = "// Why.\nissue(\"a\", &[\"reject\"])\n"
        self.assertEqual(fr.unwrap(fr.wrap(text)), text)

    def test_formatted_is_kept(self) -> None:
        """A text formatted as in the list comes back unchanged."""
        text = "// Why.\nissue(\"a\", &[\"reject\", \"b\"])\n"
        self.assertEqual(fr.formatted(text, CONFIG), (text, None))

    def test_unformatted_is_formatted(self) -> None:
        """A text laid out otherwise comes back as rustfmt lays it out."""
        out, why = fr.formatted("issue( \"a\",&[\"reject\"] )\n", CONFIG)
        self.assertIsNone(why)
        self.assertEqual(out, "issue(\"a\", &[\"reject\"])\n")

    def test_wide_is_wrapped(self) -> None:
        """A text too wide for 80 columns in the list is wrapped as in
        it, its indentation counted."""
        text = ("was(\"alarm-level-change\", &[\"reject\", \"immediate\"], "
                "&[\"immediate\"])\n")
        out, why = fr.formatted(text, CONFIG)
        self.assertIsNone(why)
        self.assertEqual(out,
                         "was(\n    \"alarm-level-change\",\n"
                         "    &[\"reject\", \"immediate\"],\n"
                         "    &[\"immediate\"],\n)\n")

    def test_two_expressions(self) -> None:
        """Two expressions, which rustfmt makes two elements of, are
        refused."""
        out, why = fr.formatted("issue(\"a\", &[]),\nissue(\"b\", &[])\n",
                                CONFIG)
        self.assertIsNone(out)
        self.assertIn("one expression", why)

    def test_not_rust(self) -> None:
        """A text rustfmt can't parse is refused, with its message."""
        out, why = fr.formatted("issue(\"a\"\n", CONFIG)
        self.assertIsNone(out)
        self.assertTrue(why)


if __name__ == "__main__":
    unittest.main()

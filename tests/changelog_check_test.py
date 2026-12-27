"""Tests the parts of tests/changelog_check.py that need no git or cargo.

Each test gives a small input whose answer is known: the Unreleased
section found, what a union merge left twice in a change log, a
header's comments left out, a Python module's public names listed, and
the lines two lists differ in.

Run as ``python3 -I tests/changelog_check_test.py`` from the top of a
checkout (``make changelog-check`` runs it first).
"""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import changelog_check as cc  # noqa: E402

LOG = """# Changelog

Intro.

## [Unreleased]

### Added

- A thing.

## [0.8.1] - 2026-12-08

- Old.
"""


class Unreleased(unittest.TestCase):
    """The Unreleased section is found, and only it."""

    def test_section(self) -> None:
        """Gives the text between Unreleased and the next version."""
        self.assertEqual(cc.unreleased(LOG), "### Added\n\n- A thing.")

    def test_missing(self) -> None:
        """A log with no Unreleased section gives an empty one."""
        self.assertEqual(cc.unreleased("# Changelog\n"), "")

    def test_last(self) -> None:
        """An Unreleased section with no version after it runs to the
        end."""
        self.assertEqual(cc.unreleased("## [Unreleased]\n\n- x\n"), "- x")


class Duplicates(unittest.TestCase):
    """A heading twice in one release, or an entry twice, is refused."""

    def test_clean(self) -> None:
        """A log with each heading once per release, and the same
        heading in two releases, passes."""
        self.assertEqual(cc.duplicates(LOG + "\n### Added\n\n- New.\n"),
                         [])

    def test_heading_twice(self) -> None:
        """Two ``### Added`` in Unreleased are refused, naming both
        lines and the release."""
        log = ("## [Unreleased]\n\n### Added\n\n- One.\n\n"
               "### Added\n\n- Two.\n")
        found = cc.duplicates(log)
        self.assertEqual(len(found), 1)
        self.assertIn("line 7", found[0])
        self.assertIn("line 3", found[0])
        self.assertIn('"[Unreleased]"', found[0])

    def test_heading_twice_in_version(self) -> None:
        """A heading twice within a version's section is refused too."""
        log = ("## [Unreleased]\n\n## [0.1.0] - 2026-01-01\n\n"
               "### Fixed\n\n- A.\n\n### Fixed\n\n- B.\n")
        found = cc.duplicates(log)
        self.assertEqual(len(found), 1)
        self.assertIn('"[0.1.0] - 2026-01-01"', found[0])

    def test_entry_twice(self) -> None:
        """An entry twice, wrapped differently, is refused, naming both
        lines."""
        log = ("## [Unreleased]\n\n- A change\n  that wraps.\n"
               "- A change that\n  wraps.\n")
        found = cc.duplicates(log)
        self.assertEqual(len(found), 1)
        self.assertIn("line 5", found[0])
        self.assertIn("line 3", found[0])

    def test_entries_differ(self) -> None:
        """Entries that share a first line but differ later both
        pass."""
        log = "- Same start\n  one end.\n- Same start\n  other end.\n"
        self.assertEqual(cc.duplicates(log), [])


class CDeclarations(unittest.TestCase):
    """A header's comments and spacing don't count as changes."""

    def test_comments(self) -> None:
        """Comments of both kinds, and spacing, are left out."""
        old = "/** Doc. */\nint  f(void);\n// note\n"
        new = "/**\n * Other doc.\n */\nint f(void);\n"
        self.assertEqual(
            cc.changes(cc.c_declarations(old), cc.c_declarations(new)), [])

    def test_declaration(self) -> None:
        """A changed declaration is reported, removed and added."""
        self.assertEqual(cc.changes(cc.c_declarations("int f(void);"),
                                    cc.c_declarations("int f(int x);")),
                         ["-int f(void);", "+int f(int x);"])


class PythonNames(unittest.TestCase):
    """A module's public names, and only those, are listed."""

    SOURCE = """
from .document import Document as Doc
from ._private import thing
X = 1
_y = 2
def f(a, b=1) -> int: ...
def _g(): ...
class C(Base):
    def __init__(self, v): ...
    def m(self): ...
    def _h(self): ...
class _D: ...
"""

    def test_names(self) -> None:
        """Each public name is listed, with its parameters."""
        self.assertEqual(cc.py_names(self.SOURCE, "p"),
                         sorted(["p.Doc (from .document)",
                                 "p.thing (from ._private)", "p.X",
                                 "p.f(a, b=1) -> int", "p.class C(Base)",
                                 "p.C.__init__(self, v)", "p.C.m(self)"]))

    def test_private_module(self) -> None:
        """A module whose name starts with an underscore is left out,
        and a package's __init__ is named after the package."""
        files = {"python/pkg/__init__.py": "A = 1\n",
                 "python/pkg/_inner.py": "B = 1\n", "python/pkg/py.typed": ""}
        self.assertEqual(cc.py_api(files.get, list(files)), ["pkg.A"])


if __name__ == "__main__":
    unittest.main()

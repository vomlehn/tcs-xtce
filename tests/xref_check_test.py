"""Tests of xref_check.py, each on a small tree of documents and sources
that is consistent but for one broken or one-way link."""

import importlib.util
import tempfile
import unittest
from pathlib import Path

_SPEC = importlib.util.spec_from_file_location(
    "xref_check", Path(__file__).with_name("xref_check.py"))
xref_check = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(xref_check)

# The manual: one reading of an issue, a plan for another, and the
# section messages name.
MANUAL = """\
Manual
======

Readings
--------

1. .. _reading-undefined-1:

   **Where bit 0 is** (`undefined 1`_). ``bit-zero:first-sent`` gives
   it.

Not implemented
---------------

* .. _planned-undefined-2:

  ``--resolve-open trailing-data``, for `undefined 2`_.

Limitations
-----------

None.

.. _undefined 1: xtce-issues.html#undefined-1
.. _undefined 2: xtce-issues.html#undefined-2
"""

# The issue list: the two issues, each linking to the manual, and one
# withdrawn.
ISSUES = """\
Issues
======

.. _undefined 1:

Undefined 1: Where bit 0 is
---------------------------

tcs-xtce's reading: `undefined 1 in the manual
<tcs-xtce.html#reading-undefined-1>`__.

.. _undefined 2:

Undefined 2: A longer packet
----------------------------

The plan: `undefined 2 in the manual
<tcs-xtce.html#planned-undefined-2>`__.

.. _undefined 3:

Undefined 3: withdrawn; see `undefined 1`_.
"""

# resolve.rs, with the one --resolve-open name.
RESOLVE = """\
pub const ISSUES: [Issue; 1] = [
    issue("bit-zero", &["reject", "first-sent"]),
];
"""

# A Rust source whose messages name the manual, an issue and a name.
MESSAGES = """\
/// A message.
const M: &str = "refused (undefined 1; see Limitations in the manual): \\
                 give --resolve-open bit-zero:first-sent";
"""

# The version-differences list: one entry that names undefined 1.
VERSIONS = """\
Differences
===========

1. .. _v1112-001:

   **1112-001** Related issue: `undefined 1
   <xtce-issues.html#undefined-1>`__.
"""


class XrefCheckTest(unittest.TestCase):
    """Runs the checker on trees with one thing changed."""

    def tree(self, **changes):
        """Makes a tree of documents, consistent but for some changes.

        Args:
            **changes: For each file to change, its name with "_" for
                       "/" and "-" for "." (docs_tcs_xtce for
                       docs/tcs-xtce.rst, and so on), the text to give
                       it, or None to leave it out.

        Returns:
            The failures the checker finds in it, as text.
        """
        files = {"docs/tcs-xtce.rst": MANUAL, "docs/xtce-issues.rst": ISSUES,
                 "rust/tcsxtce-parse/src/resolve.rs": RESOLVE,
                 "rust/src/messages.rs": MESSAGES}
        files.update(changes)
        with tempfile.TemporaryDirectory() as top:
            for rel, text in files.items():
                if text is None:
                    continue
                path = Path(top) / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
            return [str(f) for f in xref_check.Checker(top).run()]

    def only(self, failures, *parts):
        """Asserts that there is one failure, and that it says some
        things.

        Args:
            failures: The failures.
            *parts:   What the one failure must hold.
        """
        self.assertEqual(len(failures), 1, failures)
        for part in parts:
            self.assertIn(part, failures[0])

    def test_a_consistent_tree_passes(self):
        """The tree as it is has nothing to report."""
        self.assertEqual(self.tree(), [])

    def test_a_link_to_a_missing_document(self):
        """A link to a page with no source is reported."""
        f = self.tree(**{"docs/guide.rst": "See `x <nowhere.html>`__.\n"})
        self.only(f, "docs/guide.rst:1:", "nowhere.html", "doesn't exist")

    def test_a_link_to_a_missing_anchor(self):
        """A link to an anchor the page lacks is reported."""
        f = self.tree(
            **{"docs/guide.rst": "Text.\n\nSee `x <tcs-xtce.html#nope>`__.\n"})
        self.only(f, "docs/guide.rst:3:", "#nope", "doesn't have")

    def test_an_issue_without_its_reading_link(self):
        """An issue that doesn't link to its reading is reported."""
        f = self.tree(
            **{"docs/xtce-issues.rst": ISSUES.replace(
                   "tcs-xtce's reading: `undefined 1 in the manual\n"
                   "<tcs-xtce.html#reading-undefined-1>`__.", "No link.")})
        self.only(f, "docs/xtce-issues.rst:4:", "undefined-1",
                  "doesn't link to its reading")

    def test_a_reading_without_its_back_link(self):
        """A reading that doesn't link back to its issue is reported."""
        f = self.tree(**{"docs/tcs-xtce.rst": MANUAL.replace("(`undefined 1`_)",
                                                             "(undefined 1)")})
        self.only(f, "docs/tcs-xtce.rst:7:", "reading-undefined-1",
                  "doesn't link back")

    def test_a_plan_without_its_back_link(self):
        """A plan that doesn't link back to its issue is reported."""
        f = self.tree(
            **{"docs/tcs-xtce.rst": MANUAL.replace("for `undefined 2`_",
                                                   "for undefined 2")})
        self.only(f, "planned-undefined-2", "doesn't link back")

    def test_an_issue_with_no_reading_or_plan(self):
        """An issue the manual has neither a reading nor a plan for is
        reported."""
        f = self.tree(**{"docs/tcs-xtce.rst": MANUAL.replace(
                             "* .. _planned-undefined-2:\n\n  ", "* ")})
        self.assertIn("docs/xtce-issues.rst:12: the issue undefined-2 has no "
                      "reading", "\n".join(f))

    def test_a_reading_of_no_issue(self):
        """A reading whose issue doesn't exist is reported."""
        f = self.tree(
            **{"docs/tcs-xtce.rst": MANUAL.replace("reading-undefined-1",
                                                   "reading-undefined-9")})
        self.assertIn("reading-undefined-9 is for the issue undefined-9",
                      "\n".join(f))

    def test_a_reading_of_a_withdrawn_issue(self):
        """A reading of a withdrawn issue is reported."""
        f = self.tree(
            **{"docs/tcs-xtce.rst": MANUAL.replace("reading-undefined-1:",
                                                   "reading-undefined-3:")})
        self.assertIn("says was withdrawn", "\n".join(f))

    def test_a_name_in_no_reading(self):
        """A --resolve-open name no reading names is reported."""
        f = self.tree(
            **{"docs/tcs-xtce.rst": MANUAL.replace("``bit-zero:first-sent``",
                                                   "first-sent")})
        self.only(f, "resolve.rs:2:", "bit-zero", "named in no reading")

    def test_a_document_names_an_unknown_flag(self):
        """A document that names a --resolve-open name that isn't in
        ISSUES, and isn't planned, is reported."""
        f = self.tree(
            **{"docs/guide.rst": "Give ``--resolve-open no-such-issue``.\n"})
        self.only(f, "docs/guide.rst:1:", "no-such-issue")

    def test_a_planned_flag_may_be_named(self):
        """A name planned under "Not implemented" may be named."""
        self.assertEqual(self.tree(**{"docs/guide.rst": "``--resolve-open "
                                                        "trailing-data``\n"}),
                         [])

    def test_version_differences_are_optional(self):
        """With no version-differences list, nothing is checked of one;
        with one whose issues link back, nothing is reported."""
        back = ISSUES.replace("<tcs-xtce.html#reading-undefined-1>`__.",
                              "<tcs-xtce.html#reading-undefined-1>`__. Version "
                              "difference: `1112-001 "
                              "<xtce-version-differences.html#v1112-001>`__.")
        self.assertEqual(
            self.tree(**{"docs/xtce-issues.rst": back,
                         "docs/xtce-version-differences.rst": VERSIONS}), [])

    def test_a_version_difference_without_its_back_link(self):
        """An issue a version difference names that doesn't link back
        is reported."""
        f = self.tree(**{"docs/xtce-version-differences.rst": VERSIONS})
        self.only(f, "docs/xtce-issues.rst:4:", "v1112-001",
                  "doesn't link back to the version difference")

    def test_a_version_difference_naming_no_issue(self):
        """A version difference that names a missing issue is reported
        as a broken link."""
        f = self.tree(**{"docs/xtce-version-differences.rst": VERSIONS.replace(
                             "undefined-1>", "undefined-8>")})
        self.only(f, "xtce-version-differences.rst:7:", "#undefined-8")

    def test_a_message_naming_a_missing_section(self):
        """A message naming a section the manual lacks is reported."""
        f = self.tree(**{"rust/src/messages.rs": MESSAGES.replace("Limitations",
                                                                  "Limits")})
        self.only(f, "rust/src/messages.rs:2:", "\"Limits\"")

    def test_a_message_naming_a_missing_issue(self):
        """A message naming an issue that doesn't exist is reported."""
        f = self.tree(
            **{"rust/src/messages.rs": MESSAGES.replace("undefined 1;",
                                                        "undefined 1 and 7;")})
        self.only(f, "rust/src/messages.rs:2:", "undefined 7")

    def test_a_message_naming_a_withdrawn_issue(self):
        """A message naming a withdrawn issue is reported."""
        f = self.tree(
            **{"rust/src/messages.rs": MESSAGES.replace("undefined 1;",
                                                        "undefined 3;")})
        self.only(f, "undefined 3", "withdrawn")

    def test_a_message_naming_an_unknown_flag(self):
        """A message naming a --resolve-open name that isn't in ISSUES
        is reported, on the line it is on."""
        f = self.tree(**{"rust/src/messages.rs": MESSAGES.replace("bit-zero:",
                                                                  "bit-one:")})
        self.only(f, "rust/src/messages.rs:3:", "bit-one")

    def test_comments_are_not_messages(self):
        """What a comment says is not checked as a message."""
        f = self.tree(**{"rust/src/other.rs": "// see Nothing in the manual "
                                              "(undefined 9)\n"
                                              "/* undefined 8 */ const C: char "
                                              "= '\"';\n"})
        self.assertEqual(f, [])

    def test_raw_strings_are_messages(self):
        """A raw string literal is checked as a message."""
        f = self.tree(**{"rust/src/other.rs": 'const C: &str = r#"see '
                                              '"Nothing" (undefined 9)"#;\n'})
        self.only(f, "undefined 9")

    def test_an_omg_tracker_link_of_another_form(self):
        """A link to OMG's issue tracker of another form is reported;
        an issue's or a version's page is not."""
        good = ("https://issues.omg.org/issues/XTCE13-4 and "
                "https://issues.omg.org/issues/spec/XTCE/1.3\n")
        self.assertEqual(self.tree(**{"docs/notes.txt": good}), [])
        f = self.tree(
            **{"docs/notes.txt": "https://issues.omg.org/browse/XTCE13-4\n"})
        self.only(f, "docs/notes.txt:1:", "isn't of a form allowed")

    def test_a_link_to_a_private_repository(self):
        """A link to a repository of the owner's that isn't public is
        reported; one to a public one is not."""
        good = "https://github.com/vomlehn/tcs-xtce/issues/1\n"
        self.assertEqual(self.tree(**{"README.md": good}), [])
        f = self.tree(
            **{"README.md": "See https://github.com/vomlehn/not-public/x.\n"})
        self.only(f, "README.md:1:", "not-public", "isn't public")

    # The table of the undefined issues, with a row for each of the three.
    TABLE = """\
.. list-table:: The undefined issues
   :header-rows: 1

   * - No.
     - Issue
   * - `1 <undefined 1_>`__
     - Where bit 0 is
   * - `2 <undefined 2_>`__
     - A longer packet
   * - `3 <undefined 3_>`__
     - Withdrawn

"""

    def with_table(self, table):
        """Runs the checker on the issue list with a table of its issues.

        Args:
            table: The table, put after the list's title.

        Returns:
            The failures the checker finds, as text.
        """
        head = "Issues\n======\n\n"
        return self.tree(
            **{"docs/xtce-issues.rst": ISSUES.replace(head, head + table)})

    def test_a_table_with_a_row_for_each_issue_passes(self):
        """A table with one row for each issue, withdrawn too, in order,
        has nothing to report."""
        self.assertEqual(self.with_table(self.TABLE), [])

    def test_an_issue_with_no_row_in_its_table(self):
        """An issue that its kind's table has no row for is reported."""
        f = self.with_table(
            self.TABLE.replace("   * - `2 <undefined 2_>`__\n     - A longer "
                               "packet\n", ""))
        self.only(f, "docs/xtce-issues.rst:4:", "no row for undefined 2")

    def test_a_row_for_an_issue_the_list_lacks(self):
        """A row for an issue that isn't in the list is reported."""
        f = self.with_table(
            self.TABLE.replace("   * - `3 <undefined 3_>`__\n     - "
                               "Withdrawn\n",
                               "   * - `3 <undefined 3_>`__\n     - Withdrawn\n"
                               "   * - `4 <undefined 4_>`__\n     - None\n"))
        self.only(f, "undefined 4, which the list doesn't have")

    def test_two_rows_for_one_issue(self):
        """Two rows for one issue are each reported."""
        f = self.with_table(
            self.TABLE.replace("   * - `3 <undefined 3_>`__\n     - "
                               "Withdrawn\n",
                               "   * - `3 <undefined 3_>`__\n     - Withdrawn\n"
                               "   * - `3 <undefined 3_>`__\n     - Again\n"))
        self.assertEqual(len(f), 2, f)
        for one in f:
            self.assertIn("more than one row for undefined 3", one)

    def test_rows_out_of_order(self):
        """A row after a row of a higher number is reported."""
        rows = ("   * - `1 <undefined 1_>`__\n     - Where bit 0 is\n"
                "   * - `2 <undefined 2_>`__\n     - A longer packet\n")
        swapped = ("   * - `2 <undefined 2_>`__\n     - A longer packet\n"
                   "   * - `1 <undefined 1_>`__\n     - Where bit 0 is\n")
        f = self.with_table(self.TABLE.replace(rows, swapped))
        self.only(f, "row for undefined 1 after the one for undefined 2")

    def test_a_row_that_shows_one_number_and_links_another(self):
        """A row whose shown number isn't the one it links to is
        reported."""
        f = self.with_table(
            self.TABLE.replace("`3 <undefined 3_>`", "`4 <undefined 3_>`"))
        self.assertTrue(
            any("shows one number and links to another" in x for x in f), f)


# The issue list and manual, with each issue's part in files of its own,
# as docs/issue_includes.py makes lists of.
INCLUDING_ISSUES = """\
Issues
======

.. list-table:: The undefined issues
   :header-rows: 1

   .. include:: issues/undefined-rows.rst

Undefined
=========

.. include:: issues/undefined-sections.rst
"""

INCLUDING_MANUAL = """\
Manual
======

Readings
--------

.. include:: issues/undefined-readings.rst

.. _undefined 1: xtce-issues.html#undefined-1
"""

# The files of the one issue, undefined 1, by their names in its directory.
ISSUE_ONE = {
    "table-header.rst": "* - No.\n  - Issue\n",
    "undefined-1/table-row.rst": "* - `1 <undefined 1_>`__\n  - Where bit 0 "
                                 "is\n  - Bit layout\n",
    "undefined-1/section.rst": ".. _undefined 1:\n\nUndefined 1: Where bit 0 "
                               "is\n"
                               "~~~~~~~~~~~~~~~~~~~~~~~~~~~~~\n\n"
                               "tcs-xtce's reading: `undefined 1 in the "
                               "manual\n"
                               "<tcs-xtce.html#reading-undefined-1>`__.\n",
    "undefined-1/reading.rst": "1. .. _reading-undefined-1:\n\n"
                               "   **Where bit 0 is** (`undefined 1`_).\n",
    "undefined-1/place.txt": "section-area: Bit layout\n"}


class IncludedIssuesTest(unittest.TestCase):
    """Runs the checker on trees whose issues have files of their own."""

    def tree(self, **changes):
        """Makes a tree of issues in files, consistent but for changes.

        Args:
            **changes: For each file of docs/issues to change, its path
                       within it with "__" for "/" and "_dash_" for "-"
                       and "_dot_" for ".", the text to give it, or None
                       to leave it out; and "docs" files by their names
                       as in XrefCheckTest.tree.

        Returns:
            The failures the checker finds in it, as text.
        """
        files = {"docs/xtce-issues.rst": INCLUDING_ISSUES,
                 "docs/tcs-xtce.rst": INCLUDING_MANUAL}
        for name, text in ISSUE_ONE.items():
            files["docs/issues/" + name] = text
        files["docs/issue_includes.py"] = (
            Path(__file__).with_name("..") / "docs"
            / "issue_includes.py").resolve().read_text(encoding="utf-8")
        files.update(changes)
        with tempfile.TemporaryDirectory() as top:
            for rel, text in files.items():
                if text is None:
                    continue
                path = Path(top) / rel
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
            return [str(f) for f in xref_check.Checker(top).run()]

    def test_issues_in_files_of_their_own_pass(self):
        """The issues' files, put together, have nothing to report."""
        self.assertEqual(self.tree(), [])

    def test_a_failure_names_the_issues_file(self):
        """A failure in an included file is reported at its place in that
        file, not in the document that includes it."""
        f = self.tree(
            **{"docs/issues/undefined-1/reading.rst": ISSUE_ONE[
                   "undefined-1/reading.rst"].replace("(`undefined 1`_)",
                                                      "(undefined 1)")})
        self.assertEqual(len(f), 1, f)
        self.assertIn("docs/issues/undefined-1/reading.rst:1:", f[0])
        self.assertIn("doesn't link back", f[0])

    def test_an_issue_with_no_row_file(self):
        """An issue whose directory has no table-row.rst has no row in
        its table, which is reported."""
        f = self.tree(**{"docs/issues/undefined-1/table-row.rst": None})
        self.assertEqual(len(f), 1, f)
        self.assertIn("has no row for undefined 1", f[0])

    def test_a_file_in_the_directory_of_another_issue(self):
        """A section in the directory of a different issue is reported."""
        f = self.tree(**{"docs/issues/undefined-2/section.rst": ISSUE_ONE[
                             "undefined-1/section.rst"]})
        self.assertTrue(any("docs/issues/undefined-2/section.rst:1:" in x
                            and "doesn't start with a line for that issue" in x
                            for x in f), f)

    def test_a_heading_that_names_another_issue(self):
        """A section whose heading names an issue other than its anchor's
        is reported at the heading."""
        f = self.tree(
            **{"docs/issues/undefined-1/section.rst": ISSUE_ONE[
                   "undefined-1/section.rst"].replace("Undefined 1: Where",
                                                      "Undefined 7: Where")})
        self.assertEqual(len(f), 1, f)
        self.assertIn("docs/issues/undefined-1/section.rst:3:", f[0])
        self.assertIn("doesn't start with 'Undefined 1:'", f[0])

    def test_a_loop_of_includes(self):
        """A document that includes itself is reported, with the loop."""
        f = self.tree(**{"docs/loop.rst": ".. include:: loop.rst\n"})
        self.assertTrue(any("includes loop" in x for x in f), f)


if __name__ == "__main__":
    unittest.main()

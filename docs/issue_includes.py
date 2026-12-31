"""Makes the lists the issue documents include, from each issue's files.

docs/xtce-issues.rst and docs/tcs-xtce.rst don't hold the issues
themselves: each issue has a directory of its own, docs/issues/<kind>-<n>/
(such as docs/issues/ambiguous-108/), and the two documents pull its files
in with ``.. include::``. A branch that adds an issue adds a directory and
edits no line of either document, so two such branches never conflict.

An issue's directory holds:

* table-row.rst: its row in the table of the issues of its kind in
  xtce-issues.rst (not for a withdrawn issue, which has no row);
* section.rst: its section in xtce-issues.rst;
* reading.rst: its entry in the list of readings in tcs-xtce.rst (not for
  an issue that has none);
* place.txt: where its section and its reading go, an optional file of
  lines ``key: value``. The keys are ``section-area`` and ``reading-area``,
  the heading each goes under (an area from AREAS below; by default, the
  area in its table row, and for the reading the section's), and
  ``section-order`` and ``reading-order``, whole numbers that order the
  entries under one heading (by default after every entry that has one,
  by issue number). The documents order the entries by topic, not by
  number, so a new issue picks a number between its neighbours', and the
  existing ones step by 10 to leave room.

The rows of the open-issues table of --resolve-open in tcs-xtce.rst are one
file each, docs/issues/resolve-open/<name>.rst, in the order of their names.

tcs-xtce.rst links to each issue's section in xtce-issues.html by its
name, such as `undefined 41`_, so it needs a link target for each issue,
such as ``.. _undefined 41: xtce-issues.html#undefined-41``. Those are
made here as well, one for each issue directory, so that no branch that
adds an issue edits a shared list of them.

This program makes, in docs/issues/, the files the documents include:
<kind>-rows.rst (the rows of a kind's table), <kind>-sections.rst,
<kind>-readings.rst (with <kind>-readings.origins, which says which file
and line each of its lines is from, for tests/xref_check.py to name in
a failure), issue-links.rst (the link targets) and
resolve-open-rows.rst. They are made, never
committed (docs/issues/.gitignore), by ``make`` in docs, which runs this
program when any issue file is newer than they are, and by
tests/xref_check.py.

Run as ``python3 -I docs/issue_includes.py [DOCS]`` from the top of a
checkout, DOCS being its docs directory (by default, this file's).
"""

import re
import sys
from pathlib import Path

# The four kinds of issue in XTCE, in the order the documents give them.
KINDS = ("undefined", "incomplete", "ambiguous", "contradictory")

# The areas the issues are grouped under, in the order the documents give
# them. An issue's section or reading names one; a new area is added here,
# at its place in the order.
AREAS = ("Conformance", "Bit layout", "Types and encodings",
         "Containers and streams", "Documents", "Commands",
         "Alarms, algorithms and names")

# What makes the files, said at the head of each of them that can say it.
NOTICE = (".. Made by docs/issue_includes.py from the files in docs/issues/; "
          "not committed.")

# An issue's directory name, such as ambiguous-108.
ISSUE_DIR = re.compile(r"(%s)-([1-9]\d*)" % "|".join(KINDS))

# The order of an entry that gives none: after every one that does.
UNORDERED = 10 ** 6

# The keys of a place.txt.
PLACE_KEYS = ("section-area", "section-order", "reading-area", "reading-order")


class IssueFileError(Exception):
    """A file under docs/issues/ that is missing, misnamed or malformed."""


def read_lines(path):
    """Reads a file of an issue as lines.

    Args:
        path: The file.

    Returns:
        Its lines, without line ends.
    """
    return path.read_text(encoding="utf-8").splitlines()


def issue_dirs(issues):
    """Finds each issue's directory.

    Args:
        issues: The docs/issues directory.

    Returns:
        {(kind, number): directory} for each issue.

    Raises:
        IssueFileError: A directory has a name that is neither an issue's
            nor "resolve-open".
    """
    found = {}
    for d in sorted(issues.iterdir()):
        if not d.is_dir() or d.name == "resolve-open":
            continue
        m = ISSUE_DIR.fullmatch(d.name)
        if m is None:
            raise IssueFileError(f"{d} is a directory whose name isn't an "
                                 "issue's, which is <kind>-<number> with the "
                                 f"kind one of {', '.join(KINDS)} and no "
                                 "leading zero, such as ambiguous-108: rename "
                                 "it, or move it out of docs/issues")
        found[(m.group(1), int(m.group(2)))] = d
    return found


def read_place(d):
    """Reads an issue's place.txt.

    Args:
        d: The issue's directory.

    Returns:
        {key: value} for each line of the file, the orders as numbers;
        empty if it has no place.txt.

    Raises:
        IssueFileError: A line isn't "key: value" of a known key, or an
            order isn't a whole number.
    """
    path = d / "place.txt"
    place = {}
    if not path.is_file():
        return place
    for n, line in enumerate(read_lines(path), 1):
        key, sep, value = line.partition(": ")
        if not sep or key not in PLACE_KEYS or not value.strip():
            raise IssueFileError(f"{path}:{n}: '{line}' isn't 'key: value' "
                                 f"with a key of {', '.join(PLACE_KEYS)}: "
                                 "correct the line")
        if key.endswith("-order"):
            if not value.isdecimal():
                raise IssueFileError(f"{path}:{n}: the order '{value}' isn't a "
                                     "whole number: give one, such as 125")
            place[key] = int(value)
        else:
            if value not in AREAS:
                raise IssueFileError(f"{path}:{n}: the area '{value}' isn't "
                                     f"one of {', '.join(AREAS)}: correct it, "
                                     "or add the area to AREAS in "
                                     "docs/issue_includes.py")
            place[key] = value
    return place


def row_area(d):
    """Reads the area from an issue's table row.

    Args:
        d: The issue's directory.

    Returns:
        The row's third cell, its area; None if it has no row.
    """
    path = d / "table-row.rst"
    if not path.is_file():
        return None
    lines = read_lines(path)
    return lines[2][4:] if len(lines) > 2 else None


def entries(dirs, part):
    """Lists the entries of one part of the issues, grouped by area.

    Args:
        dirs:    {(kind, number): directory} of the issues.
        part:    "section" or "reading": which file of each issue.

    Returns:
        {kind: [(area, [file name relative to docs/issues, ...])]}, the
        areas in the order of AREAS, the files in the order of their
        entries.

    Raises:
        IssueFileError: An issue has no area for the part, or a place.txt
            that is wrong.
    """
    per_kind = {k: {} for k in KINDS}
    for (kind, n), d in sorted(dirs.items()):
        if not (d / f"{part}.rst").is_file():
            continue
        place = read_place(d)
        area = (place.get(f"{part}-area") or place.get("section-area")
                or row_area(d))
        if area not in AREAS:
            raise IssueFileError(f"{d}: no area for its {part}: give "
                                 f"'{part}-area: <area>' in its place.txt, the "
                                 f"area being one of {', '.join(AREAS)}")
        order = place.get(f"{part}-order", UNORDERED)
        per_kind[kind].setdefault(area, []).append(
            (order, n, f"{d.name}/{part}.rst"))
    out = {}
    for kind, areas in per_kind.items():
        out[kind] = [(a, [f for _, _, f in sorted(areas[a])]) for a in AREAS
                     if a in areas]
    return out


def headed_includes(issues, groups, underline, inline):
    """Makes the text of a file that gathers entries under headings.

    Args:
        issues:    The docs/issues directory.
        groups:    [(area, [file, ...])] in order.
        underline: The character that underlines an area's heading.
        inline:    Whether to copy the files' lines in, rather than
                   include each file. Items of one list can't be
                   included one at a time: an include between two
                   items ends the list, and the second starts a list
                   of its own.

    Returns:
        (lines, origins): the lines (the notice, then each area's
        heading and its files, included or copied in, each followed by a
        blank line), and for each the file in issues and the line, such
        as "undefined-1/reading.rst:3", it was copied from, or "-" for
        one made here.
    """
    lines, origins = [NOTICE, ""], ["-", "-"]
    for area, files in groups:
        lines += [area, underline * len(area), ""]
        origins += ["-"] * 3
        for f in files:
            if inline:
                text = read_lines(issues / f)
                lines += text + [""]
                origins += [f"{f}:{n}" for n in range(1, len(text) + 1)]
                origins.append("-")
            else:
                lines += [f".. include:: {f}", ""]
                origins += ["-", "-"]
    return lines, origins


def rows_of(d, header, names):
    """Joins a table's header and rows.

    Args:
        d:      docs/issues.
        header: The file, in d, of the header row.
        names:  The rows' files, relative to d, in order.

    Returns:
        The lines: the header row, then each row.
    """
    lines = read_lines(d / header)
    for name in names:
        lines += read_lines(d / name)
    return lines


def issue_links(dirs):
    """Makes the link target of each issue's section in xtce-issues.html.

    Args:
        dirs: {(kind, number): directory} of the issues.

    Returns:
        The lines: the notice, a blank line, then a target such as
        ``.. _undefined 41: xtce-issues.html#undefined-41`` for each
        issue, by kind in the order of KINDS, then by number.
    """
    lines = [NOTICE, ""]
    for kind in KINDS:
        for n in sorted(n for k, n in dirs if k == kind):
            lines.append(f".. _{kind} {n}: xtce-issues.html#{kind}-{n}")
    return lines


def write_if_changed(path, lines):
    """Writes a file unless it already has that text, so that make sees
    no change where there is none.

    Args:
        path:  The file.
        lines: Its lines.

    Returns:
        True if the file was written.
    """
    text = "\n".join(lines) + "\n"
    if path.is_file() and path.read_text(encoding="utf-8") == text:
        return False
    path.write_text(text, encoding="utf-8")
    return True


def write_all(docs):
    """Makes every file the issue documents include.

    Args:
        docs: The docs directory.

    Raises:
        IssueFileError: A file under docs/issues is misnamed or wrong.
    """
    issues = docs / "issues"
    dirs = issue_dirs(issues)
    sections = entries(dirs, "section")
    readings = entries(dirs, "reading")
    for kind in KINDS:
        rows = [f"{d.name}/table-row.rst" for (k, _), d in sorted(dirs.items())
                if k == kind and (d / "table-row.rst").is_file()]
        write_if_changed(issues / f"{kind}-rows.rst",
                         rows_of(issues, "table-header.rst", rows))
        write_if_changed(issues / f"{kind}-sections.rst",
                         headed_includes(issues, sections[kind], "-", False)[0])
        lines, origins = headed_includes(issues, readings[kind], "~", True)
        write_if_changed(issues / f"{kind}-readings.rst", lines)
        write_if_changed(issues / f"{kind}-readings.origins", origins)
    write_if_changed(issues / "issue-links.rst", issue_links(dirs))
    if (issues / "resolve-open-header.rst").is_file():
        names = sorted(p.stem for p in (issues / "resolve-open").glob("*.rst"))
        write_if_changed(issues / "resolve-open-rows.rst",
                         rows_of(issues, "resolve-open-header.rst",
                                 [f"resolve-open/{n}.rst" for n in names]))


def main():
    """Makes the files of the docs directory named on the command line,
    or of this one."""
    docs = (Path(sys.argv[1]) if len(sys.argv) > 1
            else Path(__file__).resolve().parent)
    try:
        write_all(docs)
    except IssueFileError as e:
        print(e, file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()

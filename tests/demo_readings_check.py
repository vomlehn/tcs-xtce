"""Checks the files of the demo mission's --resolve-open readings.

The readings the demo mission is read with are one file per issue in
tests/mission/demo-resolve-open/ (its README says why), so that branches
that each add one never edit the same file. The check fails, naming the
file and how to fix it, where a file there:

1. isn't named ``<issue>.txt``, an issue's --resolve-open name (lower
   case letters, digits and hyphens), other than the README;
2. holds no reading, or more than one: other than comment lines,
   starting with #, and empty lines, it has exactly one line;
3. has a reading that isn't ``<issue>:<reading>``, the issue being the
   one its name gives and the reading a name of the same form.

Whether the issue and the reading exist is left to tcs-xtce, which
refuses an unknown one when the demo is read.

Run as ``python3 -I tests/demo_readings_check.py [DIR]`` from the top of
a checkout, DIR being the directory of the files (by default, the
checkout's); it prints each failure and exits 1 if there is one.
"""

import re
import sys
from pathlib import Path

# The directory of the readings, relative to the top of the checkout.
READINGS = "tests/mission/demo-resolve-open"

# A --resolve-open issue's or reading's name.
NAME = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")

# The files there that aren't readings.
OTHERS = ("README",)


def check_file(path):
    """Checks one file of readings.

    Args:
        path: The file.

    Returns:
        What is wrong with it, one message each; empty if nothing is.
    """
    if path.name in OTHERS:
        return []
    issue = path.name.removesuffix(".txt")
    if path.suffix != ".txt" or not NAME.fullmatch(issue):
        return [f"{path}: the name isn't <issue>.txt, an issue's "
                "--resolve-open name with .txt after it, such as "
                "range-form.txt: rename the file, or move it out of the "
                "directory"]
    text = path.read_text(encoding="utf-8").splitlines()
    lines = [(n, line) for n, line in enumerate(text, 1) if line
             and not line.startswith("#")]
    if len(lines) != 1:
        return [f"{path}: {len(lines)} lines that aren't comments, where there "
                f"must be one, the reading {issue}:<reading>: keep one reading "
                "in the file, and start any other line with #"]
    n, line = lines[0]
    given, sep, reading = line.partition(":")
    if given != issue or not sep or not NAME.fullmatch(reading):
        return [f"{path}:{n}: '{line}' isn't {issue}:<reading>, the issue the "
                "file is named for followed by a colon and a reading's name, "
                "such as range-form:outside: correct the line, or name the "
                "file for the issue it gives"]
    return []


def check(directory):
    """Checks every file of the readings.

    Args:
        directory: The directory of the readings.

    Returns:
        What is wrong, one message each; empty if nothing is.
    """
    if not directory.is_dir():
        return [f"{directory}: no such directory, which holds the demo "
                "mission's readings, one file per issue: restore it"]
    failures = []
    for path in sorted(directory.iterdir()):
        failures += check_file(path)
    return failures


def main():
    """Checks the directory named on the command line, or the
    checkout's."""
    directory = (Path(sys.argv[1]) if len(sys.argv) > 1
                 else Path(__file__).resolve().parents[1] / READINGS)
    failures = check(directory)
    for f in failures:
        print(f, file=sys.stderr)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

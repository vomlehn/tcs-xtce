"""Check the Rust binding generator against the Python one.

The Rust ``tcs-xtce-binding`` (rust/tcs-xtce-binding) is a port of the
Python ``tcs_xtce.binding``.  This script builds it and compares what the
two write, byte for byte: the Rust module (types, reader and handler), the
PyO3 conversions, the Python dataclasses and the sample documents.

It compares twice:

* before layout: the Python emitters' text, got by calling them directly,
  against the Rust binary's with ``--no-layout``;
* after layout: ``python3 -m tcs_xtce.binding``'s files against the Rust
  binary's, which lays out its text with the tcs-xtce-format crate.

Usage: python3 -I tests/binding_check.py [--before | --after]
                                          [--binary PATH]
                                          (from the top of the repository)

``--before`` or ``--after`` makes only that comparison.  ``--binary`` uses
a binary already built instead of building one with cargo.  Prints each
output that differs, with its first differing lines, and exits with status
1 if any does.
"""

from __future__ import annotations

import argparse
import difflib
import filecmp
import json
import subprocess
import sys
import tempfile
from pathlib import Path

TOP = Path(__file__).resolve().parents[1]
XSD = TOP / "references" / "SpaceSystem.xsd"
sys.path[:0] = [str(TOP / "python")]

from tcs_xtce.binding import (  # noqa: E402
    binding, emit_pyo3, emit_python, emit_rust, sample, xsd)

# Each output: its command-line option and its file name.
OUTPUTS = [("--rust", "rust.rs"), ("--pyo3", "pyo3.rs"),
           ("--python", "python.py"), ("--sample", "samples")]


def build() -> Path:
    """Builds the Rust binding generator with cargo.

    Returns:
        The binary.

    Raises:
        subprocess.CalledProcessError: If cargo fails.
    """
    subprocess.run(["cargo", "build", "--release", "--quiet", "-p",
                    "tcs-xtce-binding"], cwd=TOP / "rust", check=True)
    meta = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"],
        cwd=TOP / "rust", check=True, capture_output=True, text=True).stdout
    target = Path(json.loads(meta)["target_directory"])
    return target / "release" / "tcs-xtce-binding"


def generate(cmd: list[str], out: Path) -> None:
    """Runs a generator, writing every output into a directory.

    Args:
        cmd: The generator's command, without its output options.
        out: The directory.

    Raises:
        subprocess.CalledProcessError: If the generator fails.
    """
    args = []
    for option, name in OUTPUTS:
        args += [option, str(out / name)]
    subprocess.run(cmd + ["--xsd", str(XSD)] + args, cwd=TOP / "python",
                   check=True, stdout=subprocess.DEVNULL)


def python_before(out: Path) -> None:
    """Writes the Python emitters' text, before layout, into a directory.

    Args:
        out: The directory.
    """
    b = binding.build(xsd.parse(str(XSD)))
    texts = {"rust.rs": emit_rust.emit(b), "pyo3.rs": emit_pyo3.emit(b),
             "python.py": emit_python.emit(b)}
    texts.update((f"samples/{n}", t) for n, t in sample.generate(b))
    for name, text in texts.items():
        path = out / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def compare(left: Path, right: Path, what: str) -> int:
    """Compares the files two generators wrote.

    Args:
        left:  The Python generator's directory.
        right: The Rust generator's directory.
        what:  What the comparison is, for the report.

    Returns:
        How many files differ or are only in one directory.
    """
    names = sorted({p.relative_to(left) for p in left.rglob("*") if p.is_file()}
                   | {p.relative_to(right) for p in right.rglob("*")
                      if p.is_file()})
    bad = 0
    for name in names:
        a, b = left / name, right / name
        if a.is_file() and b.is_file() and filecmp.cmp(a, b, shallow=False):
            continue
        bad += 1
        if not (a.is_file() and b.is_file()):
            side = "Python" if a.is_file() else "Rust"
            print(f"{what}: {name}: only the {side} generator writes it")
            continue
        print(f"{what}: {name}: differs")
        diff = difflib.unified_diff(a.read_text(encoding="utf-8").splitlines(),
                                    b.read_text(encoding="utf-8").splitlines(),
                                    "python", "rust", lineterm="", n=1)
        for i, line in enumerate(diff):
            if i == 40:
                print("    ...")
                break
            print("    " + line)
    print(f"{what}: {len(names) - bad} of {len(names)} files identical")
    return bad


def main() -> int:
    """Builds the Rust generator and compares its outputs with Python's.

    Returns:
        The exit status: 0 if every output is identical, else 1.
    """
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    which = p.add_mutually_exclusive_group()
    which.add_argument("--before", action="store_true",
                       help="compare only the text before layout")
    which.add_argument("--after", action="store_true",
                       help="compare only the laid-out files")
    p.add_argument("--binary", type=Path,
                   help="the Rust generator, instead of building it")
    args = p.parse_args()
    exe = str((args.binary or build()).resolve())
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        if not args.after:
            python_before(t / "py-before")
            generate([exe, "--no-layout"], t / "rs-before")
            bad += compare(t / "py-before", t / "rs-before", "before layout")
        if not args.before:
            generate([sys.executable, "-m", "tcs_xtce.binding"], t / "py-after")
            generate([exe], t / "rs-after")
            bad += compare(t / "py-after", t / "rs-after", "after layout")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

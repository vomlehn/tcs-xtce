"""Compare tcs-xtce-format, the Rust port of the code formatters, with the
Python it is ported from.

The generators' formatters are being ported to Rust: ``wrap`` and
``split_rust_strings`` (tcs_xtce.binding.wrap), the binding's
``rustfmt``, ``pyalign`` (tcs_xtce.binding.pyalign) and the Python
standard library's ``textwrap.wrap``.  This runs the Python generators --
the compiler, for every mission tests/model_check.py lists and in every
language, and the binding generator on the XSD -- capturing every text
they pass to those functions, adds every Python file in git and the
generated Python, each also with its statements joined onto one line, and
textwrap's edge cases, and has the Rust crate's ``format_check`` example
do the same work.  Every result must be byte for byte the Python's.

It then runs both ``pyalign`` programs, the Python module and the Rust
binary, with and without ``--check``, on the same files and on copies with
their statements joined, and compares their exit statuses, messages and
the files they leave.

Usage: python3 -I tests/format_check.py FORMAT_CHECK PYALIGN
"""

from __future__ import annotations

import contextlib
import difflib
import glob
import io
import json
import os
import shutil
import subprocess
import sys
import tempfile
import textwrap
import tokenize
from pathlib import Path

TOP = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOP / "python"))
sys.path.insert(0, str(TOP / "tests"))

import tcs_xtce.__main__ as compiler_main  # noqa: E402
import tcs_xtce.binding.__main__ as binding_main  # noqa: E402
from model_check import MISSIONS  # noqa: E402
from tcs_xtce.binding import pyalign, wrap  # noqa: E402

# The generated Python, which git doesn't keep.
GENERATED_PY = ["python/tcs_xtce/generated.py", "python/tests/mission/demo*.py",
                "examples/*/python/*.py"]

# Python files in git that don't end in .py.
SCRIPTS = ["examples/to-from/to-from"]

# Text for textwrap's edge cases.
EDGE_TEXTS = ["", " ", "a", "hello world", "  leading and trailing  ",
              "tab\tseparated\ttext\t\twith\ttabs", "a\tb", "\tindented",
              "multiple    spaces   here", "line\nbreaks\r\nand\x0bvt\x0cff",
              "averyveryveryverylongwordthatdoesnotfitanywhere" * 3,
              "well-known hyphen-ated words-that break-on-hyphens",
              "--double --dashes -- em--dash and -- spaced",
              "a-b-c-d-e-f-g-h-i-j-k", "x" * 100 + "-" + "y" * 10,
              "-" * 30 + "abc", "abc-" + "-" * 30,
              "non-ascii café naïve über straße ünïcödé-wörds-here",
              "Look, goof-ball -- use the -b option!",
              "ends.  Two spaces.  Here.", "\u00a0nbsp\u00a0inside\u00a0 x",
              "trailing-", "-leading", "---", "a --- b", "1-2 12-ab ab-12",
              "self-evident, e.g. this--that, re-run'd \"quoted-word\"",
              "x\x1cy\x1dz \u2003em-space \u3000ideographic"]

# The arguments of textwrap.wrap the port takes, besides the text and the
# width, and their defaults.
TEXTWRAP_ARGS = {"initial_indent": "", "subsequent_indent": "",
                 "break_long_words": True, "break_on_hyphens": True}

# Widths and indents for textwrap's edge cases.
EDGE_WIDTHS = [1, 2, 3, 5, 8, 12, 20, 40, 72]
EDGE_INDENTS = [("", ""), ("# ", "# "), ("    * ", "      "),
                ("an-indent-wider-than-some-widths ", "  ")]


class Recorder:
    """The cases the generators give the formatters, and the Python's
    results."""

    def __init__(self) -> None:
        """Starts with no cases."""
        # Each case: the op and its arguments, as format_check reads it.
        self.cases: list[dict] = []
        # The Python's result of each case: {"ok": ...} or {"err": ...}.
        self.expected: list[dict] = []
        # Where each case came from.
        self.origins: list[str] = []
        # The cases seen, as JSON, so that each is run once.
        self.seen: set[str] = set()
        # Where the cases being recorded come from.
        self.origin = ""
        # textwrap.wrap calls with arguments the port doesn't take.
        self.unported: list[str] = []

    def add(self, case: dict, result: dict) -> None:
        """Records a case once.

        Args:
            case:   The op and its arguments.
            result: The Python's result.
        """
        key = json.dumps(case, sort_keys=True)
        if key in self.seen:
            return
        self.seen.add(key)
        self.cases.append(case)
        self.expected.append(result)
        self.origins.append(self.origin)

    def run(self, case: dict, fn) -> object:
        """Runs a case with the Python and records it.

        Args:
            case: The op and its arguments.
            fn:   Runs the case with the Python.

        Returns:
            What ``fn`` returns.

        Raises:
            Exception: What ``fn`` raises, once recorded.
        """
        try:
            out = fn()
        except ValueError as e:
            self.add(case, {"err": str(e)})
            raise
        self.add(case, {"ok": out})
        return out


REC = Recorder()

_wrap = wrap.wrap
_split = wrap.split_rust_strings
_rustfmt = binding_main.rustfmt
_textwrap = textwrap.wrap


def rec_wrap(text: str, lang: str, width: int = wrap.WIDTH) -> str:
    """Wraps code as ``wrap.wrap`` does, recording the case.

    Args:
        text:  The code.
        lang:  Its language.
        width: The widest a line may be.

    Returns:
        The wrapped code.
    """
    case = {"op": "wrap", "text": text, "lang": lang, "width": width}
    return REC.run(case, lambda: _wrap(text, lang, width))


def rec_rustfmt(text: str) -> str:
    """Formats Rust as the binding's ``rustfmt`` does, recording the case
    and its ``split_rust_strings``.

    Args:
        text: The Rust source.

    Returns:
        The formatted source.
    """
    case = {"op": "split_rust_strings", "text": text}
    REC.run(case, lambda: _split(text))
    return REC.run({"op": "rustfmt", "text": text}, lambda: _rustfmt(text))


def rec_textwrap(text: str, width: int = 70, **kw) -> list[str]:
    """Fills text as ``textwrap.wrap`` does, recording the case.

    Args:
        text:  The text.
        width: The widest a line may be.
        **kw:  textwrap's other arguments.

    Returns:
        The lines.
    """
    extra = set(kw) - set(TEXTWRAP_ARGS)
    if extra:
        REC.unported.append(f"{REC.origin}: textwrap.wrap({sorted(extra)})")
    case = {"op": "textwrap", "text": text, "width": width}
    for name, default in TEXTWRAP_ARGS.items():
        case[name] = kw.get(name, default)
    out = _textwrap(text, width, **kw)
    # A copy, since callers add to the list they get.
    REC.add(case, {"ok": list(out)})
    return out


def capture_generators(tmp: str) -> None:
    """Runs the compiler on every mission in every language, and the
    binding generator on the XSD, recording what they format.

    Args:
        tmp: A directory for what they write.
    """
    compiler_main.wrap = rec_wrap
    compiler_main.rustfmt = rec_rustfmt
    binding_main.wrap = rec_wrap
    binding_main.rustfmt = rec_rustfmt
    textwrap.wrap = rec_textwrap
    out = os.path.join(tmp, "out")
    langs = [["--lang", "c"], ["--lang", "c++"], ["--lang", "python"],
             ["--lang", "rust"],
             ["--lang", "rust", "--dynamic-allocations", "false"]]
    sink = io.StringIO()
    for docs in MISSIONS:
        paths = [str(TOP / d) for d in docs]
        for lang in langs:
            REC.origin = f"{' '.join(docs)} {' '.join(lang)}"
            with (contextlib.redirect_stderr(sink),
                  contextlib.redirect_stdout(sink)):
                status = compiler_main.main(paths + lang + [out])
                if status:
                    compiler_main.main(paths + lang
                                       + ["--skip-unsupported", out])
    REC.origin = "the XSD binding"
    argv = sys.argv
    sys.argv = ["tcs_xtce.binding", "--xsd",
                str(TOP / "references" / "SpaceSystem.xsd")]
    for opt, name in [("--rust", "b.rs"), ("--cpp-header", "b.hpp"),
                      ("--cpp-source", "b.cpp"), ("--python", "b.py"),
                      ("--pyo3", "pyo3.rs")]:
        sys.argv += [opt, os.path.join(tmp, name)]
    try:
        with contextlib.redirect_stdout(sink):
            binding_main.main()
    finally:
        sys.argv = argv
        textwrap.wrap = _textwrap


def python_files() -> list[str]:
    """Lists the Python files to lay out: those in git and the generated
    ones.

    Returns:
        Their paths, relative to the top of the repository.
    """
    tracked = subprocess.run(["git", "ls-files", "*.py"], cwd=TOP,
                             capture_output=True, text=True,
                             check=True).stdout.split()
    out = tracked + SCRIPTS
    for pattern in GENERATED_PY:
        out += sorted(str(Path(p).relative_to(TOP))
                      for p in glob.glob(str(TOP / pattern)))
    return out


def joined(src: str) -> str:
    """Joins the lines of each statement that spans several, so that
    pyalign has all of them to lay out.

    A line end next to a comment stays, and so does a statement that
    can't be tokenized.

    Args:
        src: The source.

    Returns:
        The source with its continuation lines joined.
    """
    try:
        toks = list(tokenize.generate_tokens(io.StringIO(src).readline))
    except (SyntaxError, tokenize.TokenError):
        return src
    offs = [0]
    for ln in src.splitlines(keepends=True):
        offs.append(offs[-1] + len(ln))

    def off(pos: tuple[int, int]) -> int:
        """Gives the offset in ``src`` of a token position.

        Args:
            pos: The row, from 1, and column.

        Returns:
            The offset.
        """
        return offs[pos[0] - 1] + pos[1]

    skip = (tokenize.NL, tokenize.INDENT, tokenize.DEDENT)
    cuts = []
    depth = 0
    for i, t in enumerate(toks):
        if t.type == tokenize.OP and t.string in "([{":
            depth += 1
        elif t.type == tokenize.OP and t.string in ")]}":
            depth -= 1
        if t.type != tokenize.NL or depth <= 0:
            continue
        j = i - 1
        while j >= 0 and toks[j].type in skip:
            j -= 1
        k = i + 1
        while k < len(toks) and toks[k].type in skip:
            k += 1
        if j < 0 or k >= len(toks) or toks[j].end[0] == toks[k].start[0]:
            continue
        a, b = toks[j], toks[k]
        if tokenize.COMMENT in (a.type, b.type):
            continue
        gap = "" if a.string in "([{" or b.string in ")]}," else " "
        cuts.append((off(a.end), off(b.start), gap))
    out = src
    for start, end, gap in sorted(set(cuts), reverse=True):
        out = out[:start] + gap + out[end:]
    return out


def capture_align(files: list[str]) -> None:
    """Records pyalign's layout of every Python file, as it is and with
    its statements joined.

    Args:
        files: The files, relative to the top of the repository.
    """
    for f in files:
        src = (TOP / f).read_text(encoding="utf-8")
        for origin, text in [(f, src), (f"{f} joined", joined(src))]:
            REC.origin = origin
            with contextlib.suppress(ValueError):
                REC.run({"op": "align", "text": text},
                        lambda: pyalign.align(text))


def capture_textwrap_edges() -> None:
    """Records textwrap's edge cases, with each kind of break on and
    off."""
    REC.origin = "textwrap edge case"
    for text in EDGE_TEXTS:
        for width in EDGE_WIDTHS:
            for first, rest in EDGE_INDENTS:
                if len(first) >= width and text[:1].isspace():
                    # CPython loops forever on text that starts with white
                    # space when the first line has no room, as the port does.
                    continue
                for long_words in (True, False):
                    for hyphens in (True, False):
                        rec_textwrap(text, width, initial_indent=first,
                                     subsequent_indent=rest,
                                     break_long_words=long_words,
                                     break_on_hyphens=hyphens)


def compare(tool: str, tmp: str) -> list[str]:
    """Runs the cases through the Rust and compares the results with the
    Python's.

    Args:
        tool: The format_check example.
        tmp:  A directory for the cases and results.

    Returns:
        A line for each case whose results differ.
    """
    cases = os.path.join(tmp, "cases.json")
    results = os.path.join(tmp, "results.json")
    with open(cases, "w", encoding="utf-8") as f:
        json.dump(REC.cases, f)
    subprocess.run([tool, cases, results], check=True)
    with open(results, encoding="utf-8") as f:
        got = json.load(f)
    failed = []
    counts: dict[str, int] = {}
    for case, want, have, origin in zip(REC.cases, REC.expected, got,
                                        REC.origins):
        op = case["op"] + (f" {case['lang']}" if case["op"] == "wrap" else "")
        counts[op] = counts.get(op, 0) + 1
        if want == have:
            continue
        failed.append(f"{op} from {origin}")
        a = json.dumps(want, indent=0) if "ok" not in want else want["ok"]
        b = json.dumps(have, indent=0) if "ok" not in have else have["ok"]
        if isinstance(a, list):
            a, b = "\n".join(a) + "\n", "\n".join(b) + "\n"
        diff = difflib.unified_diff(a.splitlines(True), b.splitlines(True),
                                    "python", "rust", n=1)
        print(f"format_check: {op} from {origin} differs", file=sys.stderr)
        sys.stderr.writelines(list(diff)[:30])
    for op in sorted(counts):
        print(f"format_check: {op}: {counts[op]} cases")
    return failed


def run_tool(cmd: list[str], files: list[str], check: bool) -> tuple[int, str]:
    """Runs a pyalign program.

    Args:
        cmd:   The program.
        files: The files to give it.
        check: Whether to give it ``--check``.

    Returns:
        Its exit status and what it wrote to standard error.
    """
    r = subprocess.run(cmd + (["--check"] if check else []) + files,
                       capture_output=True, text=True, cwd=TOP)
    return r.returncode, r.stderr


def compare_programs(rust: str, files: list[str], tmp: str) -> list[str]:
    """Runs the Python and Rust pyalign programs on the files and on
    copies with their statements joined, and compares what they do.

    Args:
        rust:  The Rust pyalign binary.
        files: The files, relative to the top of the repository.
        tmp:   A directory for the copies.

    Returns:
        A line for each difference.
    """
    python = [sys.executable, "-m", "tcs_xtce.binding.pyalign"]
    env_path = str(TOP / "python")
    os.environ["PYTHONPATH"] = env_path
    failed = []
    copies = {}
    for side in ("python", "rust"):
        d = os.path.join(tmp, side)
        os.makedirs(d, exist_ok=True)
        copies[side] = []
        for i, f in enumerate(files):
            src = (TOP / f).read_text(encoding="utf-8")
            p = os.path.join(d, f"{i:03d}-{Path(f).name}")
            with open(p, "w", encoding="utf-8") as out:
                out.write(joined(src))
            copies[side].append(p)
    runs = [("the files, --check", files, files, True),
            ("the joined copies, --check", copies["python"], copies["rust"],
             True),
            ("the joined copies", copies["python"], copies["rust"], False),
            ("no files", [], [], False),
            ("a missing file, --check", ["no-such-file.py"],
             ["no-such-file.py"], True)]
    for what, pfiles, rfiles, check in runs:
        ps, pe = run_tool(python, pfiles, check)
        rs, re_ = run_tool([rust], rfiles, check)
        pe = pe.replace(os.path.join(tmp, "python"), "DIR")
        re_ = re_.replace(os.path.join(tmp, "rust"), "DIR")
        if ps != rs:
            failed.append(f"pyalign on {what}: exit status {ps} in Python, "
                          f"{rs} in Rust")
        elif pe != re_ and "Traceback" not in pe:
            failed.append(f"pyalign on {what}: messages differ:\n{pe}---\n"
                          f"{re_}")
        print(f"format_check: pyalign on {what}: exit status {ps}, "
              f"{len(pe.splitlines())} lines of messages")
    for p, r in zip(copies["python"], copies["rust"]):
        if Path(p).read_text() != Path(r).read_text():
            failed.append(f"pyalign rewrote {Path(p).name} differently")
    return failed


def main() -> int:
    """Compares the Rust formatters with the Python on every case.

    Returns:
        0 if they agree on all of them, 1 otherwise.
    """
    args = sys.argv[1:]
    if len(args) != 2:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    tool, rust_pyalign = (os.path.abspath(a) for a in args)
    tmp = tempfile.mkdtemp(prefix="format_check.")
    try:
        capture_generators(tmp)
        print(f"format_check: {len(REC.cases)} cases from the generators")
        files = python_files()
        capture_align(files)
        capture_textwrap_edges()
        print(f"format_check: {len(REC.cases)} cases in all")
        failed = compare(tool, tmp) + REC.unported
        failed += compare_programs(rust_pyalign, files, tmp)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    if failed:
        for f in failed:
            print(f"format_check: differs: {f}", file=sys.stderr)
        print(f"format_check: {len(failed)} differences", file=sys.stderr)
        return 1
    print(f"format_check: the Python and Rust agree on {len(REC.cases)} cases "
          "and on the pyalign programs")
    return 0


if __name__ == "__main__":
    sys.exit(main())

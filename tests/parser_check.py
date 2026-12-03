"""Compare the Rust parser's command line with the Python's.

The parser is being ported to Rust (see docs/rust-migration-design.rst).
For each mission the tests compile, this runs ``python3 -m tcs_xtce`` and
the Rust ``tcs-xtce`` in each mode, and fails at the first mode where
their exit status, standard output, standard error or the file they write
differ by a byte.

The modes are those of MODES: ``--lang rust`` with ``--dynamic-allocations
true`` and ``false`` and with ``--skip-unsupported``, ``--size-report``,
``--dump-types``, ``--dump-containers``, ``--dump-commands``,
``--dump-model``, ``--lang python``, and ``--lang c`` and ``--lang c++``.
The languages whose generators are not ported yet are in UNPORTED; when
one is, its modes move to MODES.

With ``--before-layout``, the code the two write is compared before it is
laid out (before rustfmt, or wrapping) instead: the Python generator's
text, called directly, against the Rust one's, which the ``emit_raw``
example writes; their exit statuses and messages are compared as before.
``--placeholder-layout`` does the same while tcs-xtce-format is still the
placeholders that return their input, and makes the Python's
``textwrap.wrap`` do as its placeholder does, so that the generators'
own text can be compared.

Command lines that are wrong, or that ask for help, are compared too
(COMMAND_LINES).

The missions are model_check's: the demo mission, the examples and the
schema-coverage samples; with ``--external``, the public documents ``make
samples-check`` downloads too. ``--keep-going`` compares every mission
and mode, rather than stopping at the first difference.

Usage: python3 -I tests/parser_check.py TCS_XTCE EMIT_RAW [--external]
       [--before-layout | --placeholder-layout] [--keep-going]
"""

from __future__ import annotations

import concurrent.futures
import difflib
import os
import subprocess
import sys
import tempfile
import textwrap
from pathlib import Path

TOP = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOP / "python"))
sys.path.insert(0, str(TOP / "tests"))

import tcs_xtce  # noqa: E402
from model_check import MISSIONS, external  # noqa: E402
from tcs_xtce.compiler import emit_c, emit_python, emit_rust  # noqa: E402
from tcs_xtce.compiler import resolve as resolve_mod  # noqa: E402
from tcs_xtce.compiler.compile import compile_documents  # noqa: E402
from tcs_xtce.compiler.model import Cycle, Unsupported  # noqa: E402

# Each mode: its name, the options it gives, and for one that writes code
# the language, then whether it may allocate; OUTPUT is a file for code
# and standard output otherwise.
MODES = [("rust", ["--lang", "rust"], ("rust", True)),
         ("rust without allocation",
          ["--lang", "rust", "--dynamic-allocations", "false"],
          ("rust", False)),
         ("rust skipping", ["--lang", "rust", "--skip-unsupported"],
          ("rust", True)), ("size report", ["--size-report"], None),
         ("dump types", ["--dump-types"], None),
         ("dump containers", ["--dump-containers"], None),
         ("dump commands", ["--dump-commands"], None),
         ("dump model", ["--dump-model"], None),
         ("python", ["--lang", "python"], ("python", True)),
         ("c", ["--lang", "c"], ("c", True)),
         ("c++", ["--lang", "c++"], ("c++", True))]

# Command lines whose usage errors, messages and exit statuses are
# compared too, each with its name; DEMO stands for the demo mission.
COMMAND_LINES = [
    ("no arguments", []), ("no OUTPUT", ["DEMO"]), ("no --lang", ["DEMO", "-"]),
    ("a bad language", ["DEMO", "-", "--lang", "x"]),
    ("a bad allocation", ["DEMO", "-", "--dyn", "no", "--lang", "rust"]),
    ("a bad dialect", ["DEMO", "-", "--lang", "rust", "--dialect", "x"]),
    ("unknown options", ["DEMO", "-", "--bogus", "-x", "--lang", "rust"]),
    ("an ambiguous option", ["DEMO", "-", "--dump"]),
    ("a missing value", ["DEMO", "-", "--lang"]),
    ("an XTCE OUTPUT", ["DEMO", "out.xml", "--lang", "rust"]),
    ("two reports", ["DEMO", "--size-report", "--dump-model"]),
    ("a report with --lang", ["DEMO", "--dump-model", "--lang", "c"]),
    ("a report with --prefix", ["DEMO", "--size-report", "--prefix", "p"]),
    ("--prefix for Rust", ["DEMO", "-", "--prefix", "p", "--lang", "rust"]),
    ("Python without allocation",
     ["DEMO", "-", "--dynamic-allocations", "false", "--lang", "python"]),
    ("a bad resolution", ["DEMO", "-", "--resolve-open=x", "--lang", "rust"]),
    ("an unknown issue",
     ["DEMO", "-", "--resolve-open", "x:y", "--lang", "rust"]),
    ("an unknown resolution",
     ["DEMO", "-", "--resolve-open", "overlap:y", "--lang", "rust"]),
    ("no such INPUT", ["no-such.xtce", "-", "--lang", "rust"]),
    ("fatal warnings",
     ["DEMO", "out/code", "--lang", "rust", "--fatal-warnings"]),
    ("help", ["-h"]), ("abbreviated help", ["DEMO", "--he"]),
    ("a report to a file", ["DEMO", "out/code", "--siz"]),
    ("the model after --", ["DEMO", "--dump-model", "--", "-"])]

# The modes of the generators not ported yet, which move to MODES as they
# are.
UNPORTED = []


def placeholder_wrap(text: str, width: int = 70, initial_indent: str = "",
                     subsequent_indent: str = "", **kwargs) -> list[str]:
    """Does what tcs-xtce-format's placeholder ``textwrap::wrap`` does.

    Args:
        text:              The text.
        width:             The widest a line may be, ignored.
        initial_indent:    What the first line starts with.
        subsequent_indent: What other lines start with, ignored.
        **kwargs:          textwrap.wrap's other options, ignored.

    Returns:
        One line: the text after the first line's indent.
    """
    del width, subsequent_indent, kwargs
    return [initial_indent + text]


def run(args: list[str], cwd: Path) -> tuple[int, bytes, bytes, bytes | None]:
    """Runs a command line, in a directory of its own.

    Args:
        args: The command and its arguments.
        cwd:  The directory, where OUTPUT ``out/code`` is written.

    Returns:
        The exit status, standard output, standard error and the file
        written, or None if none was.
    """
    env = dict(os.environ, COLUMNS="80", PYTHONPATH=str(TOP / "python"))
    r = subprocess.run(args, cwd=cwd, capture_output=True, env=env)
    out = cwd / "out" / "code"
    return (r.returncode, r.stdout, r.stderr,
            out.read_bytes() if out.exists() else None)


def python_raw(docs: list[str], dialect: str | None, options: list[str],
               code: tuple) -> str | None:
    """Writes a mission's code with the Python generator, before layout.

    Args:
        docs:    The documents, relative to the top of the repository.
        dialect: The dialect to read them in, or None.
        options: The mode's options.
        code:    The language, and whether the code may allocate.

    Returns:
        The code, or None if the mission doesn't compile.
    """
    try:
        roots = [tcs_xtce.Document.from_file(str(TOP / d)).root for d in docs]
        mission = compile_documents(roots, "--skip-unsupported" in options,
                                    dialect, resolve_mod.parse([]))
    except (OSError, tcs_xtce.XtceError, Cycle, Unsupported):
        return None
    source = ", ".join(Path(d).name for d in docs)
    lang, alloc = code
    if lang == "rust":
        return emit_rust.emit(mission, source, alloc)
    if lang == "python":
        return emit_python.emit(mission, source)
    return emit_c.emit(mission, source, None)


def rust_raw(tool: str, docs: list[str], dialect: str | None,
             options: list[str], code: tuple) -> str | None:
    """Writes a mission's code with the Rust generator, before layout.

    Args:
        tool:    The ``emit_raw`` example.
        docs:    The documents, relative to the top of the repository.
        dialect: The dialect to read them in, or None.
        options: The mode's options.
        code:    The language, and whether the code may allocate.

    Returns:
        The code, or None if the mission doesn't compile.
    """
    lang, alloc = code
    args = [tool, f"--lang={lang}"]
    args += [] if alloc else ["--dynamic-allocations=false"]
    args += ["--skip-unsupported"] if "--skip-unsupported" in options else []
    args += [f"--dialect={dialect}"] if dialect else []
    r = subprocess.run(args + [str(TOP / d) for d in docs], capture_output=True,
                       text=True)
    return r.stdout if r.returncode == 0 else None


def compare(name: str, what: str, py, rs) -> list[str]:
    """Compares one thing both parsers gave.

    Args:
        name: The mission and mode, for the message.
        what: What it is, such as ``standard error``.
        py:   What the Python gave.
        rs:   What the Rust gave.

    Returns:
        Nothing if they are the same, else the message and the start of a
        unified diff.
    """
    if py == rs:
        return []

    def lines(x) -> list[str]:
        """Splits what a parser gave into lines for the diff.

        Args:
            x: Bytes, text, a number or None.

        Returns:
            Its lines.
        """
        if x is None:
            return ["(nothing)\n"]
        if isinstance(x, bytes):
            x = x.decode(errors="replace")
        return str(x).splitlines(True) or ["(empty)\n"]

    diff = difflib.unified_diff(lines(py), lines(rs), "python", "rust", n=2)
    return [f"parser_check: {name}: the {what} differ\n"] + list(diff)[:40]


def job_name(job: tuple) -> str:
    """Names a mission and mode, for messages.

    Args:
        job: The mission's documents and dialect, and the mode.

    Returns:
        The documents, the dialect if any, and the mode's name.
    """
    (docs, dialect), (mode, _, _) = job
    if docs is None:
        return f"the command line: {mode}"
    return " ".join(docs) + (f" ({dialect})" if dialect else "") + f": {mode}"


def check(job: tuple, tool: str, raw: bool) -> tuple[list[str], bool]:
    """Runs both parsers in one mode on one mission, and compares them.

    Args:
        job:  The mission's documents and dialect, and the mode.
        tool: The Rust ``tcs-xtce``.
        raw:  Whether code is compared before layout, so that only whether
              each wrote it is compared here.

    Returns:
        Nothing if they agree, else what differs; and whether they wrote
        a file.
    """
    (docs, dialect), (_, options, code) = job
    name = job_name(job)
    if docs is None:
        # A whole command line.
        demo = str(TOP / "tests" / "mission" / "demo.xtce")
        args = [demo if a == "DEMO" else a for a in options]
    else:
        args = [str(TOP / d) for d in docs] + ["out/code" if code else "-"]
        args += options + (["--dialect", dialect] if dialect else [])
    with tempfile.TemporaryDirectory() as d:
        (Path(d) / "py").mkdir()
        (Path(d) / "rs").mkdir()
        py = run([sys.executable, "-m", "tcs_xtce"] + args, Path(d) / "py")
        rs = run([tool] + args, Path(d) / "rs")
    out = []
    for i, what in enumerate(("exit statuses", "standard outputs",
                              "standard errors")):
        out += compare(name, what, py[i], rs[i])
    if code is not None and raw:
        out += compare(name, "files written", py[3] is None, rs[3] is None)
    else:
        out += compare(name, "files written", py[3], rs[3])
    return out, py[3] is not None


def check_raw(job: tuple, tool: str) -> list[str]:
    """Compares the code both generators write for a mission, before
    layout.

    Args:
        job:  The mission's documents and dialect, and the mode.
        tool: The ``emit_raw`` example.

    Returns:
        Nothing if they agree, else what differs.
    """
    (docs, dialect), (_, options, code) = job
    return compare(job_name(job), "code before layout",
                   python_raw(docs, dialect, options, code),
                   rust_raw(tool, docs, dialect, options, code))


def main() -> int:
    """Compares the two parsers on every mission, mode by mode.

    Returns:
        0 if they agree on all of them, 1 otherwise, 2 for bad arguments.
    """
    args = sys.argv[1:]
    paths = [a for a in args if not a.startswith("--")]
    if len(paths) != 2:
        print(__doc__.strip().split("Usage: ", 1)[1], file=sys.stderr)
        return 2
    tools = tuple(str(Path(p).resolve()) for p in paths)
    placeholder = "--placeholder-layout" in args
    raw = placeholder or "--before-layout" in args
    if placeholder:
        textwrap.wrap = placeholder_wrap
    missions = [(m, None) for m in MISSIONS]
    if "--external" in args:
        missions += external()
    jobs = [((None, None), (name, line, None)) for name, line in COMMAND_LINES]
    jobs += [(m, mode) for m in missions for mode in MODES]
    failed = []
    with concurrent.futures.ThreadPoolExecutor(os.cpu_count()) as pool:
        results = pool.map(lambda j: check(j, tools[0], raw), jobs)
        for job, (result, wrote) in zip(jobs, results):
            # The Python generators run in this thread, one at a time:
            # they keep the mission's rounding in a global.
            if raw and wrote and not result and job[1][2] is not None:
                result = check_raw(job, tools[1])
            if not result:
                continue
            failed.append(job)
            sys.stderr.writelines(result)
            if "--keep-going" not in args:
                pool.shutdown(cancel_futures=True)
                break
    if failed:
        print(f"parser_check: {len(failed)} of {len(jobs)} runs differ",
              file=sys.stderr)
        return 1
    modes = ", ".join(m for m, _, _ in MODES)
    print("parser_check: the Python and Rust parsers agree on "
          f"{len(COMMAND_LINES)} command lines and on {len(missions)} missions "
          f"in each mode ({modes})" + (", before layout" if raw else ""))
    return 0


if __name__ == "__main__":
    sys.exit(main())

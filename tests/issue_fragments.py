"""Formats, or checks the format of, the files of the open points.

Each open point of XTCE that ``--resolve-open`` names has a file
``<tag>.rs`` in rust/tcsxtce-parse/src/issues/, and may have
``<tag>.not-implemented.rs`` and ``<tag>.not-built.rs`` (the directory's
README says what each holds), which rust/tcsxtce-parse/build.rs
includes, each as one element of a list. rustfmt doesn't see them, as
no module declares them, so this does what ``cargo fmt`` would do: it
puts each file's text in a list, as an element, indented and followed
by a comma, formats that with rustfmt and the crate's settings
(rust/rustfmt.toml), and takes the element back out. A file is
formatted where that gives back the text it holds.

With ``--check``, it prints the name of each file that isn't formatted
and exits 1 if there is one; with ``--fix``, it writes each such file
formatted. Either refuses a file that holds more than one expression,
which rustfmt would lay out as elements of their own; that the text is
an expression at all is the compiler's to check, where build.rs
includes it.

Run as ``python3 -I tests/issue_fragments.py --check|--fix [DIR]`` from
the top of a checkout, DIR being the directory of the files (by default,
the checkout's); ``make fmt-check`` and ``make fmt`` run it.
"""

import subprocess
import sys
from pathlib import Path

# The directory of the files, relative to the top of the checkout.
ISSUES_DIR = "rust/tcsxtce-parse/src/issues"

# The settings rustfmt formats the crate's code with, relative to the
# top of the checkout.
RUSTFMT_TOML = "rust/rustfmt.toml"

# The width of one level of indentation, which each file's text has in
# the list rustfmt formats it in.
INDENT = "    "

# The lines before and after an element: a list of the type the element
# has nowhere matters, as rustfmt reads but doesn't check types. The
# comment at the end keeps rustfmt from putting a short element on one
# line with the brackets, as it lays out a list of one element; the
# lists build.rs writes hold many.
HEAD = "const _: &[()] = &[\n"
TAIL = INDENT + "// The end of the list.\n];\n"


def wrap(text):
    """Puts a file's text in a list, as one element.

    Args:
        text: The file's text.

    Returns:
        The Rust of the list.
    """
    lines = text.rstrip("\n").split("\n")
    body = "".join(INDENT + line + "\n" if line else "\n" for line in lines)
    return HEAD + body.rstrip("\n") + ",\n" + TAIL


def unwrap(rust):
    """Takes the element back out of a list that wrap() made.

    Args:
        rust: The Rust of the list, after rustfmt.

    Returns:
        The element's text, unindented, without the comma, ending in a
        newline; None if the list isn't one element as wrap() made it.
    """
    if not rust.startswith(HEAD) or not rust.endswith(",\n" + TAIL):
        return None
    lines = rust[len(HEAD):-len(",\n" + TAIL)].split("\n")
    if any(line and not line.startswith(INDENT) for line in lines):
        return None
    # A line of the element's own level, other than a comment, that ends
    # in a comma before the last line ends an element of its own.
    for line in lines[:-1]:
        own = line[len(INDENT):]
        if (own and not own[0].isspace() and not own.startswith("//")
                and own.endswith(",")):
            return None
    return "".join(line[len(INDENT):] + "\n" for line in lines)


def formatted(text, config):
    """Formats a file's text as rustfmt would in the list.

    Args:
        text:   The file's text.
        config: rustfmt's settings file.

    Returns:
        The formatted text, and None; or None, and what rustfmt or
        unwrap() found wrong.
    """
    run = subprocess.run(
        ["rustfmt", "--edition", "2021", "--config-path", str(config), "--emit",
         "stdout", "--quiet"], input=wrap(text), capture_output=True, text=True,
        check=False)
    if run.returncode != 0:
        return None, run.stderr.strip()
    out = unwrap(run.stdout)
    if out is None:
        return None, ("rustfmt made more than one element of it: keep one "
                      "expression, with no comma after it")
    return out, None


def files(directory):
    """Lists the files of the open points.

    Args:
        directory: Their directory.

    Returns:
        Each file's path, in the order of their names.
    """
    return sorted(p for p in directory.iterdir() if p.suffix == ".rs")


def main():
    """Checks or formats the files, as the command line says."""
    args = sys.argv[1:]
    if not args or args[0] not in ("--check", "--fix") or len(args) > 2:
        print("usage: python3 -I tests/issue_fragments.py --check|--fix [DIR]",
              file=sys.stderr)
        sys.exit(2)
    top = Path(__file__).resolve().parents[1]
    directory = Path(args[1]) if len(args) > 1 else top / ISSUES_DIR
    config = top / RUSTFMT_TOML
    failures = 0
    for path in files(directory):
        text = path.read_text(encoding="utf-8")
        out, why = formatted(text, config)
        if why is not None:
            print(f"{path}: rustfmt can't format it as an element of a list, "
                  f"as build.rs includes it: {why}", file=sys.stderr)
            failures += 1
        elif out != text and args[0] == "--fix":
            path.write_text(out, encoding="utf-8")
        elif out != text:
            print(f"{path}: not formatted as rustfmt formats it in the list: "
                  "run make fmt", file=sys.stderr)
            failures += 1
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

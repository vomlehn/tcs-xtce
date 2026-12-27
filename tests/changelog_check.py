"""Refuses a change to a public API that CHANGELOG.md doesn't record.

A branch's public API is compared with that of the commit it branched
from, the merge base of HEAD and BASE (``origin/main`` unless the
environment's CHANGELOG_BASE names another ref). Where any of these
differs and the ``## [Unreleased]`` section of CHANGELOG.md is the same
as the merge base's, the check fails, saying what changed and to add a
line under Unreleased:

1. Rust: the public items of the crates published on crates.io,
   tcsxtce, tcsxtce-parse, tcs-xtce-format and tcs-xtce, with their
   default features, as cargo-public-api lists them. They are listed
   only where something under rust/ changed, and then need a nightly
   toolchain (cargo-public-api reads rustdoc's JSON, which only nightly
   writes) and cargo-public-api itself; the merge base is checked out
   into a worktree of its own, under the build's target directory, for
   its list.
2. C and C++: the declarations of cpp/include/tcsxtce.h, its comments
   and the spacing within a line left out.
3. Python: the public names of the tcsxtce_parse and tcsxtce packages
   (each module whose name has no leading underscore, its functions and
   classes with their parameters, its classes' methods, and its
   assignments), read from the sources with ast.

The working tree is compared, not HEAD alone, so a change not yet
committed counts. A change to the Unreleased section, of any kind, lets
every API change pass: the check can't tell which line is about which
change, and a reviewer reads the lines.

Before the API is compared, CHANGELOG.md's own form is checked, since
git merges it with its union driver (.gitattributes: ``merge=union``),
which keeps both sides' lines with no conflict and can so leave two
copies of what both sides added. The check refuses, naming the lines:

1. a section heading (``### Added`` and the like) twice within one
   release section, Unreleased or a version;
2. a list entry twice word for word anywhere in the change log; an
   entry is a line starting ``- `` in the first column with the lines
   that continue it, and spacing and line breaks don't count.

Run as ``python3 -I tests/changelog_check.py`` from the top of a
checkout (``make changelog-check``); it exits 0 when the check passes,
1 when it fails, and 2 when it can't be run, saying why.

The tools: cargo-public-api (MIT, https://github.com/cargo-public-api/
cargo-public-api), which bin/install-tools installs.
"""

import ast
import difflib
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

# The crates on crates.io whose public items are the Rust API.
CRATES = ("tcsxtce", "tcsxtce-parse", "tcs-xtce-format", "tcs-xtce")
# The header that is the C and C++ API.
C_HEADER = "cpp/include/tcsxtce.h"
# The Python packages whose public names are the Python API.
PY_PACKAGES = ("python/tcsxtce_parse", "python/tcsxtce")
# The file generated from the XTCE schema that tcsxtce-parse needs
# before it builds, made by the Makefile.
GENERATED = "rust/tcsxtce-parse/src/generated.rs"
# How many changed lines of each API a failure shows.
SHOWN = 20


def git(*args: str, cwd: Path | None = None) -> str:
    """Runs git and gives what it printed.

    Args:
        args: git's arguments.
        cwd:  the directory to run it in; the current one if None.

    Returns:
        Its standard output, stripped of white space at the ends.

    Raises:
        subprocess.CalledProcessError: git failed.
    """
    return subprocess.run(["git", *args], cwd=cwd, check=True,
                          capture_output=True, text=True).stdout.strip()


def unreleased(text: str) -> str:
    """Finds the Unreleased section of a change log.

    Args:
        text: the change log, in Keep a Changelog's form.

    Returns:
        The section from its ``## [Unreleased]`` heading up to the next
        ``## [`` heading, or "" where there is none.
    """
    m = re.search(r"^## \[Unreleased\][^\n]*\n(.*?)(?=^## \[|\Z)", text,
                  re.M | re.S)
    return m.group(1).strip() if m else ""


def duplicates(text: str) -> list[str]:
    """Finds what a union merge of a change log can leave twice.

    Args:
        text: the change log, in Keep a Changelog's form.

    Returns:
        A message for each section heading (a ``### `` line) that
        appears a second time within one release section (from a
        ``## `` heading to the next), and for each list entry (a ``- ``
        line in the first column with its indented continuation lines)
        whose words appear in an earlier entry exactly; each names both
        line numbers and says how to fix it. Empty where there is none.
    """
    found = []
    release = "the text before the first release section"
    headings: dict[str, int] = {}
    entries: dict[str, int] = {}
    entry: list[str] = []
    start = 0

    def end_entry() -> None:
        """Ends the entry being read, recording it or reporting it twice.

        An entry ends at a blank line, a heading, or the next entry.
        """
        if not entry:
            return
        words = " ".join(" ".join(entry).split())
        if words in entries:
            found.append(f"CHANGELOG.md line {start}: this list entry is "
                         f"the same, word for word, as the one at line "
                         f"{entries[words]}; a merge kept both. Delete one "
                         f"of them.")
        else:
            entries[words] = start
        entry.clear()

    for n, line in enumerate(text.split("\n"), 1):
        if line.startswith("## "):
            end_entry()
            release = line[3:].strip()
            headings = {}
        elif line.startswith("### "):
            end_entry()
            name = line[4:].strip()
            if name in headings:
                found.append(f"CHANGELOG.md line {n}: the heading \"{line}\" "
                             f"is in release section \"{release}\" twice, "
                             f"here and at line {headings[name]}; a merge "
                             f"kept both. Move the entries under this one "
                             f"to the first and delete this heading.")
            else:
                headings[name] = n
        elif line.startswith("- "):
            end_entry()
            entry.append(line[2:])
            start = n
        elif entry and line[:1] in (" ", "\t") and line.strip():
            entry.append(line)
        else:
            end_entry()
    end_entry()
    return found


def c_declarations(text: str) -> list[str]:
    """Gives a C header's lines without its comments.

    Args:
        text: the header.

    Returns:
        Each non-empty line, with comments removed and runs of white
        space made one space, so that only declarations are compared.
    """
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    text = re.sub(r"//[^\n]*", "", text)
    lines = (" ".join(line.split()) for line in text.split("\n"))
    return [line for line in lines if line]


def signature(fn: ast.FunctionDef | ast.AsyncFunctionDef) -> str:
    """Writes a function's name and parameters.

    Args:
        fn: the function, as ast reads it.

    Returns:
        ``name(params) -> annotation``, as ast.unparse writes them.
    """
    ret = f" -> {ast.unparse(fn.returns)}" if fn.returns else ""
    return f"{fn.name}({ast.unparse(fn.args)}){ret}"


def py_names(source: str, module: str) -> list[str]:
    """Lists a Python module's public names.

    Args:
        source: the module's source.
        module: its dotted name, which starts each line.

    Returns:
        A line for each public function (with its parameters), class,
        public method of a class and assigned name, sorted; names
        starting with an underscore are left out, except ``__init__``
        and the like, which are part of a class's interface.
    """
    def public(name: str) -> bool:
        return (not name.startswith("_")
                or (name.startswith("__") and name.endswith("__")))

    out = []
    for node in ast.parse(source).body:
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            if public(node.name) and not node.name.startswith("__"):
                out.append(f"{module}.{signature(node)}")
        elif isinstance(node, ast.ClassDef):
            if node.name.startswith("_"):
                continue
            bases = ", ".join(ast.unparse(b) for b in node.bases)
            out.append(f"{module}.class {node.name}({bases})")
            for item in node.body:
                if isinstance(item, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    if public(item.name):
                        out.append(f"{module}.{node.name}.{signature(item)}")
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            targets = (node.targets if isinstance(node, ast.Assign)
                       else [node.target])
            for t in targets:
                if isinstance(t, ast.Name) and public(t.id):
                    out.append(f"{module}.{t.id}")
        elif isinstance(node, ast.ImportFrom) and node.level > 0:
            # A name a package's __init__ takes from its own modules is
            # part of its interface.
            for alias in node.names:
                name = alias.asname or alias.name
                if public(name):
                    out.append(f"{module}.{name} (from "
                               f"{'.' * node.level}{node.module or ''})")
    return sorted(out)


def py_api(read, files: list[str]) -> list[str]:
    """Lists the public names of the Python packages.

    Args:
        read:  a function from a path, relative to the top of the
               checkout, to the file's text, or None where it is missing.
        files: the paths of the Python files of the packages.

    Returns:
        The public names of every public module, sorted.
    """
    out = []
    for path in sorted(files):
        p = Path(path)
        private = (p.name.startswith("_")
                   and p.name not in ("__init__.py", "__init__.pyi"))
        if p.suffix not in (".py", ".pyi") or private:
            continue
        text = read(path)
        if text is None:
            continue
        module = ".".join(p.relative_to("python").with_suffix("").parts)
        module = module.removesuffix(".__init__")
        out.extend(py_names(text, module))
    return out


def changes(old: list[str], new: list[str]) -> list[str]:
    """Gives the lines that differ between two lists.

    Args:
        old: the merge base's lines.
        new: the working tree's lines.

    Returns:
        Each line removed, marked ``-``, and each added, marked ``+``.
    """
    return [d for d in difflib.unified_diff(old, new, lineterm="", n=0)
            if d[:1] in "+-" and not d.startswith(("+++", "---"))]


def rust_api(top: Path, target: Path) -> dict[str, list[str]]:
    """Lists the public items of the published crates in a checkout.

    Args:
        top:    the checkout.
        target: the cargo target directory to build in.

    Returns:
        Each crate's public items, as cargo-public-api's simplified
        list gives them.

    Raises:
        RuntimeError: the generated source or a list couldn't be made;
            its text says why.
    """
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    make = subprocess.run(["make", "-s", GENERATED], cwd=top, env=env,
                          capture_output=True, text=True)
    if make.returncode != 0:
        raise RuntimeError(f"make {GENERATED} failed in {top}:\n"
                           f"{make.stderr}")
    out = {}
    for crate in CRATES:
        run = subprocess.run(
            ["cargo", "+nightly", "public-api", "--manifest-path",
             str(top / "rust/Cargo.toml"), "-p", crate, "--simplified"],
            env=env, capture_output=True, text=True)
        if run.returncode != 0:
            raise RuntimeError(f"cargo public-api -p {crate} failed in "
                               f"{top}:\n{run.stderr[-3000:]}")
        out[crate] = run.stdout.splitlines()
    return out


def tools_missing() -> str | None:
    """Says what the Rust list needs that isn't installed.

    Returns:
        How to install what is missing, or None where nothing is.
    """
    missing = []
    if (subprocess.run(["rustup", "run", "nightly", "rustc", "--version"],
                       capture_output=True).returncode != 0):
        missing.append("a nightly Rust toolchain: rustup toolchain install "
                       "nightly --profile minimal")
    if shutil.which("cargo-public-api") is None:
        missing.append("cargo-public-api: cargo install --locked "
                       "cargo-public-api (or bin/install-tools)")
    if not missing:
        return None
    return ("changelog-check: the Rust code changed, and listing its public "
            "items needs\n  " + "\n  ".join(missing))


def base_rust_api(top: Path, base: str, target: Path) -> dict[str, list[str]]:
    """Lists the merge base's public Rust items, in a worktree of its own.

    Args:
        top:    the checkout.
        base:   the merge base's commit.
        target: the cargo target directory to build the base in.

    Returns:
        Each crate's public items at the merge base.
    """
    tree = target / "changelog-base-tree"
    if tree.exists():
        git("worktree", "remove", "--force", str(tree), cwd=top)
    git("worktree", "add", "--detach", str(tree), base, cwd=top)
    try:
        # The references the generated source is made from are fetched,
        # not committed: the base uses the working tree's.
        for f in (top / "references").iterdir():
            dest = tree / "references" / f.name
            if not dest.exists():
                dest.symlink_to(f.resolve())
        return rust_api(tree, target)
    finally:
        git("worktree", "remove", "--force", str(tree), cwd=top)


def main() -> int:
    """Runs the check.

    Returns:
        0 if it passes, 1 if the change log holds a heading or an entry
        twice or an API changed with no line in it, 2 if it couldn't be
        run.
    """
    top = Path(git("rev-parse", "--show-toplevel"))
    ref = os.environ.get("CHANGELOG_BASE", "origin/main")
    try:
        base = git("merge-base", "HEAD", ref, cwd=top)
    except subprocess.CalledProcessError as e:
        print(f"changelog-check: no merge base of HEAD and {ref}: "
              f"{e.stderr.strip()}\nFetch it (git fetch origin main), or name "
              "another with CHANGELOG_BASE=REF.", file=sys.stderr)
        return 2

    def old(path: str) -> str | None:
        r = subprocess.run(["git", "show", f"{base}:{path}"], cwd=top,
                           capture_output=True, text=True)
        return r.stdout if r.returncode == 0 else None

    def new(path: str) -> str | None:
        p = top / path
        return p.read_text(encoding="utf-8") if p.is_file() else None

    twice = duplicates(new("CHANGELOG.md") or "")
    if twice:
        print("changelog-check: CHANGELOG.md holds something twice, as a "
              "union merge (.gitattributes) can leave it:", file=sys.stderr)
        for message in twice:
            print(f"  {message}", file=sys.stderr)
        return 1

    if (unreleased(old("CHANGELOG.md") or "") != unreleased(new("CHANGELOG.md")
                                                            or "")):
        print("changelog-check: CHANGELOG.md's Unreleased section changed; the "
              "API is not compared")
        return 0

    found = {}
    c = changes(c_declarations(old(C_HEADER) or ""),
                c_declarations(new(C_HEADER) or ""))
    if c:
        found[f"the C and C++ header {C_HEADER}"] = c

    py_files = set(git("ls-tree", "-r", "--name-only", base, "--", *PY_PACKAGES,
                       cwd=top).split())
    py_files_new = set(git("ls-files", "--", *PY_PACKAGES, cwd=top).split())
    c = changes(py_api(old, list(py_files)), py_api(new, list(py_files_new)))
    if c:
        found["the Python packages tcsxtce_parse and tcsxtce"] = c

    rust_changed = (subprocess.run(["git", "diff", "--quiet", base, "--",
                                    "rust/"], cwd=top).returncode != 0)
    if rust_changed:
        why = tools_missing()
        if why:
            print(why, file=sys.stderr)
            return 2
        target = Path(
            os.environ.get("CARGO_TARGET_DIR", top / "rust/target")).resolve()
        try:
            now = rust_api(top, target)
            before = base_rust_api(top, base, target / "changelog-base")
        except RuntimeError as e:
            print(f"changelog-check: {e}", file=sys.stderr)
            return 2
        for crate in CRATES:
            c = changes(before.get(crate, []), now[crate])
            if c:
                found[f"the Rust crate {crate}"] = c

    if not found:
        print(f"changelog-check: no public API changed since {base[:10]} "
              f"({ref})")
        return 0
    print(f"changelog-check: the public API changed since {base[:10]} ({ref}), "
          "and CHANGELOG.md's Unreleased section did not:", file=sys.stderr)
    for what, lines in found.items():
        print(f"\n{what} ({len(lines)} lines differ):", file=sys.stderr)
        for line in lines[:SHOWN]:
            print(f"  {line}", file=sys.stderr)
        if len(lines) > SHOWN:
            print(f"  ... and {len(lines) - SHOWN} more", file=sys.stderr)
    print("\nAdd a line under Unreleased in CHANGELOG.md saying what changed "
          "and what a user must do about it (CONTRIBUTING.md, \"Add a line to "
          "the change log\").", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())

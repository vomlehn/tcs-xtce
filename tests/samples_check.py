"""Check tcs-xtce against public XTCE documents.

``make samples-check`` downloads the documents listed in
tests/external/sources.txt into tests/external/files/ and runs this script,
which for each document checks that

1. the XTCE binding accepts it exactly when ``xmllint`` finds it valid
   against the XTCE 1.3 schema.  Like the binding, which doesn't check
   namespaces, this reads older XTCE namespaces, and a document without
   one, as 1.3.  The binding checks each document with libxml2, facets
   (patterns and ranges of values) included, so a document that breaks
   only facets is refused too; its summary still says when only facets
   are broken;
2. a document the binding accepts writes back to an equal document;
3. the parser, tcs-xtce, never crashes: its size report and the code it
   generates in each language are written, or it reports an unsupported
   construct;
4. the generated code compiles: the C header as C11 and as C++, the Rust
   module against the tcsxtce crate, and the Python module;
5. the Rust, C, C++ and Python runtimes give it the same XTCE digest;

Documents from Yamcs projects are compiled with some of Yamcs's
departures from XTCE, those compiled() lists, and otherwise as standard
XTCE: what they use of Yamcs's extensions to XTCE that those don't
cover (_yamcs_ignore, P/member references) is reported unsupported.
Where XTCE leaves a point open they are read as Yamcs reads it, so a
relative path is looked for from each enclosing
SpaceSystem too (--resolve-open path-scope:upward).  A document that a
mission in tests/external/missions.txt builds on others is compiled with
the documents listed before it there, which it refers to, rather than
alone.
Few of the documents are in XTCE 1.3's namespace, which the parser
requires by default; each is parsed with ``--match-implementation
element-namespace:yamcs``, which reads elements by their names alone, so
that the rest of the parser is checked on it.  The binding reads XTCE 1.3
alone and refuses an earlier namespace, so it is given each document with
an earlier XTCE namespace replaced by 1.3's, as the schema check is.
It also compiles the missions in tests/external/missions.txt, each split
across several of the documents, together as one, and checks 3 to 5 for
each (5 for the set's one digest).

It prints one summary per document and per mission, which must equal
tests/external/expected.txt.  ``--update`` rewrites expected.txt instead.

The documents are only parsed, never executed.

Usage: python3 -I tests/samples_check.py TCS_XTCE [--update]
       where TCS_XTCE is the parser, rust/target/release/tcs-xtce
"""

from __future__ import annotations

import functools
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

TOP = Path(__file__).resolve().parents[1]
EXTERNAL = TOP / "tests" / "external"
sys.path[:0] = [str(TOP / "python")]

import tcsxtce_parse  # noqa: E402
from tcsxtce_parse.digest import digest_file, digest_files  # noqa: E402

XSD = TOP / "references" / "SpaceSystem.xsd"
CATALOG = TOP / "references" / "catalog.xml"
NS13 = b"http://www.omg.org/spec/XTCE/20250214"
OLD_NS = re.compile(rb"https?://www\.omg\.org/(space/xtce|spec/XTCE/\d{8})"
                    rb"(/SpaceSystem\.xsd)?")
# The number of packets in a size report, from its summary.
PACKETS = re.compile(r"^(?:None of the|\d+ of) (\d+) packets", re.M)
# A construct the parser left out, in a size report.
SKIPPED = "not analysed (unsupported): "
# The digest tools of the other runtimes, which print one digest per file,
# or with --set, the digest of the set.
DIGEST_TOOLS = [TOP / "rust" / "target" / "release" / "examples"
                / "digest_tool", TOP / "cpp" / "build" / "digest_tool",
                TOP / "cpp" / "build" / "digest_tool_cxx"]


def sources() -> list[tuple[str, str]]:
    """The documents listed in sources.txt.

    Returns:
        The local name and SHA-256, in hex, of each.
    """
    out = []
    for line in (EXTERNAL / "sources.txt").read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            name, digest, _url = line.split()
            out.append((name, digest))
    return out


def missions() -> list[tuple[str, list[str]]]:
    """The missions listed in missions.txt.

    Returns:
        The name of each and the local names of its documents.
    """
    out = []
    for line in (EXTERNAL / "missions.txt").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        if line[0].isspace():
            out[-1][1].append(line.strip())
        else:
            out.append((line.strip().removesuffix(":"), []))
    return out


def binding_load(path: Path) -> "tcsxtce_parse.Document":
    """Loads a document with the binding, an earlier XTCE namespace read
    as XTCE 1.3's, since the binding reads 1.3 alone.

    Args:
        path: The document.

    Returns:
        The document the binding read.

    Raises:
        tcsxtce_parse.XtceError: The binding rejects the document.
    """
    return tcsxtce_parse.Document.from_bytes(
        OLD_NS.sub(NS13, path.read_bytes()))


def schema_verdict(path: Path) -> str:
    """Validates a document against the XTCE 1.3 schema with xmllint.

    Older XTCE namespaces, and a root without one, are read as 1.3, and
    the document's own schemaLocation is ignored.

    Args:
        path: The document.

    Returns:
        "valid", "invalid", or "facets" when only facets (patterns and
        ranges of values) are broken.
    """
    data = OLD_NS.sub(NS13, path.read_bytes())
    # A root without a namespace is read as XTCE 1.3, as the binding reads
    # it.
    if not re.search(rb"<(\w+:)?SpaceSystem\b[^>]*\sxmlns(:\w+)?=", data):
        data = re.sub(rb"<SpaceSystem\b", b'<SpaceSystem xmlns="' + NS13 + b'"',
                      data, count=1)
    # Validate against the local schema, not the one a document points at.
    data = re.sub(rb'\s+xsi:schemaLocation="[^"]*"', b"", data)
    with tempfile.NamedTemporaryFile(suffix=".xml") as t:
        t.write(data)
        t.flush()
        r = subprocess.run(
            ["xmllint", "--noout", "--nonet", "--schema", str(XSD), t.name],
            capture_output=True, text=True,
            env={**os.environ, "XML_CATALOG_FILES": str(CATALOG)})
    if r.returncode == 0:
        return "valid"
    errors = [x for x in r.stderr.splitlines() if "validity error" in x]
    if errors and all("[facet " in x for x in errors):
        return "facets"
    return "invalid"


def run(cmd: list[str]) -> str:
    """Runs a compiler of the generated code.

    Args:
        cmd: The command and its arguments.

    Returns:
        "" on success; otherwise its first line that mentions an error, or
        its first line of output, or its exit status if it printed nothing.
    """
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode == 0:
        return ""
    lines = ([x for x in (r.stderr + r.stdout).splitlines() if "error" in x]
             or (r.stderr + r.stdout).splitlines())
    return lines[0].strip() if lines else f"exit {r.returncode}"


@functools.cache
def analysis_args(compiler: str) -> tuple[str, ...]:
    """Gives the arguments that make a C or C++ compiler warn of everything
    in a generated header's functions, without linking.

    GCC warns of a value used uninitialized (-Wuninitialized) only from its
    optimizer, which -fsyntax-only never runs, and only in the functions it
    keeps, which leaves out every static inline function nothing calls: so
    GCC compiles at -O1, as the conformance suite does, keeping them.
    Clang gives these warnings while it parses, and has no
    -fkeep-inline-functions, so it checks the syntax alone.

    Args:
        compiler: The compiler's command.

    Returns:
        The arguments.
    """
    r = subprocess.run([compiler, "--version"], capture_output=True, text=True)
    if "Free Software Foundation" in r.stdout and "clang" not in r.stdout:
        return ("-O1", "-fkeep-inline-functions", "-c", "-o", os.devnull)
    return ("-fsyntax-only",)


@functools.cache
def runtime_externs() -> tuple[str, ...]:
    """Builds the packet runtime, the one crate generated Rust uses, and
    gives the rustc arguments that compile a module against it.

    Cargo keeps each crate it builds in a directory of its own, whose
    layout changes between its versions, so this asks cargo where it put
    the runtime and each crate the runtime depends on.

    Returns:
        ``--extern tcsxtce=`` the runtime's rlib, then ``-L dependency=``
        each directory holding a crate it depends on.

    Raises:
        subprocess.CalledProcessError: cargo couldn't build the runtime.
    """
    r = subprocess.run(
        [os.environ.get("CARGO", "cargo"), "build", "--release", "-p",
         "tcsxtce", "--message-format=json"], cwd=TOP / "rust",
        capture_output=True, text=True, check=True)
    runtime, dirs = None, []
    for line in r.stdout.splitlines():
        m = json.loads(line)
        if (m.get("reason") != "compiler-artifact"
                or "lib" not in m["target"]["kind"]):
            continue
        if m["target"]["name"] == "tcsxtce":
            runtime = next(f for f in m["filenames"] if f.endswith(".rlib"))
        for f in m["filenames"]:
            d = str(Path(f).parent)
            if d not in dirs:
                dirs.append(d)
    args = ["--extern", f"tcsxtce={runtime}"]
    for d in dirs:
        args += ["-L", f"dependency={d}"]
    return tuple(args)


class Unsupported(Exception):
    """What the parser says when it can't compile a mission."""


def parse(tcs_xtce_cmd: list[str], args: list[str]) -> str:
    """Runs the parser, tcs-xtce.

    Args:
        tcs_xtce_cmd: The parser and the arguments every run takes: the
                      documents and the options.
        args:         What this run adds: the file to write and what to
                      write.

    Returns:
        What it wrote to standard output.

    Raises:
        Unsupported: It failed; what it said is the exception's message,
                     without the program's name.
    """
    r = subprocess.run(tcs_xtce_cmd + args, capture_output=True, text=True)
    if r.returncode != 0:
        lines = [x for x in r.stderr.splitlines()
                 if not x.startswith("tcs-xtce: warning: ")]
        last = lines[-1].removeprefix("tcs-xtce: ").strip() if lines else ""
        raise Unsupported(last or f"exit {r.returncode}")
    return r.stdout


def build(tcs_xtce_cmd: list[str], stem: str, out: Path) -> list[str]:
    """Generates code in every language and compiles it: the C header as
    C11 and as C++20, the Rust module against the tcsxtce crate, and the
    Python module.

    Args:
        tcs_xtce_cmd: The parser and the arguments every run takes: the
                      documents and the options.
        stem:         The generated files' and modules' base name.
        out:          The directory to write the generated files in.

    Returns:
        A line for each failure; empty if everything compiles.
    """
    bad = []
    files = {}
    for lang, ext in (("c", "h"), ("rust", "rs"), ("python", "py")):
        files[lang] = out / f"{stem}.{ext}"
        try:
            parse(tcs_xtce_cmd,
                  [str(files[lang]), "--lang", lang, "--source-name", stem])
        except Unsupported as e:
            bad.append(f"{lang} not generated: {e}")
            files[lang] = None
    if files["c"]:
        for lang, compiler in (("c", "cc"), ("c++", "c++")):
            std = "-std=c11" if lang == "c" else "-std=c++20"
            cc = os.environ.get("CC" if lang == "c" else "CXX", compiler)
            cmd = [cc, std, "-Wall", "-Wextra", "-Werror"]
            cmd += list(analysis_args(cc))
            cmd += [f"-I{TOP / 'cpp' / 'include'}", "-x", lang, str(files["c"])]
            err = run(cmd)
            if err:
                bad.append(f"C header as {lang}: {err}")
    if files["rust"]:
        cmd = ["rustc", "--edition", "2021", "--crate-type", "lib",
               "--crate-name", "sample", "-D", "warnings"]
        cmd += list(runtime_externs())
        cmd += ["--emit", "metadata", "-o", str(out / f"lib{stem}.rmeta"),
                str(files["rust"])]
        err = run(cmd)
        if err:
            bad.append(f"Rust module: {err}")
    if files["python"]:
        try:
            compile(files["python"].read_text(), f"{stem}.py", "exec")
        except SyntaxError as e:
            bad.append(f"Python module: {e}")
    return bad


def digests(paths: list[Path]) -> dict:
    """Each document's digest line, from the Python runtime and the digest
    tools of the others.

    Args:
        paths: The documents.

    Returns:
        For each path, "digest" and the digest, or that the runtimes
        disagree about it.  Python's digest is "error" when it can't read
        the document.

    Raises:
        subprocess.CalledProcessError: A digest tool fails.
    """
    results = [subprocess.run([str(t)] + [str(p) for p in paths],
                              capture_output=True, text=True,
                              check=True).stdout.split() for t in DIGEST_TOOLS]
    out = {}
    for i, p in enumerate(paths):
        try:
            mine = digest_file(p)
        except (OSError, tcsxtce_parse.XtceError):
            mine = "error"
        others = {r[i] for r in results}
        out[p] = (f"digest {mine}" if others == {mine}
                  else f"DIGESTS DIFFER: Python {mine}, others "
                       f"{' '.join(sorted(others))}")
    return out


def set_digest(paths: list[Path]) -> str:
    """The digest line of a set of documents, as digests() gives one
    document's.

    Args:
        paths: The documents.

    Returns:
        "digest" and the set's digest, or that the runtimes disagree
        about it.

    Raises:
        subprocess.CalledProcessError: A digest tool fails.
    """
    try:
        mine = digest_files(paths)
    except (OSError, tcsxtce_parse.XtceError):
        mine = "error"
    others = {subprocess.run([str(t), "--set"] + [str(p) for p in paths],
                             capture_output=True, text=True,
                             check=True).stdout.strip() for t in DIGEST_TOOLS}
    return (f"digest {mine}" if others == {mine}
            else f"DIGESTS DIFFER: Python {mine}, others "
                 f"{' '.join(sorted(others))}")


def refers_to(text: str, root: str) -> bool:
    """Says whether a document's references name a root SpaceSystem.

    Args:
        text: The document's text.
        root: The root SpaceSystem's name.

    Returns:
        True if an attribute's value, such as a reference, is a path
        through it.
    """
    return re.search(rf'="(?:[^"]*/)?{re.escape(root)}/', text) is not None


def bases(name: str) -> list[str]:
    """The documents a document builds on: of those listed before it in
    the first mission that has it, the ones its references name, and the
    ones those name in turn.

    Args:
        name: The document's local name.

    Returns:
        Their local names, in the mission's order; none for a document in
        no mission.
    """
    files = EXTERNAL / "files"
    for _, docs in missions():
        if name not in docs:
            continue
        before = docs[:docs.index(name)]
        roots = {b: binding_load(files / b).root.name for b in before}
        need = [name]
        grew = True
        while grew:
            grew = False
            for b in before:
                if b not in need and any(refers_to((files / n).read_text(),
                                                   roots[b]) for n in need):
                    need.append(b)
                    grew = True
        return [b for b in before if b in need]
    return []


# Yamcs's readings of the points XTCE leaves open, as the manual lists
# them under "Documents written for other implementations", but
# spline-point-order:step-above, which expected.txt is recorded without.
YAMCS_READINGS = ["calibrated-rounding:half-up", "path-scope:upward",
                  "check-window-start:window-origin"]


def local(msg: str, paths: list[Path]) -> str:
    """Names documents in a message by their local names, as the summary
    does, leaving out the one document's name when there is one.

    Args:
        msg:   The message, whose places name documents by their paths.
        paths: The documents compiled.

    Returns:
        The message, the same wherever the documents were downloaded.
    """
    files = EXTERNAL / "files"
    msg = msg.replace(f"{files}/", "")
    if len(paths) == 1:
        # The summary is already the document's.
        msg = msg.removeprefix(f"{paths[0].relative_to(files)}: ")
    return msg


def compiled(tcs_xtce_bin: str, paths: list[Path], stem: str,
             out: Path) -> list[str]:
    """The summary lines of compiling documents together and building the
    code generated from them.

    Args:
        tcs_xtce_bin: The parser.
        paths:        The documents.
        stem:         The generated files' base name.
        out:          The directory to write the generated files in.

    Returns:
        The packet and unsupported counts, then each unsupported construct
        and each build failure; or only that it wasn't compiled.
    """
    # The documents are Yamcs's: it reads elements by their names alone,
    # has system parameters under /yamcs/, keeps the first verifier of
    # each stage it finds from the root of a command's inheritance down
    # (its code; its documentation says otherwise), puts an outside alarm
    # range's inclusive bounds in the normal range, refuses a
    # FixedValueEntry shorter than its size, lets a type redefine any
    # element of its base type's, extends a meta-command's base's
    # container whether or not its CommandContainer names it, reads a
    # calibrator's ThisParameterOperand as the raw value being
    # calibrated, and gives binary data of size -1 a meaning. These are
    # not all the departures the manual lists: the others change what
    # some of the documents give, and expected.txt records them read
    # without. Where XTCE leaves a point open, they are read as Yamcs
    # reads it, with the readings YAMCS_READINGS gives, and as tcs-xtce
    # read it by default before 1.0 where Yamcs has no reading.
    cmd = ([tcs_xtce_bin] + [str(p) for p in paths]
           + ["--skip-unsupported", "--match-implementation",
              "element-namespace:yamcs,system-parameters:yamcs,"
              "verifier-inheritance:yamcs,alarm-bounds:yamcs,"
              "fixed-value-short:yamcs,base-type-merge:yamcs,"
              "command-container-base:yamcs,calibrator-this:yamcs,"
              "negative-size:yamcs",
              "--resolve-open",
              ",".join(["all:tcsxtce-0", *YAMCS_READINGS])])
    try:
        text = parse(cmd, ["-", "--size-report"])
    except Unsupported as e:
        return [f"not compiled: {local(str(e), paths)}"]
    n = int(PACKETS.findall(text)[-1])
    skipped = [local(x.removeprefix(SKIPPED), paths) for x in text.splitlines()
               if x.startswith(SKIPPED)]
    lines = [f"{n} {'packet' if n == 1 else 'packets'}, {len(skipped)} not "
             "supported"]
    lines += [f"  unsupported: {m}" for m in skipped]
    if n:
        lines += [f"  FAILED: {x}" for x in build(cmd, stem, out)]
    return lines


def check_mission(tcs_xtce_bin: str, paths: list[Path], stem: str,
                  out: Path) -> list[str]:
    """The summary lines of one mission split across several documents.

    Args:
        tcs_xtce_bin: The parser.
        paths:        The mission's documents.
        stem:         The generated files' base name.
        out:          The directory to write the generated files in.

    Returns:
        The lines compiled() gives, or that the binding rejects a document.
    """
    for p in paths:
        try:
            binding_load(p)
        except tcsxtce_parse.XtceError:
            return [f"not compiled: the binding rejects {p.name}"]
    return compiled(tcs_xtce_bin, paths, stem, out)


def check(tcs_xtce_bin: str, path: Path, name: str, out: Path) -> list[str]:
    """The summary lines of one document: its schema verdict, whether the
    binding loads it and agrees, whether it writes back to an equal
    document, and the lines compiled() gives.

    Args:
        tcs_xtce_bin: The parser.
        path:         The document.
        name:         Its local name.
        out:          The directory to write the generated files in.

    Returns:
        The lines, the first the schema verdict and the binding's.
    """
    verdict = schema_verdict(path)
    schema = {"valid": "schema valid", "invalid": "schema invalid",
              "facets": "schema invalid (facets only)"}[verdict]
    try:
        doc = binding_load(path)
    except tcsxtce_parse.XtceError:
        return ([f"{schema}; rejected by the binding"]
                + (["DISAGREE: the schema accepts it"] if verdict == "valid"
                   else []))
    lines = [f"{schema}; loaded by the binding"]
    if verdict == "invalid":
        lines.append("DISAGREE: the schema rejects it")
    if tcsxtce_parse.Document.from_bytes(doc.to_bytes()).root != doc.root:
        lines.append("ROUND TRIP DIFFERS")
    stem = re.sub(r"\W", "_", path.stem).lower()
    under = [EXTERNAL / "files" / b for b in bases(name)]
    if under:
        lines.append(f"with {', '.join(p.name for p in under)}")
    paths = under + [path]
    return lines + compiled(tcs_xtce_bin, paths, stem, out)


def main() -> int:
    """Checks every document and mission and compares the summaries with
    expected.txt, or with --update, rewrites it.

    Returns:
        The exit status: 0 if the summaries match and flag nothing, 2 for
        bad arguments, else 1, also when a tool is missing or a document's
        SHA-256 is wrong.
    """
    if len(sys.argv) not in (2, 3) or sys.argv[2:] not in ([], ["--update"]):
        print("usage: samples_check.py TCS_XTCE [--update]", file=sys.stderr)
        return 2
    tcs_xtce_bin = sys.argv[1]
    update = sys.argv[2:] == ["--update"]
    for need in [Path(tcs_xtce_bin)] + DIGEST_TOOLS:
        if not need.exists():
            print(f"samples_check: {need} is missing; run make rust cpp",
                  file=sys.stderr)
            return 1
    files = EXTERNAL / "files"
    out_lines = []
    digest_of = digests([files / name for name, _ in sources()])
    with tempfile.TemporaryDirectory() as tmp:
        for name, digest in sources():
            path = files / name
            if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
                print(f"samples_check: {path} does not have the SHA-256 in "
                      "sources.txt", file=sys.stderr)
                return 1
            try:
                lines = check(tcs_xtce_bin, path, name, Path(tmp))
            except Exception as e:  # a crash is a finding, so keep going
                lines = [f"CRASH {type(e).__name__}: {e}"]
            out_lines.append(f"{name}: {lines[0]}")
            out_lines += [f"  {x}" for x in lines[1:]]
            out_lines.append(f"  {digest_of[path]}")
        for name, docs in missions():
            paths = [files / d for d in docs]
            try:
                lines = check_mission(tcs_xtce_bin, paths,
                                      "mission_" + re.sub(r"\W", "_", name),
                                      Path(tmp))
            except Exception as e:  # a crash is a finding, so keep going
                lines = [f"CRASH {type(e).__name__}: {e}"]
            out_lines.append(f"mission {name} ({len(docs)} documents): "
                             f"{lines[0]}")
            out_lines += [f"  {x}" for x in lines[1:]]
            out_lines.append(f"  {set_digest(paths)}")
    text = "\n".join(out_lines) + "\n"
    expected = EXTERNAL / "expected.txt"
    if update:
        expected.write_text(text)
        print(f"samples_check: wrote {expected}")
        return 0
    if text != expected.read_text():
        got = EXTERNAL / "files" / "results.txt"
        got.write_text(text)
        print(f"samples_check: results differ from {expected}:",
              file=sys.stderr)
        subprocess.run(["diff", str(expected), str(got)])
        return 1
    # These are failures even when expected.txt records them.
    flagged = [x for x in out_lines
               if re.search(r"CRASH|DISAGREE|DIFFERS|FAILED", x)]
    for x in flagged:
        print(f"samples_check: {x.strip()}", file=sys.stderr)
    if flagged:
        return 1
    print(f"samples_check: {len(sources())} documents and {len(missions())} "
          f"missions match {expected.relative_to(TOP)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())

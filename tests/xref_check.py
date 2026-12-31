"""Checks the links between tcs-xtce's documents, and from its code into them.

It fails, naming the file, the line, the link and how to fix it, where:

1. a relative link in a document (a reStructuredText or markdown source
   of a committed page) leads to no file, or to no anchor in one;
2. an issue in docs/xtce-issues.rst and the paragraph in docs/tcs-xtce.rst
   that gives tcs-xtce's reading of it (the ``reading-<kind>-<n>``
   anchors), or the item under "Not implemented" that plans one (the
   ``planned-<kind>-<n>`` anchors), don't link to each other;
3. a ``--resolve-open`` name in rust/tcsxtce-parse/src/resolve.rs's
   ISSUES (a file ``<name>.rs`` of rust/tcsxtce-parse/src/issues/) isn't
   named in the reading of any issue in the manual, or a name the
   documents give after ``--resolve-open`` is neither in ISSUES nor
   planned under the manual's "Not implemented";
4. an entry of docs/xtce-version-differences.rst that names an issue and
   that issue don't link to each other (checked only once the file is
   there);
5. a message in the Rust sources names a section of the manual, an issue
   or a ``--resolve-open`` name that doesn't exist;
6. a file links to the OMG issue tracker in a form other than an issue's
   or a specification's page, or to a GitHub repository of the project's
   owner that isn't public;
7. an issue in docs/xtce-issues.rst, withdrawn or not, has no row in the
   table of the issues of its kind (".. list-table:: The <kind> issues"),
   or more than one, a row names an issue the list doesn't have, or the
   rows aren't in the order of their numbers.

8. a file in an issue's directory, docs/issues/<kind>-<n>/, is for a
   different issue than the directory's, or names a loop of includes;
   a section.rst's heading names an issue other than its anchor's.

docs/xtce-issues.rst and docs/tcs-xtce.rst include the files of each
issue, as docs/issue_includes.py says: the checks read them as one
document, with the includes in place, and name the file and line a
failure is in.

Run as ``python3 -I tests/xref_check.py [ROOT]`` from the top of a
checkout, ROOT being the checkout (by default, the directory above this
file's); it prints each failure and exits 1 if there is one.
"""

import importlib.util
import io
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

import docutils.core
import docutils.nodes

# The documents and sources the cross-reference checks read, relative to
# the top of the checkout.
MANUAL = "docs/tcs-xtce.rst"
ISSUE_LIST = "docs/xtce-issues.rst"
VERSION_DIFFERENCES = "docs/xtce-version-differences.rst"
RESOLVE = "rust/tcsxtce-parse/src/resolve.rs"
# The files of resolve.rs's ISSUES, one <tag>.rs for each open point
# (the directory's README says what else it holds).
ISSUES_DIR = "rust/tcsxtce-parse/src/issues"

# Where each issue's files are, and the program that makes the lists of
# them that the documents include.
ISSUE_FILES = "docs/issues/"
ISSUE_INCLUDES = "docs/issue_includes.py"

# An include of the other file in a document, such as ``.. include:: a.rst``,
# possibly in the content of another directive.
INCLUDE = re.compile(r"(\s*)\.\. include:: (\S+)\s*$")

# The four kinds of issue in XTCE, in the order the issue list gives them.
KINDS = ("undefined", "incomplete", "ambiguous", "contradictory")

# An issue's anchor in the issue list, such as undefined-59.
ISSUE_ID = re.compile(r"(%s)-(\d+)" % "|".join(KINDS))

# The anchor of an entry in the version-differences list, such as v1213-002.
VERSION_ID = re.compile(r"v\d{4}-\d{3}")

# Directories whose pages are made by a build and never committed, which
# documents link to but which can't be checked without building them.
GENERATED = ("docs/api/",)

# Directories of code from elsewhere, kept unmodified, which aren't
# checked.
FOREIGN = ("cfs/", "fprime/")

# The checker and its tests, which give links of every form as examples,
# and so aren't checked for them.
SELF = ("tests/xref_check.py", "tests/xref_check_test.py")

# The project owner's GitHub repositories that are public, the only ones
# a file may link to: a link to any other of the owner's repositories
# leads a reader to a page they can't open, and names what is private.
PUBLIC_REPOSITORIES = frozenset(
    ("expectb", "expectb-cmd", "libexpectb", "tcs-helpers", "tcs-xtce",
     "tcscrc", "tcslog", "tcslog-sample", "tcslog-tools", "tcspecial",
     "tcswebasm"))

# The forms a link to OMG's issue tracker may take: an issue's page, such
# as https://issues.omg.org/issues/XTCE13-12, or the list of a version's
# issues, such as https://issues.omg.org/issues/spec/XTCE/1.3.
OMG_ISSUE_FORMS = (
    re.compile(r"https://issues\.omg\.org/issues/XTCE\d+-\d+"),
    re.compile(r"https://issues\.omg\.org/issues/spec/XTCE/\d+\.\d+"))


@dataclass(frozen=True)
class Failure:
    """One broken or one-way link, as it is reported."""

    # The file the link is in, or that lacks it, relative to the top of
    # the checkout.
    path: str
    # The line of the file it is on, counted from 1.
    line: int
    # What was found, what is missing and how to fix it.
    message: str

    def __str__(self):
        """Gives the failure as it is printed.

        Returns:
            "path:line: message".
        """
        return f"{self.path}:{self.line}: {self.message}"


def expand_includes(root, rel, stack=()):
    """Reads a document with the files it includes put in their places.

    Args:
        root:  The top of the checkout.
        rel:   The document's path, relative to it.
        stack: The documents being read, the one that includes this one
               last, to find a loop.

    Returns:
        (lines, origins): the lines, an included file's indented as the
        directive that includes it is; and for each the file, relative to
        root, and line, counted from 1, that it is from. A file with
        a sidecar of the same name and suffix .origins has lines copied
        from other files, which the sidecar names (see
        docs/issue_includes.py).

    Raises:
        ValueError: A file includes itself, directly or through others, or
            includes a file that isn't there; the message says which.
    """
    if rel in stack:
        raise ValueError("includes loop: " + " includes ".join(stack + (rel,))
                         + ": remove the include that closes the loop")
    path = root / rel
    if not path.is_file():
        raise ValueError(f"{stack[-1] if stack else rel} includes {rel}, which "
                         "doesn't exist: correct the name, or run "
                         "docs/issue_includes.py, which makes the lists of "
                         "the issues' files")
    lines, origins = [], []
    copied = path.with_suffix(".origins")
    copied = (copied.read_text(encoding="utf-8").splitlines()
              if copied.is_file() else [])
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        m = INCLUDE.match(line)
        if m is None:
            lines.append(line)
            src = copied[n - 1] if n <= len(copied) else "-"
            if src == "-":
                origins.append((rel, n))
            else:
                name, _, at = src.rpartition(":")
                origins.append((str(Path(rel).parent / name), int(at)))
            continue
        target = str((Path(rel).parent / m.group(2)).as_posix())
        inner, inner_origins = expand_includes(root, target, stack + (rel,))
        lines.extend(m.group(1) + t if t else t for t in inner)
        origins.extend(inner_origins)
    return lines, origins


class Document:
    """A reStructuredText document, read as docutils reads it, with the
    files it includes in their places."""

    def __init__(self, root, rel):
        """Reads a document.

        Args:
            root: The top of the checkout.
            rel:  The document's path, relative to it.

        Raises:
            ValueError: See expand_includes.
        """
        self.rel = rel
        self.path = root / rel
        self.lines, self.origins = expand_includes(root, rel)
        self.text = "\n".join(self.lines) + "\n"
        settings = {"report_level": 5, "halt_level": 5,
                    "warning_stream": io.StringIO()}
        self.tree = docutils.core.publish_doctree(
            self.text, source_path=str(self.path), settings_overrides=settings)
        self.by_id = {}
        for node in self.tree.findall(docutils.nodes.Element):
            for i in node["ids"]:
                self.by_id.setdefault(i, node)

    def line_of(self, needle, default=1):
        """Finds the first line that holds some text.

        Args:
            needle:  The text.
            default: The line to give if no line holds it.

        Returns:
            The line's number, counted from 1.
        """
        for n, line in enumerate(self.lines, 1):
            if needle in line:
                return n
        return default

    def lines_of(self, needle):
        """Finds every line that holds some text, not run on into more
        of a name or an address (so that a#b-1 isn't found in a#b-10).

        Args:
            needle: The text.

        Returns:
            The lines' numbers, counted from 1, or [1] if none holds it.
        """
        pattern = re.compile(re.escape(needle) + r"(?![\w/#.-])")
        found = [n for n, line in enumerate(self.lines, 1)
                 if pattern.search(line)]
        return found or [1]

    def anchor_line(self, anchor):
        """Finds the line that makes an anchor: an explicit target such
        as ``.. _reading-undefined-1:`` or ``.. _undefined 1:``.

        Args:
            anchor: The anchor, as an id, such as undefined-1.

        Returns:
            The line's number, counted from 1.
        """
        pattern = re.compile(r"\.\. _%s:"
                             % re.escape(anchor).replace(r"\-", "[- ]"))
        for n, line in enumerate(self.lines, 1):
            if pattern.search(line):
                return n
        return 1


def refuris(node):
    """Lists the links in an element.

    Args:
        node: The element.

    Returns:
        The address of each link in it, as docutils resolved it.
    """
    return [r["refuri"] for r in node.findall(docutils.nodes.reference)
            if "refuri" in r]


def enclosing(node, kinds):
    """Finds the nearest element of some kinds that holds an element.

    Args:
        node:  The element.
        kinds: The docutils node classes to look for.

    Returns:
        The element itself if it is one of them, else the nearest
        enclosing one, or None.
    """
    while node is not None and not isinstance(node, kinds):
        node = node.parent
    return node


def tracked_files(root):
    """Lists the files of a checkout, or of a directory that isn't one.

    Args:
        root: The top of the checkout.

    Returns:
        Each file's path, relative to root, as text: those git tracks,
        or every file under root if root isn't a git work tree's top.
    """
    if (root / ".git").exists():
        out = subprocess.run(["git", "-C", str(root), "ls-files", "-z"],
                             check=True, capture_output=True).stdout
        names = [n for n in out.decode().split("\0") if n]
    else:
        names = [str(p.relative_to(root)) for p in root.rglob("*")
                 if p.is_file()]
    return sorted(n for n in names if not n.startswith(FOREIGN)
                  and (root / n).is_file())


class Checker:
    """Runs every check on one checkout and collects what fails."""

    def __init__(self, root):
        """Sets up the checks of a checkout.

        Args:
            root: The top of the checkout.
        """
        self.root = Path(root).resolve()
        self.failures = []
        self.make_issue_lists()
        self.files = tracked_files(self.root)
        self.docs = {}
        self.html_ids = {}

    def make_issue_lists(self):
        """Makes the lists of the issues' files that the documents
        include, where the checkout has issues' files (docs/issues): the
        documents can't be read without them."""
        if not (self.root / ISSUE_FILES).is_dir():
            return
        spec = importlib.util.spec_from_file_location(
            "issue_includes", self.root / ISSUE_INCLUDES)
        if not (self.root / ISSUE_INCLUDES).is_file():
            self.fail(ISSUE_FILES, 1,
                      f"{ISSUE_FILES} has files of issues but "
                      f"{ISSUE_INCLUDES}, which makes the lists the documents "
                      "include from them, is missing: restore it")
            return
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        try:
            module.write_all(self.root / "docs")
        except module.IssueFileError as e:
            self.fail(ISSUE_FILES, 1, str(e))

    def fail(self, path, line, message):
        """Records a failure.

        Args:
            path:    The file, relative to the top of the checkout.
            line:    The line, counted from 1.
            message: What was found, what is missing and how to fix it.
        """
        doc = getattr(self, "docs", {}).get(path)
        if doc is not None and 1 <= line <= len(doc.origins):
            path, line = doc.origins[line - 1]
        self.failures.append(Failure(path, line, message))

    def doc(self, rel):
        """Reads a reStructuredText document, once.

        Args:
            rel: Its path, relative to the top of the checkout.

        Returns:
            The Document, or None if there is no such file.
        """
        if rel not in self.docs:
            path = self.root / rel
            if not path.is_file():
                self.docs[rel] = None
            else:
                try:
                    self.docs[rel] = Document(self.root, rel)
                except ValueError as e:
                    self.docs[rel] = None
                    self.fail(rel, 1, str(e))
        return self.docs[rel]

    def ids_of(self, rel):
        """Finds the anchors of a page: those of its reStructuredText
        source if it has one, else the ids in the page itself.

        Args:
            rel: The page's path, relative to the top of the checkout.

        Returns:
            The set of its anchors, or None if neither the page nor a
            source of it exists.
        """
        page = Path(rel)
        stem = "README" if page.name == "index.html" else page.stem
        source = str(page.with_name(stem + ".rst"))
        if page.suffix == ".html" and (self.root / source).is_file():
            return set(self.doc(source).by_id)
        if (self.root / rel).is_file():
            if rel not in self.html_ids:
                text = (self.root / rel).read_text(encoding="utf-8",
                                                   errors="replace")
                self.html_ids[rel] = set(
                    re.findall(r'\b(?:id|name)="([^"]+)"', text))
            return self.html_ids[rel]
        return None

    def run(self):
        """Runs every check.

        Returns:
            The failures, in the order of file and line.
        """
        self.check_relative_links()
        self.check_issues_and_readings()
        self.check_resolve_open_names()
        self.check_version_differences()
        self.check_messages()
        self.check_external_links()
        self.check_issue_tables()
        self.check_issue_files()
        return sorted(set(self.failures),
                      key=lambda f: (f.path, f.line, f.message))

    # 1. Relative links.

    def document_links(self, rel):
        """Lists a document's links, with where each is.

        Args:
            rel: The document's path, relative to the top of the
                 checkout: a .rst or .md file.

        Returns:
            (address, line) for each link.
        """
        if rel.endswith(".rst"):
            d = self.doc(rel)
            if d is None:
                return []
            out = []
            for uri in sorted(set(refuris(d.tree))):
                for n in d.lines_of(uri):
                    out.append((uri, n))
            return out
        out = []
        text = (self.root / rel).read_text(encoding="utf-8")
        for n, line in enumerate(text.splitlines(), 1):
            for uri in re.findall(r"\]\(([^)\s]+)\)", line):
                out.append((uri, n))
            for uri in re.findall(r'href="([^"]+)"', line):
                out.append((uri, n))
        return out

    def check_relative_links(self):
        """Checks that every relative link in a document leads to a file
        and, where it names one, to an anchor in it."""
        for rel in self.files:
            if (not rel.endswith((".rst", ".md"))
                    or rel.startswith(ISSUE_FILES)):
                continue
            base = Path(rel).parent
            for uri, n in self.document_links(rel):
                if (re.match(r"[a-zA-Z][a-zA-Z0-9+.-]*:", uri)
                        or uri.startswith("#")):
                    continue
                name, _, anchor = uri.partition("#")
                target = (self.root / base / name).resolve()
                if not target.is_relative_to(self.root):
                    continue
                trel = str(target.relative_to(self.root))
                if ((trel + "/").startswith(GENERATED)
                        or trel.startswith(GENERATED)):
                    continue
                if target.is_dir():
                    continue
                ids = self.ids_of(trel)
                if ids is None:
                    self.fail(rel, n,
                              f"the link {uri} leads to {trel}, which doesn't "
                              "exist: correct the link, or add the document")
                elif anchor and anchor not in ids:
                    self.fail(rel, n,
                              f"the link {uri} names the anchor #{anchor}, "
                              f"which {trel} doesn't have: correct the link to "
                              "an anchor the page has, or add a target such "
                              f"as '.. _{anchor}:' to its source")

    # 2. Issues and the manual's readings.

    def issue_entries(self):
        """Finds each issue's entry in the issue list.

        Returns:
            {id: (node, withdrawn)} for each issue, its id such as
            undefined-59, node the section that describes it, and
            withdrawn whether it is only a note that it was withdrawn.
        """
        issues = self.doc(ISSUE_LIST)
        out = {}
        for i, node in issues.by_id.items():
            if not ISSUE_ID.fullmatch(i):
                continue
            section = enclosing(node, docutils.nodes.section)
            if section is not None and i in section["ids"]:
                out[i] = (section, False)
            else:
                text = node.astext().lower()
                out[i] = (node, "withdrawn" in text)
        return out

    def manual_items(self, prefix):
        """Finds the manual's items for issues with an anchor prefix.

        Args:
            prefix: "reading" or "planned".

        Returns:
            {issue id: (item, anchor)}: the list item (or section) that
            holds each anchor prefix-<issue id>, and the anchor.
        """
        manual = self.doc(MANUAL)
        out = {}
        for anchor, node in manual.by_id.items():
            if not anchor.startswith(prefix + "-"):
                continue
            i = anchor[len(prefix) + 1:]
            if not ISSUE_ID.fullmatch(i):
                continue
            item = enclosing(node,
                             (docutils.nodes.list_item, docutils.nodes.section))
            out[i] = (item, anchor)
        return out

    def check_issues_and_readings(self):
        """Checks that each issue and the manual's reading of it, or its
        plan, link to each other."""
        if self.doc(ISSUE_LIST) is None or self.doc(MANUAL) is None:
            return
        issues = self.doc(ISSUE_LIST)
        manual = self.doc(MANUAL)
        entries = self.issue_entries()
        readings = self.manual_items("reading")
        planned = self.manual_items("planned")
        manual_page = Path(MANUAL).with_suffix(".html").name
        list_page = Path(ISSUE_LIST).with_suffix(".html").name
        for i, (entry, withdrawn) in sorted(entries.items()):
            line = issues.anchor_line(i)
            links = refuris(entry)
            if withdrawn:
                if i in readings or i in planned:
                    a = (readings.get(i) or planned.get(i))[1]
                    self.fail(MANUAL, manual.anchor_line(a),
                              f"{a} gives a reading of {i}, which {ISSUE_LIST} "
                              "says was withdrawn: remove the reading, or "
                              "restore the issue")
                continue
            mine = [u for u in links if u.startswith(manual_page + "#")
                    and u.split("#")[1] in (f"reading-{i}", f"planned-{i}")]
            if i not in readings and i not in planned:
                self.fail(ISSUE_LIST, line,
                          f"the issue {i} has no reading in {MANUAL} (an "
                          f"anchor reading-{i}) and no plan under its \"Not "
                          f"implemented\" (an anchor planned-{i}): add one, "
                          "and link to it from the issue")
                continue
            for want, items in (("reading", readings), ("planned", planned)):
                if i not in items:
                    continue
                item, anchor = items[i]
                uri = f"{manual_page}#{anchor}"
                if uri not in mine:
                    self.fail(ISSUE_LIST, line,
                              f"the issue {i} doesn't link to its "
                              f"{'reading' if want == 'reading' else 'plan'} "
                              f"in the manual, {uri}: add "
                              f"`{i.replace('-', ' ')} in the manual "
                              f"<{uri}>`__ to the issue")
                back = f"{list_page}#{i}"
                if back not in refuris(item):
                    self.fail(MANUAL, manual.anchor_line(anchor),
                              f"{anchor} doesn't link back to the issue it is "
                              f"for, {back}: add `{i.replace('-', ' ')}`_ to "
                              "it")
        for items in (readings, planned):
            for i, (_, anchor) in sorted(items.items()):
                if i not in entries:
                    self.fail(MANUAL, manual.anchor_line(anchor),
                              f"{anchor} is for the issue {i}, which "
                              f"{ISSUE_LIST} doesn't have: correct the "
                              "anchor's number, or add the issue")

    # 3. --resolve-open names.

    def issue_tags(self):
        """Reads the --resolve-open names from the files of ISSUES, one
        ``<tag>.rs`` for each in rust/tcsxtce-parse/src/issues/.

        Returns:
            {name: file} for each, the file relative to the top of the
            checkout, or None if there is no such directory.
        """
        path = self.root / ISSUES_DIR
        if not path.is_dir():
            return None
        out = {}
        for f in sorted(path.iterdir()):
            tag = f.name.removesuffix(".rs")
            if f.suffix == ".rs" and "." not in tag:
                out[tag] = f"{ISSUES_DIR}/{f.name}"
        return out

    @staticmethod
    def named_after_flag(text):
        """Finds the names given after --resolve-open in some text.

        Args:
            text: The text, its lines joined by spaces.

        Returns:
            The set of names.
        """
        return set(re.findall(r"--resolve-open\s+([a-z0-9][a-z0-9-]*)", text))

    def check_resolve_open_names(self):
        """Checks that each --resolve-open name is in a reading in the
        manual, and that each name the documents give exists."""
        tags = self.issue_tags()
        manual = self.doc(MANUAL)
        if tags is None or manual is None:
            return
        mentioned = set()
        for item, _ in self.manual_items("reading").values():
            for lit in item.findall(docutils.nodes.literal):
                mentioned.update(re.findall(r"(?<![\w-])([a-z][a-z0-9-]*)(?=:|"
                                            r"\s|$)", lit.astext()))
        for tag, file in sorted(tags.items()):
            if tag not in mentioned:
                self.fail(file, 1,
                          f"the --resolve-open name {tag} is named in no "
                          f"reading in {MANUAL} (the paragraphs with reading-"
                          f"<kind>-<n> anchors): name it, as ``{tag}:"
                          "<resolution>``, in the reading of the issue it is "
                          "for")
        planned = set()
        section = manual.by_id.get("not-implemented")
        if section is not None:
            for lit in section.findall(docutils.nodes.literal):
                planned |= self.named_after_flag(lit.astext())
        for rel in self.files:
            if not rel.endswith(".rst") or rel.startswith(ISSUE_FILES):
                continue
            d = self.doc(rel)
            if d is None:
                continue
            for lit in d.tree.findall(docutils.nodes.literal):
                for name in self.named_after_flag(lit.astext()):
                    if name in tags or name == "all" or name in planned:
                        continue
                    self.fail(rel, d.line_of(name),
                              f"--resolve-open {name} names no issue in ISSUES "
                              f"({RESOLVE}, a file of {ISSUES_DIR}) and none "
                              f"planned under \"Not implemented\" in {MANUAL}: "
                              "correct the name, or add it to ISSUES or to "
                              "that list")

    # 4. The version-differences list.

    def check_version_differences(self):
        """Checks that each entry of the version-differences list that
        names an issue and the issue link to each other: quietly passes
        while the list isn't there."""
        diffs = self.doc(VERSION_DIFFERENCES)
        if diffs is None or self.doc(ISSUE_LIST) is None:
            return
        issues = self.doc(ISSUE_LIST)
        entries = self.issue_entries()
        list_page = Path(ISSUE_LIST).with_suffix(".html").name
        diffs_page = Path(VERSION_DIFFERENCES).with_suffix(".html").name
        for vid, node in sorted(diffs.by_id.items()):
            if not VERSION_ID.fullmatch(vid):
                continue
            item = enclosing(node,
                             (docutils.nodes.list_item, docutils.nodes.section))
            for uri in sorted(set(refuris(item))):
                name, _, i = uri.partition("#")
                if name != list_page or not ISSUE_ID.fullmatch(i):
                    continue
                if i not in entries:
                    continue  # reported as a broken link
                back = f"{diffs_page}#{vid}"
                if back not in refuris(entries[i][0]):
                    self.fail(ISSUE_LIST, issues.anchor_line(i),
                              f"the issue {i} doesn't link back to the version "
                              f"difference {vid}, which names it: add "
                              f"`{vid[1:]} <{back}>`__ to the issue")

    # 5. Messages in the Rust sources.

    def check_messages(self):
        """Checks the manual's sections, the issues and the --resolve-open
        names that the Rust sources' messages name."""
        manual = self.doc(MANUAL)
        issues = self.doc(ISSUE_LIST)
        tags = self.issue_tags()
        titles = set()
        if manual is not None:
            titles = {" ".join(t.astext().split())
                      for t in manual.tree.findall(docutils.nodes.title)}
        entries = self.issue_entries() if issues is not None else {}
        for rel in self.files:
            if not rel.endswith(".rs"):
                continue
            text = (self.root / rel).read_text(encoding="utf-8")
            for lit, start, raw in rust_strings(text):
                if manual is not None:
                    for m in re.finditer(r"(?:\bsee |')([A-Z][^'();]*?)'? in "
                                         r"(?:the |its |the tcs-xtce )manual",
                                         lit):
                        title = m.group(1)
                        n = line_in(raw, start, m.group(0))
                        if title not in titles:
                            self.fail(rel, n,
                                      "the message names the manual's section "
                                      f"\"{title}\", which {MANUAL} doesn't "
                                      "have: give a section title it has")
                if issues is not None:
                    for i, found in issue_refs(lit):
                        n = line_in(raw, start, found)
                        if i not in entries:
                            self.fail(rel, n,
                                      "the message names the issue "
                                      f"{i.replace('-', ' ')}, which "
                                      f"{ISSUE_LIST} doesn't have: correct its "
                                      "kind or number")
                        elif entries[i][1]:
                            self.fail(rel, n,
                                      "the message names the issue "
                                      f"{i.replace('-', ' ')}, which "
                                      f"{ISSUE_LIST} says was withdrawn: name "
                                      "the issue that replaced it")
                if tags is not None:
                    for m in MESSAGE_FLAG.finditer(lit):
                        name = m.group(1)
                        n = line_in(raw, start, m.group(0))
                        if name not in tags and name != "all":
                            self.fail(rel, n,
                                      "the message names --resolve-open "
                                      f"{name}, which isn't in ISSUES "
                                      f"({RESOLVE}, a file of {ISSUES_DIR}): "
                                      "correct the name")

    # 6. External links.

    def check_external_links(self):
        """Checks links to OMG's issue tracker and to the project
        owner's GitHub repositories, in every file."""
        omg = re.compile(r"https?://issues\.omg\.org[^\s\"'<>`)\]]*")
        github = re.compile(
            r"github\.com[/:]vomlehn/([A-Za-z0-9_.-]+?)(?:\.git)?"
            r"(?=[/\s\"'<>`)\]#]|$)")
        for rel in self.files:
            if rel in SELF:
                continue
            try:
                text = (self.root / rel).read_text(encoding="utf-8")
            except (UnicodeDecodeError, OSError):
                continue
            if "issues.omg.org" not in text and "vomlehn/" not in text:
                continue
            for n, line in enumerate(text.splitlines(), 1):
                for m in omg.finditer(line):
                    url = m.group(0).rstrip(".,;:")
                    if not any(f.fullmatch(url) for f in OMG_ISSUE_FORMS):
                        self.fail(
                            rel, n,
                            f"the link {url} to OMG's issue tracker isn't of a "
                            "form allowed: link an issue as "
                            "https://issues.omg.org/issues/XTCE13-<n>, or a "
                            "version's issues as "
                            "https://issues.omg.org/issues/spec/XTCE/1.3")
                for m in github.finditer(line):
                    if m.group(1) not in PUBLIC_REPOSITORIES:
                        self.fail(rel, n,
                                  "the link to "
                                  f"github.com/vomlehn/{m.group(1)} leads to a "
                                  "repository that isn't public (it isn't in "
                                  "PUBLIC_REPOSITORIES in "
                                  "tests/xref_check.py): remove it, or add "
                                  "the repository there once it is public")


    # 7. The tables of issues.

    def check_issue_tables(self):
        """Checks that each table of the issues of a kind has one row for
        each issue of that kind, and no other, in the order of their
        numbers."""
        issues = self.doc(ISSUE_LIST)
        if issues is None:
            return
        entries = self.issue_entries()
        table = re.compile(r"\.\. list-table:: The (%s) issues$"
                           % "|".join(KINDS))
        row = re.compile(r"   \* - `(\d+) <(%s) (\d+)_>`__$" % "|".join(KINDS))
        kind, rows = None, {}
        for n, line in enumerate(issues.lines, 1):
            m = table.match(line)
            if m:
                kind = m.group(1)
                rows[kind] = []
                continue
            if kind is None:
                continue
            if line and not line.startswith(" "):
                kind = None
                continue
            m = row.match(line)
            if m is None:
                continue
            if m.group(2) != kind or m.group(1) != m.group(3):
                self.fail(ISSUE_LIST, n,
                          f"the row {line.strip()} in the table of the {kind} "
                          "issues shows one number and links to another, or "
                          f"to another kind: make it `N <{kind} N_>`__ for its "
                          "issue N")
                continue
            rows[kind].append((int(m.group(3)), n))
        for kind, found in sorted(rows.items()):
            line = issues.line_of(f".. list-table:: The {kind} issues")
            numbers = [k for k, _ in found]
            for k, n in found:
                if f"{kind}-{k}" not in entries:
                    self.fail(ISSUE_LIST, n,
                              f"the table of the {kind} issues has a row for "
                              f"{kind} {k}, which the list doesn't have: "
                              "correct the row's number, or remove it")
                elif numbers.count(k) > 1:
                    self.fail(ISSUE_LIST, n,
                              f"the table of the {kind} issues has more than "
                              f"one row for {kind} {k}: remove all but one")
            for i in sorted(entries, key=lambda e: int(e.split("-")[1])):
                k = int(i.split("-")[1])
                if i.startswith(kind + "-") and k not in numbers:
                    self.fail(ISSUE_LIST, line,
                              f"the table of the {kind} issues has no row for "
                              f"{kind} {k}: add one, in the order of the "
                              "numbers, giving its title, area and reading as "
                              "the other rows do")
            for (a, n), (b, _) in zip(found[1:], found):
                if a < b:
                    self.fail(ISSUE_LIST, n,
                              f"the table of the {kind} issues has its row for "
                              f"{kind} {a} after the one for {kind} {b}: put "
                              "the rows in the order of their numbers")


    # 8. The issues' files.

    def check_issue_files(self):
        """Checks that each file in an issue's directory is for the issue
        the directory is named for."""
        first = {"table-row.rst": r"\* - `{n} <{kind} {n}_>`__",
                 "section.rst": r"\.\. _{kind} {n}:",
                 "reading.rst": r"{n}\. \.\. _reading-{kind}-{n}:"}
        dirs = re.compile(re.escape(ISSUE_FILES) + r"(%s)-(\d+)/([^/]+)$"
                          % "|".join(KINDS))
        for rel in self.files:
            m = dirs.match(rel)
            if m is None or m.group(3) not in first:
                continue
            kind, n, name = m.group(1), m.group(2), m.group(3)
            lines = (self.root / rel).read_text(encoding="utf-8").splitlines()
            want = first[name].format(kind=kind, n=n)
            if not lines or not re.fullmatch(want, lines[0]):
                self.fail(rel, 1,
                          f"{name} in the directory of {kind} {n} doesn't "
                          "start with a line for that issue (matching "
                          f"{want}): move the file to the directory of the "
                          "issue it is for, or correct its first line")
                continue
            if name == "section.rst":
                self.check_section_heading(rel, kind, n, lines)

    def check_section_heading(self, rel, kind, n, lines):
        """Checks that an issue's section heading names the issue its
        anchor does: the first line that isn't blank after the anchor
        must start "<Kind> <n>:".

        Args:
            rel:   The section's file, relative to the top of the checkout.
            kind:  The issue's kind, as its directory names it.
            n:     The issue's number, as text.
            lines: The file's lines.
        """
        want = f"{kind.capitalize()} {n}:"
        for i, line in enumerate(lines[1:], start=2):
            if not line.strip():
                continue
            if not line.startswith(want):
                self.fail(rel, i,
                          f"the heading of {kind} {n}'s section reads "
                          f"{line!r}, which doesn't start with {want!r} as its "
                          "anchor says: correct the heading's number")
            return


def issue_refs(text):
    """Finds the issues some text names, such as "undefined 41" or
    "contradictory 17 and 79".

    Args:
        text: The text.

    Returns:
        (id, found) for each issue named: its id, such as undefined-41,
        and the text that names it.
    """
    out = []
    for m in re.finditer(r"\b(%s) (\d+(?:(?:, | and )\d+)*)\b"
                         % "|".join(KINDS), text):
        for n in re.findall(r"\d+", m.group(2)):
            out.append((f"{m.group(1)}-{n}", m.group(0)))
    return out


def line_in(raw, start, found):
    """Finds the line of a literal that some of its text is on.

    Args:
        raw:   The literal's text, as written.
        start: The line the literal starts on.
        found: The text, with its white space made single spaces.

    Returns:
        The line found's first word is on, or start if found isn't
        there.
    """
    pattern = r"[\s\\]+".join(re.escape(w) for w in found.split())
    m = re.search(pattern, raw)
    return start + raw[:m.start()].count("\n") if m else start


# The start of a raw string literal after its r: any number of #, then ".
RAW_START = re.compile(r'(#*)"')

# A --resolve-open name in a message, followed by a resolution, such as
# --resolve-open overlap:runtime-error: in a message, a word after
# --resolve-open that no resolution follows is prose.
MESSAGE_FLAG = re.compile(r"--resolve-open ([a-z0-9][a-z0-9-]*):[a-z{]")

# A character literal, such as 'a', '\n' or '\u{7f}'.
CHAR = re.compile(r"'(?:\\(?:u\{[0-9a-fA-F]+\}|x..|.)|[^\\'])'")


def rust_strings(text):
    """Finds the string literals in Rust source, leaving out comments.

    Args:
        text: The source.

    Returns:
        (content, line, raw) for each literal: its text with each
        escaped line end and the white space after it removed and other
        white space runs made one space, the line it starts on, and its
        text as written.
    """
    out = []
    i, n, line = 0, len(text), 1
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            line += text.count("\n", i, j)
            i = j
        elif c == "'":
            m = CHAR.match(text, i)
            i = m.end() if m else i + 1
        elif c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            body = re.sub(r"\\\n\s*", "", text[i + 1:j])
            out.append((" ".join(body.split()), line, text[i + 1:j]))
            line += text.count("\n", i, j)
            i = j + 1
        elif c.isalnum() or c == "_":
            j = i
            while j < n and (text[j].isalnum() or text[j] == "_"):
                j += 1
            word = text[i:j]
            raw = RAW_START.match(text, j) if word in ("r", "br") else None
            if raw:
                close = '"' + raw.group(1)
                k = text.find(close, raw.end())
                k = n if k < 0 else k
                body = text[raw.end():k]
                out.append((" ".join(body.split()), line, body))
                line += text.count("\n", j, k)
                i = k + len(close)
            else:
                i = j
        else:
            i += 1
    return out


def main():
    """Checks the checkout named on the command line, or this one."""
    root = (Path(sys.argv[1]) if len(sys.argv) > 1
            else Path(__file__).resolve().parent.parent)
    failures = Checker(root).run()
    for f in failures:
        print(f, file=sys.stderr)
    if failures:
        print(f"{len(failures)} broken or one-way link(s); see "
              "tests/xref_check.py for what each check needs", file=sys.stderr)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

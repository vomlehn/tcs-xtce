"""Check that cpp/include/tcsxtce.h declares what libtcsxtce defines.

tcsxtce.h is written by hand, to stay readable; libtcsxtce is built from
the Rust crate rust/tcsxtce-c with safer_ffi, which can write the C
declarations of what the crate exports.  This compares the two after the
C preprocessor has run on each:

- every function either declares is declared by the other, with the same
  return type and parameter types;
- every struct both declare has the same members' types in the same
  order, a buffer (a pointer and a length, which the Rust holds as one
  slice) counting as its two members.

Names may differ where safer_ffi names a type its own way: a struct
``x`` is ``x_t`` there, a slice of ``T`` is a struct of a pointer and a
length, members ``ptr`` and ``len``, that each header names differently,
and a C ``int`` or ``unsigned`` is ``int32_t`` or ``uint32_t``.  A struct
``x`` that libtcsxtce-parse's structs point to is ``x__ref`` there: the
opaque type through which they point to it.  Constants, enums and macros are the
header's alone and aren't compared.

usage: python3 -I tests/tcsxtce_h_check.py FFI_HEADER TCSXTCE_H
Prints each difference and exits with status 1 if there are any.
"""

import re
import subprocess
import sys

# C's names for the types that safer_ffi gives fixed-width names: Rust's
# c_char, a C char, it writes as int8_t (where char is signed, as here).
SAME = {"int32_t": "int", "uint32_t": "unsigned", "int8_t": "char"}


def preprocess(path: str) -> str:
    """Runs the C preprocessor on a header, as C11.

    Args:
        path: The header.

    Returns:
        The preprocessed text, without line markers.
    """
    out = subprocess.run(["cc", "-std=c11", "-E", "-P", "-x", "c", path],
                         capture_output=True, text=True, check=True)
    # Pragmas stay, a line each; they declare nothing.
    return "\n".join(ln for ln in out.stdout.split("\n")
                     if not ln.lstrip().startswith("#"))


def statements(text: str) -> list[str]:
    """Splits C at the semicolons outside braces.

    Args:
        text: Preprocessed C.

    Returns:
        Each statement, without its semicolon, its white space collapsed.
    """
    out, depth, cur = [], 0, []
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
        if ch == ";" and depth == 0:
            out.append(" ".join("".join(cur).split()))
            cur = []
        else:
            cur.append(ch)
    return [s for s in out if s]


def split_top(s: str, sep: str = ",") -> list[str]:
    """Splits text at a separator outside parentheses and brackets.

    Args:
        s:   The text.
        sep: The separator.

    Returns:
        The pieces, stripped.
    """
    out, depth, cur = [], 0, []
    for ch in s:
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        if ch == sep and depth == 0:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    last = "".join(cur).strip()
    return out + [last] if last else out


def matching(s: str, i: int) -> int:
    """Finds the parenthesis that closes the one at `i`.

    Args:
        s: The text.
        i: Where the opening parenthesis is.

    Returns:
        Where its closing one is.
    """
    depth = 0
    for j in range(i, len(s)):
        depth += {"(": 1, ")": -1}.get(s[j], 0)
        if depth == 0:
            return j
    raise ValueError(f"unbalanced: {s}")


def member_name(decl: str) -> str:
    """Gives the name in a declaration of one parameter or member.

    Args:
        decl: The declaration, such as ``const char* f`` or
              ``uint64_t (*custom)(const uint8_t*, size_t)``.

    Returns:
        The name, such as ``f`` or ``custom``; empty if there is none.
    """
    m = re.search(r"\(\s*\*\s*(\w+)\s*\)", decl)
    if m:
        return m.group(1)
    m = re.search(r"(\w+)\s*(\[\s*\w*\s*\])*\s*$", decl)
    return m.group(1) if m else ""


def unnamed(decl: str) -> str:
    """Drops the name from a declaration of one parameter or member.

    Args:
        decl: The declaration, such as ``const char* f`` or
              ``uint64_t (*custom)(const uint8_t*, size_t)``.

    Returns:
        The type alone, such as ``const char*`` or
        ``uint64_t (*)(const uint8_t*, size_t)``.
    """
    m = re.search(r"\(\s*\*\s*\w+\s*\)", decl)
    if m:
        return decl[:m.start()] + "(*)" + decl[m.end():]
    m = re.search(r"\w+\s*((\[\s*\w*\s*\])*)\s*$", decl)
    if m and re.search(r"\w", decl[:m.start()]):
        return decl[:m.start()] + m.group(1)
    return decl


class Header:
    """The functions, structs and typedefs of one preprocessed header.

    Args:
        text: The header, preprocessed.
    """

    def __init__(self, text: str):
        self.functions: dict[str, tuple[str, list[str]]] = {}
        self.structs: dict[str, list[str]] = {}
        self.member_names: dict[str, list[str]] = {}
        self.aliases: dict[str, str] = {}
        for st in statements(text):
            self.statement(st)

    def statement(self, st: str) -> None:
        """Records what one statement declares, if it matters.

        Args:
            st: The statement.
        """
        m = re.fullmatch(r"typedef struct (\w+)? ?\{(.*)\} (\w+)", st)
        if m:
            decls = [d.strip() for d in split_top(m.group(2), ";") if d.strip()]
            self.structs[m.group(3)] = [unnamed(d).strip() for d in decls]
            self.member_names[m.group(3)] = [member_name(d) for d in decls]
            if m.group(1):
                self.aliases["struct " + m.group(1)] = m.group(3)
            return
        if st.startswith("typedef"):
            m = re.fullmatch(r"typedef (.*\(\s*\*\s*)(\w+)(\s*\).*)", st)
            if m:
                self.aliases[m.group(2)] = m.group(1) + m.group(3)
            else:
                m = re.fullmatch(r"typedef (.*?)\s*(\w+)", st)
                if m and m.group(1).startswith("struct "):
                    # An opaque struct, whose members C never sees.
                    self.aliases.setdefault(m.group(1), m.group(2))
                elif m and not m.group(1).startswith("enum"):
                    self.aliases[m.group(2)] = m.group(1)
            return
        m = re.search(r"\b(xtce_\w+)\s*\(", st)
        if not m or st.startswith(("enum", "static")):
            return
        open_ = m.end() - 1
        close = matching(st, open_)
        if st[close + 1:].strip():
            return  # not a function: a pointer to one, or a macro's remains
        params = split_top(st[open_ + 1:close])
        if params == ["void"]:
            params = []
        ret = st[:m.start()].strip()
        self.functions[m.group(1)] = (ret, [unnamed(p) for p in params])


def canonical(t: str, h: Header, other: Header) -> str:
    """Writes a type so that the same type in either header reads the same.

    Args:
        t:     The type, without a name.
        h:     The header it is from, whose typedefs it may use.
        other: The other header.

    Returns:
        The type: typedefs of function pointers and slices expanded, const
        written before what it qualifies, and the names normalised.
    """
    t = " ".join(t.split())
    m = re.fullmatch(r"(.*)\(\s*\*\s*\)\s*\((.*)\)", t)
    if m:
        args = [canonical(unnamed(a), h, other) for a in split_top(m.group(2))
                if a != "void"]
        return f"fn({', '.join(args)})->{canonical(m.group(1), h, other)}"
    m = re.fullmatch(r"(.*?)\s*\(\s*\*\s*\)\s*(\[\s*\w+\s*\])", t)
    if m:
        # A pointer to an array, as safer_ffi gives a pointer to a struct
        # holding one.
        array = canonical(m.group(1), h, other) + m.group(2).replace(" ", "")
        return f"{array} *"
    m = re.fullmatch(r"(.*?)\s*(\[\s*\w+\s*\])", t)
    if m:
        return canonical(m.group(1), h, other) + m.group(2).replace(" ", "")
    # Split at the pointers; within each level, sort the words, so that
    # ``uint8_t const`` and ``const uint8_t`` are one.
    levels = [lv.split() for lv in t.replace("*", " * ").split("*")]
    out = []
    for words in levels:
        words = [SAME.get(w, w) for w in words if w != "struct"]
        words = [name(w, h) for w in words]
        out.append(" ".join(sorted(words)))
    return " * ".join(out).strip()


def name(w: str, h: Header) -> str:
    """Normalises the name of a type that a header declares.

    Args:
        w: A word of a type.
        h: The header the type is from.

    Returns:
        A slice as ``slice<T>``, a typedef of a function pointer as what it
        stands for, and safer_ffi's ``x_t`` as ``x``.
    """
    if w in h.structs:
        members = h.structs[w]
        if (len(members) == 2 and members[0].endswith("*")
                and members[1] == "size_t"
                and h.member_names[w] == ["ptr", "len"]):
            return f"slice<{canonical(members[0], h, h)}>"
        if (len(members) == 1 and w.endswith("_array_t")
                and re.search(r"\[\s*\w+\s*\]$", members[0])):
            # safer_ffi's struct holding an array, which stands for one.
            return canonical(members[0], h, h)
    if (w in h.aliases and "(*)" in h.aliases[w]
            or (w in h.aliases and re.search(r"\(\s*\*", h.aliases[w]))):
        return canonical(re.sub(r"\(\s*\*\s*\)", "(*)", h.aliases[w]), h, h)
    if w.endswith(("__ref", "__ref_t")):
        # The opaque type through which libtcsxtce-parse's structs point
        # to a struct, which stands for the struct.
        return w[:w.rindex("__ref")]
    if w.endswith("_t") and "struct " + w[:-2] in h.aliases:
        return w[:-2]
    if w in h.aliases and re.fullmatch(r"u?int\d+_t", h.aliases[w]):
        # A typedef of an integer, such as a kind of an enumeration.
        return SAME.get(h.aliases[w], h.aliases[w])
    return w


def flat(members: list[str], h: Header) -> list[str]:
    """Gives a struct's members' types, each slice as its two members.

    Args:
        members: The members' types.
        h:       The header the struct is from.

    Returns:
        The types, normalised.
    """
    out = []
    for m in members:
        c = canonical(m, h, h)
        s = re.fullmatch(r"slice<(.*)>", c)
        out += [s.group(1), "size_t"] if s else [c]
    return out


def main() -> int:
    """Compares the two headers the command line names.

    Returns:
        0 if they agree, 1 if not.
    """
    if len(sys.argv) != 3:
        print(__doc__.strip().split("\n\n")[-1], file=sys.stderr)
        return 2
    ffi, ours = (Header(preprocess(p)) for p in sys.argv[1:])
    problems = []
    for f in sorted(ffi.functions.keys() - ours.functions.keys()):
        problems.append(f"{f}: defined by libtcsxtce, not declared")
    for f in sorted(ours.functions.keys() - ffi.functions.keys()):
        problems.append(f"{f}: declared, not defined by libtcsxtce")
    for f in sorted(ffi.functions.keys() & ours.functions.keys()):
        (r1, p1), (r2, p2) = ffi.functions[f], ours.functions[f]
        a = [canonical(r1, ffi, ours)] + [canonical(p, ffi, ours) for p in p1]
        b = [canonical(r2, ours, ffi)] + [canonical(p, ours, ffi) for p in p2]
        if a != b:
            problems.append(f"{f}: libtcsxtce has {a[0]} ({', '.join(a[1:])}), "
                            f"the header {b[0]} ({', '.join(b[1:])})")
    names = {name(s, ffi): s for s in ffi.structs}
    for s in sorted(ours.structs):
        if s not in names or name(s, ours).startswith("slice<"):
            continue
        a, b = flat(ffi.structs[names[s]], ffi), flat(ours.structs[s], ours)
        if a != b:
            problems.append(f"struct {s}: libtcsxtce has {a}, the header {b}")
    for p in problems:
        print(f"tcsxtce.h: {p}", file=sys.stderr)
    if not problems:
        print(f"tcsxtce_h_check: {len(ours.functions)} functions and "
              f"{len([s for s in ours.structs if s in names])} structs agree "
              "with libtcsxtce")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())

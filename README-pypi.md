# tcsxtce-parse: reading XTCE

tcsxtce-parse is a Python library for OMG **XTCE** (XML Telemetric and
Command Exchange), the XML that describes a mission's commands and
telemetry. It reads XTCE documents, into a tree of Python objects, one
class for each type of the XTCE schema, or through typed callbacks, one
for each element type; writes and builds them; packs and unpacks a
mission's packets at run time, with no code generated for them; and
computes the digest of what a document means. It is operational code, run
aboard and in the mission operations center while a program initializes.

It is the Rust crate
[tcsxtce-parse](https://crates.io/crates/tcsxtce-parse), through an
extension module, so that Python reads XTCE exactly as Rust does: the
Python is only a bridge to the Rust.

This package has no parser. The parser, the `tcs-xtce` command, which
turns a mission's documents into the data structures and code that pack
and unpack its packets, in C/C++, Rust and Python, is a Rust program:
install it with `cargo install tcs-xtce` (the
[tcs-xtce crate](https://crates.io/crates/tcs-xtce)), or from the
repository's `.deb` and RPM packages.

What one language writes, any other reads, byte for byte. The packets are
bit-packed, so a field takes only the bits its encoding gives, and they
carry no field names or tags: two programs check that they were built
from the same definitions by comparing a digest of them, which every
language computes the same way.

> **Warning:** tcsxtce-parse is an alpha release. It is not fully tested,
> it is not feature complete, and it is subject to rapid change. Comments
> and contributions are encouraged, even at this stage: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues, and see
> [CONTRIBUTING.md](https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html)
> for how to send changes.

## Installing

```sh
pip install tcsxtce-parse
```

**PyPI publication is pending.** Until tcsxtce-parse is on PyPI, pip
answers `No matching distribution found`; the Python packages come with
tcs-xtce's `.deb` and RPM packages, from its
[GitHub releases](https://github.com/vomlehn/tcs-xtce/releases).

This installs the library, `tcsxtce_parse`, and
[tcsxtce](https://pypi.org/project/tcsxtce/), the packet runtime that the
generated Python code imports. It installs no commands. It needs Python
3.10 or later and nothing else from PyPI. Its wheels serve every Python
from 3.10 on; where there is no wheel for the platform, pip builds it from
source, which needs a Rust toolchain, libxml2's development files and
libclang (`libxml2-dev` and `libclang-dev` on Debian and Ubuntu,
`libxml2-devel` and `clang-devel` on Fedora and RHEL).

Every document is checked against OMG's XTCE 1.3 schema, with libxml2,
before it is read. A wheel carries the libxml2 it was built with, which
maturin copies into it, so libxml2 need not be installed to use one. The
schema it can't carry: OMG doesn't allow it to be shipped. Download it
once from <https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd> and
save it as `~/.local/share/tcs-xtcee/xtce-1.3.xsd`, or give
`Mission(..., schema_dir=...)` a directory holding it as `xtce-1.3.xsd`;
a document read without it is refused, saying so.

## Using it

Reading a document into a tree, and writing it:

```python
from tcsxtce_parse import Document

doc = Document.from_file("mission.xtce")
print(doc.root.name)
for item in doc.root.telemetry_meta_data.parameter_set.items:
    if item.name == "Parameter":
        print(item.value.name, item.value.parameter_type_ref)
doc.root.short_description = "Edited in Python"
with open("edited.xtce", "wb") as f:
    doc.write_to(f)
```

Reading it with typed callbacks: a handler's method for an element type,
named for the type in snake case as the Rust crate's
`tcsxtce_parse::handler::Observer` names it, is called with each element
of the type as it is made, children before their parents. A method the
handler lacks is a type it ignores, and an exception a method raises
stops the read and is raised from it:

```python
from tcsxtce_parse.handler import METHODS, parse_file

class Parameters:
    def parameter_type(self, p):
        print(p.name, p.parameter_type_ref)

root = parse_file("mission.xtce", Parameters())
print(len(METHODS), "element types")
```

The digest that programs built from the same documents compare:

```python
from tcsxtce_parse.digest import digest_file, digest_files

print(digest_file("mission.xtce"))
print(digest_files(["dt.xtce", "pus.xtce", "rover.xtce"]))
```

`xtce-digest mission.xtce`, a Rust command installed with `tcs-xtce`,
prints the same.

Generating code, with the parser, `tcs-xtce`, from the crate or the
packages:

```sh
tcs-xtce mission.xtce mission.py --lang python
tcs-xtce mission.xtce mission.h --lang c
tcs-xtce mission.xtce mission.rs --lang rust
```

What the generated code needs:

* **Python**: the `tcsxtce` package, which `pip install tcsxtce-parse`
  installs. A program that only uses the generated code can install
  `tcsxtce` alone.
* **C and C++**: the library `libtcsxtce` and its header `tcsxtce.h`,
  which are not on PyPI: the library is built from the
  [repository](https://github.com/vomlehn/tcs-xtce)'s `rust/tcsxtce-c`,
  the header is in its `cpp/include`, and tcs-xtce's tcsxtce `.deb` and
  RPM install both.
* **Rust**: the [tcsxtce crate](https://crates.io/crates/tcsxtce). The
  parser lays out the Rust it writes with **rustfmt**, which it does not
  bring with it: with `--lang rust` it stops with an error where `rustfmt`
  is not on `PATH`. A Rust toolchain from [rustup](https://rustup.rs) has
  it.

## Documentation

* [Getting started](https://vomlehn.github.io/tcs-xtce/docs/getting-started.html):
  installing tcs-xtce and a first program, step by step.
* [Troubleshooting](https://vomlehn.github.io/tcs-xtce/docs/troubleshooting.html):
  what goes wrong most often, and what to do about it.
* [The manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html):
  the command line, the generated code in each language, and every XTCE
  construct the parser supports.
* [Not implemented](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#not-implemented): every part of
  XTCE that tcs-xtce doesn't implement, ranked by priority.
* [Issues in the XTCE specifications](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html): where the
  documents that define XTCE say nothing, can be read more than one way or
  contradict each other, and how tcs-xtce reads each.
* [Issues with other XTCE implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html):
  where other tools that read XTCE depart from those documents.
* [Extensions to XTCE in other implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-extensions.html):
  what other tools that read XTCE add to it, and what tcs-xtce does with
  each.
* [The design](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce-design.html).
* [The repository](https://github.com/vomlehn/tcs-xtce), which also has
  tcs-xtcee, an XTCE editor, and tcsccsds, the CCSDS time codes.

## License

MIT or Apache-2.0, at your option.

## Deliverables

- **crates.io:**
  - `tcsxtce-parse`, which reads XTCE into a tree or by typed callbacks,
    and is the run-time codec and the digest (not yet published). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsxtce`, the same version: crates.io; Cargo fetches it.
    - `num-bigint`, `num-traits`, `regex-syntax` and `self_cell`:
      crates.io; Cargo fetches them.
- **rpm:**
  - `tcsxtce`, the operational code: `libtcsxtce` and `libtcsxtce-parse`,
    the C and C++ libraries, and their header `tcsxtce.h`; the `tcsxtce`
    and `tcsxtce_parse` Python packages; and tcsccsds's time codes (not yet
    published). Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless weak dependencies are off.
    - pkgconf: the distribution; suggested, not installed.
- **deb:**
  - `tcsxtce`, the operational code: `libtcsxtce` and `libtcsxtce-parse`,
    the C and C++ libraries, and their header `tcsxtce.h`; the `tcsxtce`
    and `tcsxtce_parse` Python packages; and tcsccsds's time codes (not yet
    published). Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless recommends are off.
    - pkgconf: the distribution; suggested, not installed.
- **PyPI:**
  - `tcsxtce-parse`, which reads XTCE into a tree or by typed callbacks,
    and is the run-time codec and the digest, as a bridge to the Rust
    crate (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - `tcsxtce` 0.8: PyPI; pip installs it.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, maturin: PyPI; pip fetches it.

## See also

* [tcsxtce](https://pypi.org/project/tcsxtce/): the packet runtime the
  generated codecs use.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcsxtce-parse is one of the TCS projects around it.


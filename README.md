# tcs-xtce: an XTCE parser, editor and packet runtime
Software tools for XTCE (XML Telemetric and Command Exchange): a parser
that turns a mission's XTCE definitions of commands and telemetry into the
data structures and code that pack and unpack them, in C/C++, Rust and
Python; an XTCE editor; and tcsxtce, the operational runtime the generated
code runs on, aboard and in the mission operations center. Made for space
applications, and as useful on the ground, such as for drones.

> **Warning:** tcs-xtce is an alpha release. It is not fully tested, it is
> not feature complete, and it is subject to rapid change. Comments and
> contributions are encouraged, even at this stage: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues, and see
> [CONTRIBUTING.md](https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html)
> for how to send changes.

Includes libraries that serialize and deserialize OMG **XTCE** (XML Telemetric and
Command Exchange) data into managed, preallocated buffers, in two layers:

* **XML binding**: typed data structures for the whole XTCE schema, with
  code that reads and writes XTCE documents. The code for all three
  languages is generated from the official schema, which is downloaded
  into `references/`.
* **Packet codecs**: `tcs-xtce` compiles one mission's XTCE document, or
  the several documents it is split across, as Yamcs loads them, into
  typed telemetry and command structs, with binary encoders and decoders
  for the packets it describes.

XTCE defines the data structures once, and the code generated for each
language exchanges them: what one language writes, any other reads, byte for
byte. The packets are bit-packed, so a field takes only the bits its encoding
gives, with none of the padding a language's own structures have; the
housekeeping example's status packet is 7 bytes, where the C structure is 40.
Packets carry no field names or tags. Instead, programs check that they were
built from the same definition by comparing digests, which every language
(Rust, C/C++ and Python) computes the same way, as does `xtce-digest`: the
sender sends its digest first, and the receiver checks it, which guarantees
that they agree on every field's type and order. That avoids the per-message cost
of self-describing formats: the same packet is 77 bytes as JSON and 29 as
Protocol Buffers.

What the generated code runs on, the packet runtime, and the digest
programs check each other with are a library of their own, `tcsxtce`, in
each language: the `tcsxtce` crate, the `tcsxtce` Python package, and for
C and C++ `libtcsxtce`, built from the crate by `rust/tcsxtce-c`. Reading
XTCE -- into a tree or by typed callbacks -- the digest and the run-time
codec are the `tcsxtce-parse` crate, and for C and C++ `libtcsxtce-parse`,
built from it by `rust/tcsxtce-parse-c`, which carries `libtcsxtce` too.
One header, `tcsxtce.h`, declares both C/C++ libraries. They are
operational code, run aboard and in the operations center, and are all of
tcs-xtce that is, with tcsccsds; the rest -- the Python XML binding, the
parser and the editor -- is software tools, which make what operational
code is built from. `categories.toml` puts each directory in its category, as
"Code categories" in
[tcs-helpers' README](https://github.com/vomlehn/tcs-helpers#code-categories)
defines them.

The full documentation is in `docs/`:
[`docs/tcs-xtce.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html)
(the code generator's manual, including every data structure and method),
[`docs/tcs-xtcee.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee.html)
(the editor's manual), [`docs/manual.rst`](https://vomlehn.github.io/tcs-xtce/docs/manual.html)
(what each manual covers), and the design and rationale of each,
[`docs/tcs-xtce-design.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce-design.html)
and [`docs/tcs-xtcee-design.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee-design.html),
which [`docs/design.rst`](https://vomlehn.github.io/tcs-xtce/docs/design.html)
lists; each is rendered to HTML beside it: see [See also](#see-also).
Two records go with them:
[`docs/xtce-issues.rst`](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html), where the documents that
define XTCE say nothing, can be read more than one way or contradict each
other, and how tcs-xtce reads each; and
[`docs/xtce-implementation-issues.rst`](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html),
where other tools that read XTCE, such as Yamcs and space_packet_parser,
depart from those documents, and how tcs-xtce reads a document written for
one of them.

Work is under way on integrating tcs-xtce with NASA's core Flight System (cFS)
and JPL's F´ (F Prime): generating cFS messages and F´ FPP from XTCE, or
reading their definitions into it, and dictionaries for their ground systems.
The plan, shared with [tcspecial](https://github.com/vomlehn/tcspecial) and
[tcslog](https://github.com/vomlehn/tcslog), is in tcspecial's
[`docs/third-party.rst`](https://vomlehn.github.io/tcspecial/docs/third-party.html).

> **Note:** integration with cFS and F´ is a work in progress. None of it is
> built yet, and the plan may change as it is.

| Directory     | Contents |
|---------------|----------|
| `references/` | Downloaded XTCE documents: `SpaceSystem.xsd`, `XTCE.pdf`, `VERSION`, plus `xml.xsd` and `catalog.xml` for offline validation |
| `rust/`       | `tcs-xtce` Rust crate, with the `tcs-xtce` command, the parser that compiles a mission's XTCE into packet codecs (`rust/src`, on the reader and model in `rust/tcsxtce-parse`), and `xtce-digest` (an MD5 digest of what an XTCE document means, to spot changes); and in `rust/tcsxtce/` the `tcsxtce` crate, the packet runtime that generated Rust uses |
| `cpp/`        | `tcsxtce.h`, the one header of the two C/C++ libraries, built from Rust: `libtcsxtce`, the packet runtime (`rust/tcsxtce-c`), and `libtcsxtce-parse` (`rust/tcsxtce-parse-c`), which reads XTCE into a tree of C structs or by typed callbacks, computes digests and is the run-time codec; and their C and C++ tests |
| `python/`     | Two Python distributions (3.10+), each only a bridge to a Rust crate through its extension module, with a `README-pypi.md` for its PyPI page: `tcsxtce`, the packet runtime that generated Python uses (`python/pyproject.toml`; the `tcsxtce` crate, through `tcsxtce._native`, from `rust/tcsxtce-python`), and `tcsxtce-parse` (the root `pyproject.toml`; the `tcsxtce-parse` crate, through `tcsxtce_parse._native`, from `rust/tcsxtce-parse-python`), whose `tcsxtce_parse` package reads XTCE into a tree or with typed callbacks, writes it, runs the run-time codec and computes the digest; its XML binding is generated from the XSD by `rust/tcs-xtce-binding` |
| `tests/`      | The demo mission, packet vectors and the cross-language checks; `make` generates the schema-coverage samples into `tests/samples/` |
| `editor/`     | `tcs-xtcee`, a graphical XTCE editor that keeps a document valid for its XTCE version (1.1, 1.2 or 1.3), its comments and layout as written, and converts between versions |
| `docs/`       | The manuals, `manual.rst`, `tcs-xtce.rst` and `tcs-xtcee.rst`, and the designs, `design.rst`, `tcs-xtce-design.rst` and `tcs-xtcee-design.rst` |
| `bin/`        | `install-tools`, which `make install-tools` runs: it installs what building, testing and packaging need, with apt-get or dnf |
| `examples/`   | Example XTCE files and a program per language that uses the code generated from them (start with `simple-string`) |

## Building

```sh
make              # fetch references if missing, generate, build, run all tests
make rust         # build the Rust crates alone, from the generated binding
make cpp          # build the C++ library and its tools alone
make python       # byte-compile the Python packages alone
make references   # re-check OMG and pull the latest XTCE documents
make generate     # regenerate the bindings after the schema or generator changes
make samples      # regenerate the schema-coverage samples in tests/samples/
make packets      # regenerate the demo mission's packet codecs
make editor       # build tcs-xtcee, the XTCE editor, generating the Rust
                  # binding it is built on first
make test         # per-language tests, the seven cross-language checks
                  # (cross, packet, stream, digest, float, bnum, ccsds), the
                  # editor's tests, the examples, the page and name checks,
                  # and the 80-column check
make examples     # build and run the examples in examples/
make html         # remake the HTML pages from their reStructuredText
make screenshots  # remake the editor manual's screenshots
make fmt-check    # verify Rust and Python formatting (Rust is also checked by
                  # every `make rust`)
make python-dist  # build the Python wheels and sdists into dist/, and try them
make wheel        # build tcs-xtce's wheel into build/wheel, for installing
make ccsds        # build tcsccsds, the CCSDS time codes: see ccsds/README.md
```

Plain `make` also checks the formatting and, in a git checkout, sets up
the commit hook. The generated bindings are not committed, so a fresh
clone runs `make` or `make generate` before anything is built from them;
`make editor` and the language targets do it themselves.

Requirements:

* git, make, `pkg-config` and binutils (`strip`, `ar`);
* `curl` and `xmllint`;
* Python 3.11+, with pip and venv (the Python packages themselves run on
  3.10); setuptools 77 or later, maturin 1.9 or later and twine for
  `make python-dist`, `make wheel` and installing and packaging, which
  build the Python without pip's isolated environment -- where the
  system's are older, `python3 -m venv --system-site-packages ~/tcs-venv`,
  `~/tcs-venv/bin/pip install 'setuptools>=77' 'maturin>=1.9' twine`, and
  `PYTHON=~/tcs-venv/bin/python3` on each make line;
* a Rust toolchain with `rustfmt`: the newest stable, which
  `rust-toolchain.toml` asks rustup for and `make test` holds it to,
  through tcs-helpers' `rust-current` -- run `rustup update stable` where
  it says a newer one is out. The editor needs 1.92 or later, which `make
  install-tools` checks;
* a C11 compiler, a C++23 compiler with `<expected>` (GCC 12 or later),
  and fontconfig's headers;
* clang, only for the examples' link-time optimized builds, which `make
  examples` makes beside the others where clang is installed, and `make
  size-report`, which compares their sizes; any clang no newer than the
  LLVM of rustc (`rustc -vV`), since rustc's own linker joins the two;
* `rst2html` (python3-docutils) and `pandoc` for the pages `make test`
  checks;
* a checkout of [tcs-helpers](https://github.com/vomlehn/tcs-helpers),
  0.14.0 or later, beside this one: `make test`'s page and name checks,
  installing and packaging all use it;
* the network, the first time: crates.io for every cargo build, omg.org
  for the references and the schemas the editor's tests use, and GitHub
  for the public documents `make samples-check` reads;
* podman, only for `make python-versions` and `make portable-packages`,
  and gh, only for `make publish-release`.

`make install-tools` installs all but the checkout, podman and gh with
apt-get or dnf, and says what it cannot install; `DRY_RUN=1` shows the
commands and runs none, and `PACKAGING=0` leaves out the packaging
tools. It is `bin/install-tools`, which a container can run as root too.
tcs-xtce needs nothing of TCSpecial's, and is used with it or on its own.

`references/Makefile` finds the latest version on the OMG specification page
(https://www.omg.org/spec/XTCE/) rather than hard-coding it. At the time of
writing that is XTCE 1.3, schema namespace
`http://www.omg.org/spec/XTCE/20250214`.

## Installing

Everything below installs under `/opt/tcs`, the tree the TCS packages
share: the `tcs-xtce`, `xtce-digest` and `tcs-xtcee` commands in
`bin/`, the C/C++
headers in `include/`, `libtcsxtce.so` and `libtcsxtce.a` with
`tcsxtce.pc`, `libtcsxtce-parse.so` and `libtcsxtce-parse.a` with
`tcsxtce-parse.pc` (and `tcsccsds.pc`, for the header-only time codes) in
`lib/`, and the Python packages `tcsxtce`, `tcsxtce_parse` and `tcsccsds`
in `lib/python3/site-packages/`.

**Packages.** `make deb` and `make rpm` (or `make packages`, both) build
two packages, version `<version>-1`, into `build/packages/`, since a
package with operational code holds nothing else: `tcsxtce`, the
operational code -- `libtcsxtce`, `libtcsxtce-parse` and their header
`tcsxtce.h`, the `tcsxtce` and `tcsxtce_parse` Python packages and
tcsccsds's time codes, with `tcsxtce.pc`, `tcsxtce-parse.pc` and
`tcsccsds.pc` -- and `tcs-xtce`, the software tools -- the commands --
with the documents and examples. `tcs-xtce` requires the `tcsxtce` built with it,
and `python3` 3.10 or later. The packages also put `/opt/tcs/bin` on
`PATH` and `/opt/tcs/lib/pkgconfig` on `PKG_CONFIG_PATH` for login
shells, tell the loader about `/opt/tcs/lib`, and put the Python packages
on `python3`'s path.

Installing and packaging use
[tcs-helpers](https://github.com/vomlehn/tcs-helpers), the packaging scripts
and make rules the TCS projects share, from a checkout of it beside this
one, so clone it there first (`make test`'s checks use it too). It is used
where it is, never installed; `TCS_HELPERS=<path>` names a checkout
elsewhere, and `make tcs-helpers` checks that it is there and new enough,
0.11.0 or later, which installing and packaging do first.

```sh
git clone https://github.com/vomlehn/tcs-helpers.git ../tcs-helpers
make install              # build the packages, install this system's
make install DRY_RUN=1    # show what install would do; change nothing
make uninstall            # remove the package
make uninstall DRY_RUN=1  # show what uninstall would do
```

`make install` builds both packages as you, and then installs the one
this system takes with its usual installer: the .deb with `apt-get` on
Debian and Ubuntu, the RPM with `dnf` (or `yum`) on Fedora and Red
Hat's, or with `zypper` on SUSE's, each of which installs what the
package depends on too. Only that step runs as root, under `sudo`, which
asks for your password then; `SUDO=<command>` names another, and none is
used when make runs as root. `make uninstall` removes the package with
the same installer. `DRY_RUN=1` has the installer show what it would do
-- `apt-get -s`, `dnf --assumeno`, `zypper --dry-run` -- without sudo,
changing nothing.

The system is known by the `ID` and `ID_LIKE` of `/etc/os-release`, not
by which tools it has. On one it does not know, `make install` says so
and stops; there, or to install the other kind, `PACKAGE_FORMAT=deb` or
`PACKAGE_FORMAT=rpm` chooses the kind, and `INSTALLER=<command>` the
installer (`apt-get`, `apt`, `dpkg`, `dnf`, `yum`, `zypper` or `rpm`).
If the kind it needs was not built, because `dpkg-deb` or `rpmbuild` is
missing, it says which to install; `make deb` and `make rpm` themselves
say so and carry on without the tool, so that `make packages` builds
what it can.

`/etc/profile.d` is read only by login shells, so `sudo`, cron and other
minimal environments do not see `/opt/tcs/bin`. To make `tcs-xtce`,
`xtce-digest` and `tcs-xtcee` available everywhere, link them into
`/usr/local/bin`:

```sh
sudo /opt/tcs/sbin/tcs-xtce-links             # make the links
sudo /opt/tcs/sbin/tcs-xtce-links --remove    # take them away again
```

`--dir DIR` links into another directory, such as `/opt/bin`. Only the
package's own programs are linked, and anything already there that is not
one of its links is left alone and named. Removing the package removes
the links from `/usr/local/bin` and `/opt/bin`; installing it never makes
them. After `make install`, `sudo make links` and `sudo make unlinks` do
the same (`LINKDIR` gives the directory).

**From the source tree.** Build as yourself first, `make && make editor &&
make wheel`, since root's `PATH` seldom has cargo and a build as root would
leave root's files in the tree; then `sudo make install-files` copies the
same files into place without a package, taking the editor and the wheel
as built, for development, which is what `make install` once did, but nothing outside `/opt/tcs`; `make install-files
PREFIX=$HOME` installs under your home instead, `DESTDIR` stages it, and
`make uninstall-files`, with the same variables, removes them. `make
install` takes neither variable, and stops if given one. `make stage`
copies into `build/stage/<package>/`, from which the packages are made.

`make install-files`, `make stage` and so the packages strip the
libraries they install: each `.so` of all a debugger needs (`strip
--strip-unneeded`), each `.a` of its debugging information (`strip
--strip-debug`). Give `STRIP=0`, as in `make packages STRIP=0`, to keep
everything as built.

The .deb also carries what Debian expects of every package, outside
`/opt/tcs` as the hooks are: `/usr/share/doc/tcs-xtce/copyright`, in
Debian's machine-readable format, and `changelog.Debian.gz`, both made as
the package is built from `LICENSE-MIT` and the version; lintian's
overrides in `/usr/share/lintian/overrides/tcs-xtce`; and a trigger that
has dpkg run `ldconfig` once the library is installed or removed. The RPM
says the same in its own `License`, `%changelog`, `%post` and `%postun`.
`make lint-packages` checks the packages that `make packages` built with
lintian and rpmlint, and their shell scripts with shellcheck. It skips,
in a line, any of the three that is not installed, and fails on any
finding that is not overridden; each override says why it is intended, in
`packaging/deb/tcs-xtce/lintian-overrides` and
`packaging/rpm/rpmlint.toml`.

**Python.** Three distributions, all libraries, which install no
commands: `tcsxtce-parse`, which reads XTCE; `tcsxtce`, the packet runtime
it depends on; and `tcsccsds`. The parser is not among them: the `tcs-xtce`
command is Rust, from the packages above or the crate.
`make python-dist` builds each as a wheel and an sdist in `dist/`, checks
them with twine and tries them, and `make python-versions` tries them on
each Python from 3.10 to 3.14, in containers. `pip install
--find-links dist dist/tcsxtce_parse-*.whl` installs the library that
reads XTCE and the runtime; `pip install ./python` and `pip install .`, in that order,
install them from the repository. None is on PyPI yet.

**Rust.** `cargo add tcs-xtce` (and `cargo add tcsccsds`); the crates
come from crates.io and nothing here installs them. `cargo install
tcs-xtce` installs the `tcs-xtce` and `xtce-digest` commands.

**C and C++.** With `/opt/tcs/lib/pkgconfig` on `PKG_CONFIG_PATH`, a
program that only runs generated codecs, as flight code does, links
`libtcsxtce`; one that reads XTCE, computes digests or runs the run-time
codec links `libtcsxtce-parse` alone, which carries `libtcsxtce` too:

```sh
cc  prog.c   $(pkg-config --cflags --libs tcsxtce)
cc  prog.c   $(pkg-config --cflags --libs tcsxtce-parse)
c++ prog.cpp $(pkg-config --cflags --libs tcsxtce-parse)
cc  prog.c   $(pkg-config --cflags --libs --static tcsxtce-parse)  # .a
```

`tcsxtce-parse.pc` names no other library: naming `libtcsxtce` too would
link a second copy of Rust's standard library into a static program.

## How it works

The binding generator, `rust/tcs-xtce-binding`, run by `make generate`,
makes every language's XML binding from the schema:

1. **Parse.** `xsd.rs` reads `SpaceSystem.xsd` into a
   language-neutral model and flattens type inheritance (`complexContent`
   extensions). XSD constructs it does not support raise an error, so schema
   changes cannot silently produce incomplete bindings.
2. **Bind.** `binding.rs` maps every complex type to a record with
   attribute, text, element and `<choice>` fields. It checks that one element
   of lookahead is enough to decode each content model, boxes fields that
   would otherwise make recursive types infinitely large, orders types by
   dependency, and picks a finite default for every required choice.
3. **Emit.** `emit_rust.rs` and `emit_rust_handler.rs` generate
   tcsxtce-parse's types, reader and typed callbacks; `emit_python.rs` and
   `emit_pyo3.rs` the Python classes and their conversions; and `emit_c.rs`
   the C binding of libtcsxtce-parse: its C structs and callback table,
   between the marker lines of `cpp/include/tcsxtce.h`, and the Rust of
   `rust/tcsxtce-parse-c` that makes them. Generated Rust is run through
   `rustfmt`, generated Python through `pyalign` (`rust/tcs-xtce-format`).
4. **Sample.** `sample.rs` generates documents that use every element of
   every type reachable from `<SpaceSystem>`, and every alternative of every
   choice (see `tests/samples/COVERAGE.txt`).

The tests check that:

* every sample validates against the official XSD (`xmllint`);
* each library round-trips every sample (deserialize, serialize, deserialize,
  then compare);
* the Rust, C (through the C tree) and Python outputs are
  **byte-identical**; and
* the serialized output also validates against the XSD.

### Type mapping

| XSD                                   | Rust             | C and C++ (`tcsxtce.h`) | Python           |
|---------------------------------------|------------------|-------------------------|------------------|
| complex type                          | `struct`         | `struct`                | `@dataclass`     |
| `<choice>`                            | `enum`           | `struct` of a `kind` and a pointer for each alternative | `@dataclass` (`name`, `value`) |
| enumeration                           | `enum`           | `int32_t` typedef and `XTCE_<TYPE>_<VALUE>` constants | `str` `Enum`     |
| optional element or attribute         | `Option<T>`      | `T*`, NULL when absent  | `Optional[T]`    |
| repeated element                      | `Vec<T>`         | `T*` and `size_t <name>_len` | `list[T]`        |
| recursive field                       | `Box<T>`         | `T*`                    | (plain reference) |
| `string`, dates, durations, `hexBinary`, unions | `String` | `char*`, NUL-terminated UTF-8 | `str`            |
| `boolean` / `long`, `integer` / `int` / `unsignedShort` / `double` | `bool` / `i64` / `i32` / `u16` / `f64` | `bool` / `int64_t` / `int32_t` / `uint16_t` / `double` | `bool` / `int` / `float` |

Type names match the schema (`SpaceSystemType`, `IntegerParameterType`, ...),
in C `xtce_` and the snake_case name (`xtce_space_system_type`), and field
names are the snake_case form of the XML names.

### Managed buffers

Rust and Python have a buffer type (`tcsxtce_parse::Buffer` in Rust,
`tcsxtce_parse.ManagedBuffer` in Python) that is preallocated (64 KiB by default) and
keeps its allocation between uses. A `Document` owns one input buffer and one
output buffer alongside the root `SpaceSystemType`:

* `load` and `read_from` copy the input into the input buffer and parse it
  in place; the Rust reader works on slices of that buffer and only
  copies data into the fields it fills;
* `serialize` writes into the output buffer and returns a borrowed view of
  it, without allocating a new buffer;
* both buffers are released when the `Document` is dropped, destroyed or
  garbage-collected (Python also has `close()` and `with`).

## Usage

Rust:

```rust
use tcsxtce_parse::{Document, SpaceSystemType};

let mut doc = Document::from_bytes(&std::fs::read("sat.xtce")?)?;
println!("{}", doc.root.name);
doc.root.short_description = Some("updated".into());
let bytes: &[u8] = doc.serialize()?;      // view into the managed buffer
```

C, with `libtcsxtce-parse`, which reads into a tree of C structs, one for
each element type, that the library frees:

```c
#include <tcsxtce.h>

xtce_parse_error err;
xtce_space_system_type* t = xtce_read(data, len, NULL, NULL, &err);
if (!t)
        fprintf(stderr, "line %zu: %s\n", err.line, err.message);
xtce_string_free(t->name);
t->name = xtce_string_new("Renamed");
xtce_xml* x = xtce_write(t, true, &err);  /* x->bytes, x->len */
xtce_xml_free(x);
xtce_tree_free(t);
```

Or by typed callbacks, one for each element type, each called with an
element's struct as it is made, children before their parents:

```c
static int on_parameter(void* ctx, const xtce_parameter_type* p) {
        printf("%s\n", p->name);
        return 0;                 /* a positive status stops reading */
}

xtce_observer obs = {0};
obs.parameter_type = on_parameter;
int status = xtce_observe(data, len, &obs, NULL, &err);
```

C++23 uses the same functions through the same header, with
`tcsxtce::Tree::read` and `read_file`, which give a `Tree` that frees
the tree, and `tcsxtce::write`, each returning a `std::expected` whose
error is a `tcsxtce::Error`, with the message, line and column:

```cpp
#include <tcsxtce.h>

auto out = tcsxtce::Tree::read(bytes).and_then(
        [](const tcsxtce::Tree& t) { return tcsxtce::write(*t); });
if (!out) std::cerr << out.error().message() << "\n";
```

Python:

```python
import tcsxtce_parse

doc = tcsxtce_parse.Document.from_file("sat.xtce")
doc.root.short_description = "updated"
with doc.serialize() as view:             # memoryview of the managed buffer
    sys.stdout.buffer.write(view)
```

Python, with typed callbacks, as Rust's `tcsxtce_parse::handler::Observer`
reads: a handler's method for an element type, named for the type in
snake case, is called with each element of the type as it is made, and a
method it lacks is a type it ignores:

```python
from tcsxtce_parse.handler import parse_file

class Parameters:
    def parameter_type(self, p):
        print(p.name, p.parameter_type_ref)

root = parse_file("sat.xtce", Parameters())   # and the tree, too
```

## Packet codecs

```sh
tcs-xtce mission.xtce mission.rs --lang rust
tcs-xtce mission.xtce mission.h  --lang c        # or --lang c++: same file
tcs-xtce mission.xtce mission.py --lang python
```

`tcs-xtce`, the parser, is a Rust program: the packages install it (see
[Installing](#installing)), as does `cargo install tcs-xtce`, and in a
checkout `make` builds it as `rust/target/release/tcs-xtce`, as does
`cargo build --release --bin tcs-xtce` in `rust/`. Running the generated Python
needs the `tcsxtce` runtime, from the packages or `make python-dist`.

`--lang c` and `--lang c++` write the same header, which compiles both as C11
and as C++. It includes only `tcsxtce.h`, whose functions `libtcsxtce`
defines (link with `-ltcsxtce -lm`, or `pkg-config --libs tcsxtce`),
allocates nothing, and reports errors as return codes.

For each concrete `SequenceContainer` and `MetaCommand`, this generates a
struct with `decode` and `encode` functions. Each inheritance tree also gets
a `<Root>Kind` type that decodes a packet into whichever container or
command it matches. Values fixed by restriction criteria or argument
assignments (such as an APID or opcode) are written automatically and are
not fields. Packets are encoded into managed buffers. A `Codec` owns an
input buffer and an output buffer, preallocated to the largest packet size.

```rust
let mut codec = Codec::for_packet::<demo::CCSDSPacketKind>();
codec.load(&frame);
if let demo::CCSDSPacketKind::Housekeeping(hk) = codec.decode::<demo::CCSDSPacketKind>()? {
    println!("{} degC", hk.temperature);
}
let wire = codec.encode(&demo::SetMode { mode: demo::ModeArgType::SCIENCE, ..Default::default() })?;
```

Supported features:

* every XTCE data type: integers (any size, every signed encoding and
  BCD; past 64 bits they are held with the bnum crate in Rust and with
  the `xtce_bn_` functions of `tcsxtce.h` in C and C++, which mirror it),
  floats (IEEE 754
  16 to 128 bits, MIL-STD-1750A, DEC, IBM, TI), strings in every
  character set, binary, enumerations, booleans, times, arrays and
  aggregates, in any bit and byte order, with valid ranges checked when
  encoding;
* polynomial, spline, math operation and context calibrators, also in
  aggregate members;
* container inheritance with comparisons and boolean expressions,
  included and repeated containers, locations from either end and from
  the next entry, include conditions, container sizes, parameter
  segments (repeated too), indirect entries, messages, and transform
  algorithms the application supplies;
* sizes and counts from other values, and error detection: CRCs,
  checksums, XOR and parity;
* commands, including containers from a `CommandContainerSet` and
  other meta-commands' containers, even whole commands;
* missions split across several documents, with one digest for the set;
* alarms, including the ones that depend on earlier samples, and
  `MathAlgorithm`s;
* fixed and variable frame streams, with frame synchronization, every
  PCM code including bi-phase, and custom streams that chain into them;
* custom algorithms, which the application supplies as functions.

tcsccsds, in `ccsds/`, is a separate library of CCSDS standards that XTCE
doesn't define, in the same four languages: so far the CUC, CDS, CCS and
ASCII time codes, and TAI and UTC with their leap seconds. See
[its README](https://vomlehn.github.io/tcs-xtce/ccsds/index.html).

> **Warning:** tcsccsds is an alpha release. It is not fully tested, it
> is not feature complete, and it is subject to rapid change. Until 1.0,
> any change to its API changes the minor version number (0.1 to 0.2), so
> a release that changes only the patch number never breaks code built
> against it. Feedback is welcome, even at this stage: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues.

See the manual for the exact list, and its
[Not implemented](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#not-implemented) section for every part
of XTCE that tcs-xtce doesn't implement. `tests/packet_check.sh` checks that
Rust, C, C++ and Python produce identical results on hand-built and
random packets.

## Behaviour and limitations

* The bindings follow XTCE 1.3 strictly. Documents written for older
  versions are rejected wherever the schema changed. For example, 1.3 no
  longer allows the `rangeAppliesToCalibrated` attribute, and
  `FixedValueEntry` now requires `sizeInBits`. Errors give the line number.
* Elements are matched by local name; the namespace URI is not checked.
* Values that the schema constrains only by patterns, ranges or `xs:key`
  are stored but not validated. Use `xmllint` with `references/catalog.xml`
  for full validation.
* Schema default values are not filled in: an attribute that was not
  present stays `None` / empty, so documents round-trip as written. The
  defaults appear in the generated documentation comments.
* Comments, processing instructions and attributes in other namespaces
  (such as `xsi:schemaLocation`) are not preserved. Doubles are written in
  their shortest round-trip form.
* `xs:integer` is stored as a 64-bit integer.

## Fixes

Faults fixed, by version, the newest first.

**0.8.2: a value set raw is read as its engineering value while packing.**
In 0.8.0 and 0.8.1, the run-time codec packing a packet read a value given
with `Store::set_raw` (`xtce_dyn_store_set_raw` in C, `set_raw` in C++ and
Python) as the raw number itself wherever it compared or used it, rather
than as the engineering value it encodes. So an IncludeCondition, a
ComparisonList or a ContainerRefEntry's condition that compared it with a
value, such as an enumeration's label, did not hold when it should have,
and the entry it guarded was silently left out: a command meant to be
`21 01 c8` was sent as `21 01`. A size or count read from such a value, or a
MathOperation using it, could be wrong in the same way, and a value an
ArgumentAssignment fixes, set raw, was refused even when it was the fixed
value. 0.8.2 reads such a value as the engineering value decoding the same
bits gives, unless a comparison asks for the raw value, and checks a fixed
value set raw against the raw value encoding the fixed value gives. Only
`tcsxtce-parse`, and what is built from it, changed: `tcs-xtce`,
`libtcsxtce-parse` and the Python `tcsxtce-parse` are 0.8.2 with it;
`tcsxtce` and `tcs-xtce-format` stay 0.8.1.

**0.8.2: algorithm outputs and validity are reported by their XTCE names.**
A silent wrong answer: in 0.8.1 and earlier, the run-time codec's
`Mission::derived` (`xtce_dyn_derived` in C, `derived` in C++ and Python)
reported each algorithm output by the identifier generated code gives its
parameter, not by the parameter's name, and `Mission::validity`
(`xtce_dyn_validity`, `validity`) did the same for each field. The two
differ where the name is reserved in generated code, such as `w`, `r`,
`value` or `len` (reported as `w_`, `r_`, `value_`, `len_`), or isn't in
snake case, such as `seqCount` or `W` (reported as `seq_count`, `w`, or a
longer name where two collide). An application that looked an output or
a field up by its XTCE name silently found nothing. 0.8.2 reports each by
its name as the document gives it, as the alarms already were; generated
code keeps its identifiers.

**0.8.2: generated Rust for a binary value with an alarm compiles.** In
0.8.1 and earlier, the Rust that `tcs-xtce` generated for a binary
parameter with an alarm did not compile (error E0507): it moved the value,
a `Vec<u8>` or fixed-capacity bytes, out of the packet to find its alarm's
level, rather than lending it. 0.8.2's `level_` and `watch_` functions
take a binary value as `&[u8]`, as they take a string as `&str`. The C and
Python it generates were not affected.

**0.8.2: a constant written INF is named in generated code.** In 0.8.1
and earlier, `tcs-xtce` stopped with a panic, "non-finite constant inf",
generating code for a document with an infinite constant, such as a
calibrator's coefficient or a comparison's value written `INF` or `-INF`,
which an XML Schema double allows. 0.8.2 writes the language's own name
for it: `f64::INFINITY` and `f64::NEG_INFINITY` in Rust, `INFINITY` and
`-INFINITY` from math.h in C and C++, and `float('inf')` and
`float('-inf')` in Python; a NaN is named likewise.

**0.8.2: a refused raw value keeps the one set before.** Data lost: in
0.8.1 and earlier, when `Store::set_raw` (`xtce_dyn_store_set_raw` in C,
`set_raw` in C++ and Python) refused a value, such as one of the wrong
kind, it also erased the raw value set before it, leaving none. 0.8.2
keeps the value set before, as a refused `Store::set` does.

## Incompatible changes

**0.8.1: the elementary functions are libm's unless asked otherwise.**
0.8.0 computed powers, logarithms and the trigonometric and hyperbolic
functions with CORE-MATH, correctly rounded, which is C, and so could not
be built for a target with no C library, such as
`wasm32-unknown-unknown`. 0.8.1 computes them with the `libm` crate, in
Rust, by default, so a value calibrated with one may differ from 0.8.0's
in its last bit. `--resolve-open calibration-precision:correctly-rounded`
asks for CORE-MATH's again; its code needs the runtime built with the
`coremath-c` feature (`tcsxtce`, `libtcsxtce`, the Python `tcsxtce` and
`tcsxtce-parse`), and fails to build, link or import without it.
`calibration-precision:reject` rejects a document that uses one. See
"Undefined 22" in the manual.

**0.8.0: the Python distribution tcs-xtce is tcsxtce-parse.** It reads
XTCE for programs that run aboard and in the operations center, and is
only a bridge to the Rust crate `tcsxtce-parse`, so it takes that crate's
operational name: the distribution `tcs-xtce` is now `tcsxtce-parse`, its
package `tcs_xtce` is `tcsxtce_parse`, and the packages install it with
`tcsxtce`, in the `tcsxtce` package. The digest, which was Python's own
in `tcsxtce.digest`, is the Rust one, through `tcsxtce_parse.digest`,
with the same functions and `checked_digest` besides. Reading with typed
callbacks is new: `tcsxtce_parse.handler`.

| Was                                | Now                                |
|------------------------------------|------------------------------------|
| `pip install tcs-xtce`             | `pip install tcsxtce-parse`        |
| `tcs_xtce`, `tcs_xtce.dynxtce`     | `tcsxtce_parse`, `tcsxtce_parse.dynxtce` |
| `tcsxtce.digest`                   | `tcsxtce_parse.digest`             |

**0.8.0: C and C++ read XTCE through `libtcsxtce-parse`.** The C++ XML
binding -- `libtcs-xtce`, `tcs-xtce.h`, the `tcs-xtce-*.hpp` headers and
`tcs-xtce.pc` -- the header-only `tcsxtce-digest.h`, and the run-time
codec's `libtcs-dynxtce` with `tcs-dynxtce.h` and `tcs-dynxtce.hpp` are
replaced by one library, `libtcsxtce-parse`, built from the Rust crate
`tcsxtce-parse` by `rust/tcsxtce-parse-c` and declared by `tcsxtce.h`,
which carries `libtcsxtce` too: link with `-ltcsxtce-parse`, as
`tcsxtce-parse.pc` says. A document is read into a tree of C structs
generated from the schema (`xtce_read`, `xtce_write`, `xtce_tree_free`)
or by typed callbacks (`xtce_observer`, `xtce_observe`), in place of
`xtce_document` and the C++ classes. The digest's functions keep their
names and how they are called, but for `xtce_digest_set` and
`xtce_digest_set_bytes`, which take an array of `xtce_bytes_ref`; their
errors are `xtce_parse_error`, and C++'s a `std::expected` of a
`tcsxtce::Error`. The
run-time codec's `tcs_dynxtce_` names are `xtce_dyn_`, its C++ classes
are gone. Each of its calls that can fail returns an
`xtce_dyn_result` by value, and `xtce_dyn_describe` writes its message,
allocating nothing; there is no per-thread last error. Lookups take an
optional buffer, `why`, for a failure's whole message, path included, and
`xtce_dyn_algorithm` gives the lengths of the name and kind it writes. C++
reaches it
through `tcsxtce.h` too, whose C++ part needs C++23: RAII classes
made by `make()` and calls that give `std::expected`. A C++ compiler
older than C++23 sees only the C declarations. The Python
binding generator,
`tcs_xtce.binding`, is gone: `rust/tcs-xtce-binding` generates every
binding.

**0.8.0: the C and C++ packet runtime is a library, `libtcsxtce`.** The
header-only `tcsxtce-packet.h` and `tcsxtce-bnum.h` are replaced by one
header, `tcsxtce.h`, for C and C++ alike, which declares the same
functions, types, constants and macros; their definitions are now Rust's,
the `tcsxtce` crate's, which `rust/tcsxtce-c` builds into `libtcsxtce.a`
and `libtcsxtce.so`. Code that `tcs-xtce` generated has to be generated
again, to include `tcsxtce.h`, and is linked with `-ltcsxtce -lm`, as
`tcsxtce.pc` says. The library is built without Rust's standard library
and allocates nothing, so it needs only the C and maths libraries,
statically linked or not, and no operating system. A function that
takes a buffer and its size is a macro of the same name over the
library's function, which takes the two as one argument. The reader and
the other objects that record an error through a pointer they hold are
passed as `xtce_pk_reader *` rather than `const xtce_pk_reader *`.  The
C++ class `xtce::bnum::Integer` of `tcsxtce-bnum.hpp` is gone, since the
header holds no code: C++ uses the `xtce_bn_` functions as C does.

**0.8.0: tcsxtce's frame and string types take a lifetime.** In the
Rust runtime, `ByteOrder`, `StringSpec`, `FrameSpec` and `FrameSync` now
borrow what they describe for a lifetime rather than for `'static`, so
that the run-time codec, tcs-dynxtce, can free a mission's memory. Code
that names one of them gives it a lifetime, `'static` for a constant;
code that `tcs-xtce` generated has to be generated again. C, C++ and
Python are unchanged.

**tcsccsds 0.3.1: tcsccsds holds no unsafe code.** The crate forbids
`unsafe`, and it refuses to build unless each of its public types is
`Send` and `Sync`, so that values can be handed to other threads and
shared between them. Its interface is unchanged.

**tcsccsds 0.3.0: tcs-ccsds is renamed tcsccsds.** Its time codes run
aboard and in the operations center, so it takes an operational name, as
tcsxtce did: the crate `tcs-ccsds` is now `tcsccsds`, the Python package
`tcs_ccsds` is `tcsccsds` (Python package version 0.3.0, the crate's),
the header `ccsds-time.h` is `tcsccsds-time.h`, and `tcs-ccsds.pc` is
`tcsccsds.pc`.
The functions, types and macros keep their names, `ccsds_` in C.

**0.7.0: the packet runtime is a library of its own, `tcsxtce`.** What
code that `tcs-xtce` generated runs on -- the packet runtime -- is
operational code, while the rest of tcs-xtce is software tools, and the
two are now named apart: a name that starts `tcs` and a letter is
operational code, one that starts `tcs-` or `tcs_` is not. Code that `tcs-xtce` generated has
to be generated again, and depends on the runtime rather than on
`tcs-xtce`.

| Was                                | Now                                |
|------------------------------------|------------------------------------|
| Rust `tcs_xtce::packet`, `buffer`, `digest`, `fixed`, `value` | crate `tcsxtce`: `tcsxtce::packet` and the rest (still re-exported by `tcs-xtce`) |
| Python `tcs_xtce.packet`, `tcs_xtce.digest` | `tcsxtce.packet`, `tcsxtce.digest` |
| `xtce-packet.h`                    | `tcsxtce-packet.h`                 |
| `xtce-bnum.h`, `xtce-bnum.hpp`     | `tcsxtce-bnum.h`, `tcsxtce-bnum.hpp` |
| `xtce.h`                           | `tcs-xtce.h`                       |
| `xtce-digest.h`                    | `tcsxtce-digest.h`                 |
| `xtce-buffer.hpp`, `xtce-xml.hpp`, `xtce-document.hpp`, `xtce-generated.hpp` | `tcs-xtce-buffer.hpp` and so on |
| `libxtce.a`, `libxtce.so`, `xtce.pc` | `libtcs-xtce.a`, `libtcs-xtce.so`, `tcs-xtce.pc` |

The C/C++ runtime has a pkg-config file of its own, `tcsxtce.pc`. The
functions, types and macros keep their names.

**0.6.0: OMG's documentation is no longer copied.** The generated code
describes each XTCE declaration in a line of its own, where it used to
carry the schema's documentation, which is OMG's and may not be
redistributed; versions 0.1.0 to 0.5.0 were withdrawn from crates.io
for that reason. Nothing the generated code does, and no name in it,
changed, so code using it needs no change.

**0.5.0: wide enumerations hold wide integers.** An enumeration whose
integer encoding has more than 64 bits now holds its value in the type a
wide integer of that encoding has, rather than a 64-bit one, so that raw
values no label lists survive decoding and re-encoding: in Rust a `u128`,
an `i128` or a bnum integer instead of `i64`, and in C and C++ the
`xtce-bnum.h` integer instead of `int64_t`, with label macros that are
`XTCE_BN_LIT` constants. Code using such an enumeration's value changes
with it; code that `tcs-xtce` generated has to be generated again. The
Rust runtime's `wide_to_i64`, which only that code used, is gone.
Enumerations on encodings of 64 bits or fewer are unchanged.

**0.4.0: the C and C++ headers were renamed.** They are no longer
in the directories `xtce/` and `ccsds/` but straight in the include
directory, each with its library's prefix, so that installed in a shared
`include/` none is mistaken for another library's, and `ccsds-time.h`
cannot shadow the system's `<time.h>`. Change each `#include` as below;
code that `tcs-xtce` generated has to be generated again.

| Was                  | Now                   |
|----------------------|-----------------------|
| `xtce/xtce.h`        | `xtce.h`              |
| `xtce/packet.h`      | `xtce-packet.h`       |
| `xtce/digest.h`      | `xtce-digest.h`       |
| `xtce/bnum.h`        | `xtce-bnum.h`         |
| `xtce/bnum.hpp`      | `xtce-bnum.hpp`       |
| `xtce/buffer.hpp`    | `xtce-buffer.hpp`     |
| `xtce/xml.hpp`       | `xtce-xml.hpp`        |
| `xtce/document.hpp`  | `xtce-document.hpp`   |
| `xtce/generated.hpp` | `xtce-generated.hpp`  |
| `ccsds/time.h`       | `ccsds-time.h`        |

The functions, types and macros in them keep their names.

## Contributing

This is an alpha release: it is not fully tested and not feature
complete. Comments and collaborators are very welcome. See
[CONTRIBUTING.md](https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html)
for how to report problems, ask for XTCE features, and build, test and send
changes.

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcs-xtce/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcs-xtce/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.
This covers all of it: the generator, the Rust crate, the C/C++ library,
the Python package and the editor.

Each package lists the Rust crates compiled into what it installs, with
their licences and the notices those require: tcs-xtce's programs in
`/opt/tcs/share/doc/tcs-xtce/THIRD-PARTY-NOTICES`, and tcsxtce's
libraries and Python extension modules in
`/opt/tcs/share/doc/tcsxtce/THIRD-PARTY-NOTICES`.

tcs-xtcee, the editor, is built with [Slint](https://slint.dev), under its
royalty-free licence for desktop applications, which asks for this
attribution:

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Deliverables

- **crates.io:**
  - [`tcsxtce`](https://crates.io/crates/tcsxtce), the runtime that packs
    and unpacks the packets of generated Rust, and that the C, C++ and
    Python runtimes bridge to. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `bnum` and `libm`: crates.io; Cargo fetches them. With the
      `coremath-c` feature, `core-math` too, which compiles C, and so
      needs a C compiler and a C library.
  - [`tcsxtce-parse`](https://crates.io/crates/tcsxtce-parse), which reads
    XTCE into a tree or by typed callbacks, and is the run-time codec and
    the digest.
    Its tests and examples come as source, for reference: they read
    documents the package leaves out, so they build only in a checkout of
    the repository.
    Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsxtce`, the version it names exactly: crates.io; Cargo fetches
      it.
    - `num-bigint`, `num-traits`, `regex-syntax` and `self_cell`:
      crates.io; Cargo fetches them.
  - [`tcs-xtce-format`](https://crates.io/crates/tcs-xtce-format), which
    lays out the C and Python that `tcs-xtce` generates, and `pyalign`,
    which checks hand-written Python against the same layout. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `fancy-regex`, `rustpython-ruff_python_ast`,
      `rustpython-ruff_python_parser`, `rustpython-ruff_text_size`,
      `unicode-ident` and `which`: crates.io; Cargo fetches them.
    - rustfmt: [rustup](https://rustup.rs) or the system; not supplied.
  - [`tcs-xtce`](https://crates.io/crates/tcs-xtce), the parser: the
    `tcs-xtce` command, which generates Rust, C/C++ and Python packet
    definitions, and `xtce-digest`.
    Its tests and examples come as source, for reference: they read
    documents the package leaves out, so they build only in a checkout of
    the repository.
    Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsxtce`, `tcsxtce-parse` and `tcs-xtce-format`, the versions it
      names exactly: crates.io; Cargo fetches them.
    - `clap`, `num-bigint` and `num-traits`: crates.io; Cargo fetches
      them.
    - rustfmt, for `--lang rust`: [rustup](https://rustup.rs) or the
      system; not supplied.
  - [`tcsccsds`](https://crates.io/crates/tcsccsds), CCSDS CUC and CDS time
    codes, with TAI and UTC, in Rust. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
- **rpm:**
  - `tcsxtce`, the operational code: `libtcsxtce` and `libtcsxtce-parse`,
    the C and C++ libraries, and their header `tcsxtce.h`; the `tcsxtce`
    and `tcsxtce_parse` Python packages; and tcsccsds's time codes (not yet
    published). Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless weak dependencies are off.
    - pkgconf: the distribution; suggested, not installed.
  - `tcs-xtce`, the tools: the `tcs-xtce` parser, `xtce-digest` and the
    `tcs-xtcee` editor, the documents and examples (not yet published).
    Needs:
    - `tcsxtce`, the same version: built with it; installed with it.
    - Python 3.10 or later: the distribution; installed with it.
    - the editor's display libraries (xkbcommon, X11 or Wayland, EGL,
      OpenGL, D-Bus): the distribution; installed with it.
    - curl, for the editor's downloads of OMG's schemas: the distribution;
      installed with it.
    - rustfmt and pkgconf: the distribution; suggested, not installed.
- **deb:**
  - `tcsxtce`, the operational code: `libtcsxtce` and `libtcsxtce-parse`,
    the C and C++ libraries, and their header `tcsxtce.h`; the `tcsxtce`
    and `tcsxtce_parse` Python packages; and tcsccsds's time codes (not yet
    published). Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless recommends are off.
    - pkgconf: the distribution; suggested, not installed.
  - `tcs-xtce`, the tools: the `tcs-xtce` parser, `xtce-digest` and the
    `tcs-xtcee` editor, the documents and examples (not yet published).
    Needs:
    - `tcsxtce`, the same version: built with it; installed with it.
    - Python 3.10 or later: the distribution; installed with it.
    - the editor's display libraries (xkbcommon, X11 or Wayland, EGL,
      OpenGL, D-Bus): the distribution; installed with it.
    - curl, for the editor's downloads of OMG's schemas: the distribution;
      installed with it.
    - rustfmt and pkgconf: the distribution; suggested, not installed.
- **PyPI:**
  - `tcsxtce-parse`, which reads XTCE into a tree or by typed callbacks,
    and is the run-time codec and the digest, as a bridge to the Rust
    crate (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - `tcsxtce` 0.8: PyPI; pip installs it.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, maturin: PyPI; pip fetches it.
  - `tcsxtce`, the runtime that packs and unpacks the packets of generated
    Python, as a bridge to the Rust crate (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, maturin: PyPI; pip fetches it.
  - `tcsccsds`, CCSDS CUC and CDS time codes, with TAI and UTC, in Python
    (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.

## See also

* [The tcs-xtce manuals](https://vomlehn.github.io/tcs-xtce/docs/manual.html):
  what each manual covers.
* [The tcs-xtce manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html):
  the code generator, every data structure and method, and the packet
  codecs.
* [The tcs-xtcee manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee.html):
  the XTCE editor.
* [Not implemented](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#not-implemented): every part of
  XTCE that tcs-xtce doesn't implement.
* [Issues in the XTCE specifications](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html): where the
  documents that define XTCE say nothing, can be read more than one way or
  contradict each other, and how tcs-xtce reads each.
* [Issues with other XTCE implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html):
  where other tools that read XTCE depart from those documents, and how
  tcs-xtce reads a document written for one of them.
* [The tcs-xtce design](https://vomlehn.github.io/tcs-xtce/docs/design.html):
  the design and its rationale.
* [The examples](https://vomlehn.github.io/tcs-xtce/examples/index.html):
  what each example shows, and how to build and run it.
* [The Rust crate on crates.io](https://crates.io/crates/tcs-xtce):
  `cargo add tcs-xtce`.
* [tcsxtce](https://crates.io/crates/tcsxtce): the packet runtime the
  generated codecs and the tcs-xtce crate use.
* The package pages, as crates.io and PyPI show them:
  [tcsccsds](https://vomlehn.github.io/tcs-xtce/ccsds/index.html) (crate),
  [tcsxtce-parse](https://vomlehn.github.io/tcs-xtce/README-pypi.html),
  [tcsxtce](https://vomlehn.github.io/tcs-xtce/python/README-pypi.html)
  and
  [tcsccsds](https://vomlehn.github.io/tcs-xtce/ccsds/python/README-pypi.html)
  (PyPI), and of the crate not yet on crates.io,
  [tcsxtce-parse](https://vomlehn.github.io/tcs-xtce/rust/tcsxtce-parse/index.html),
  which reads XTCE, and is the run-time codec and the digest.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcs-xtce is one of the TCS projects around it.

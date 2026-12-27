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

**Start here:** [Getting started](https://vomlehn.github.io/tcs-xtce/docs/getting-started.html)
walks through installing tcs-xtce and a first program, in Python, C, C++
and Rust, step by step. When something goes wrong,
[Troubleshooting](https://vomlehn.github.io/tcs-xtce/docs/troubleshooting.html)
lists what goes wrong most often and what to do about it.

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

XTCE defines the layout of the data once, and the code generated for each
language holds it in that language's own data structures, encoding to and
decoding from the layout: what one language writes, any other reads, byte for
byte. The packets are bit-packed, so a field takes only the bits its encoding
gives, with none of the padding a language's own structures have; the
housekeeping example's status packet is 7 bytes, where the C structure is 40.
Packets carry no field names or tags. Instead, programs check that they were
built from the same definition by comparing digests, which every language
(Rust, C/C++ and Python) computes the same way, as does `xtce-digest`: the
sender sends its digest first, and the receiver checks it, which guarantees
that they agree on every field's type and order. That avoids the per-message
cost of self-describing formats: the same packet is 77 bytes as JSON and 29 as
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
[`docs/getting-started.rst`](https://vomlehn.github.io/tcs-xtce/docs/getting-started.html)
and
[`docs/troubleshooting.rst`](https://vomlehn.github.io/tcs-xtce/docs/troubleshooting.html),
[`docs/tcs-xtce.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html)
(the code generator's manual, including every data structure and method),
[`docs/tcs-xtcee.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee.html)
(the editor's manual), [`docs/manual.rst`](https://vomlehn.github.io/tcs-xtce/docs/manual.html)
(what each manual covers), and the design and rationale of each,
[`docs/tcs-xtce-design.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce-design.html)
and [`docs/tcs-xtcee-design.rst`](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee-design.html),
which [`docs/design.rst`](https://vomlehn.github.io/tcs-xtce/docs/design.html)
lists; each is rendered to HTML beside it: see [See also](#see-also).
Three records go with them:
[`docs/xtce-issues.rst`](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html), where the documents that
define XTCE say nothing, can be read more than one way or contradict each
other, and how tcs-xtce reads each; and
[`docs/xtce-implementation-issues.rst`](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html),
where other tools that read XTCE, such as Yamcs and space_packet_parser,
depart from those documents; and
[`docs/xtce-extensions.rst`](https://vomlehn.github.io/tcs-xtce/docs/xtce-extensions.html),
the extensions those tools make to XTCE, and what tcs-xtce does with each.

Work is under way on integrating tcs-xtce with NASA's core Flight System (cFS)
and JPL's F´ (F Prime): generating cFS messages and F´ FPP from XTCE, or
reading their definitions into it, and dictionaries for their ground systems.
The plan, shared with [tcspecial](https://github.com/vomlehn/tcspecial) and
[tcslog](https://github.com/vomlehn/tcslog), is in tcspecial's
[`docs/third-party.rst`](https://vomlehn.github.io/tcspecial/docs/third-party.html).

> **Note:** integration with cFS and F´ is a work in progress. None of it is
> built yet, and the plan may change as it is.

**The repository's directories**

<dl id="directories">

<dt><code>references/</code></dt>
<dd>

Downloaded XTCE documents: `SpaceSystem.xsd`, `XTCE.pdf`, `VERSION`, plus
`xml.xsd` and `catalog.xml` for offline validation

</dd>

<dt><code>rust/</code></dt>
<dd>

`tcs-xtce` Rust crate, with the `tcs-xtce` command, the parser that compiles a
mission's XTCE into packet codecs (`rust/src`, on the reader and model in
`rust/tcsxtce-parse`), and `xtce-digest` (a SHA-256 digest of what an XTCE
document means, to spot changes); and in `rust/tcsxtce/` the `tcsxtce` crate,
the packet runtime that generated Rust uses

</dd>

<dt><code>cpp/</code></dt>
<dd>

`tcsxtce.h`, the one header of the two C/C++ libraries, built from Rust:
`libtcsxtce`, the packet runtime (`rust/tcsxtce-c`), and `libtcsxtce-parse`
(`rust/tcsxtce-parse-c`), which reads XTCE into a tree of C structs or by
typed callbacks, computes digests and is the run-time codec; and their C and
C++ tests

</dd>

<dt><code>python/</code></dt>
<dd>

Two Python distributions (3.10+), each only a bridge to a Rust crate through
its extension module, with a `README-pypi.md` for its PyPI page: `tcsxtce`,
the packet runtime that generated Python uses (`python/pyproject.toml`; the
`tcsxtce` crate, through `tcsxtce._native`, from `rust/tcsxtce-python`), and
`tcsxtce-parse` (the root `pyproject.toml`; the `tcsxtce-parse` crate, through
`tcsxtce_parse._native`, from `rust/tcsxtce-parse-python`), whose
`tcsxtce_parse` package reads XTCE into a tree or with typed callbacks, writes
it, runs the run-time codec and computes the digest; its XML binding is
generated from the XSD by `rust/tcs-xtce-binding`

</dd>

<dt><code>tests/</code></dt>
<dd>

The demo mission, packet vectors and the cross-language checks; `make`
generates the schema-coverage samples into `tests/samples/`

</dd>

<dt><code>editor/</code></dt>
<dd>

`tcs-xtcee`, a graphical XTCE editor that keeps a document valid for its XTCE
version (1.2 or 1.3), its comments and layout as written, and converts
between them

</dd>

<dt><code>docs/</code></dt>
<dd>

The manuals, `manual.rst`, `tcs-xtce.rst` and `tcs-xtcee.rst`, and the
designs, `design.rst`, `tcs-xtce-design.rst` and `tcs-xtcee-design.rst`

</dd>

<dt><code>bin/</code></dt>
<dd>

`install-tools`, which `make install-tools` runs: it installs what building,
testing and packaging need, with apt-get or dnf

</dd>

<dt><code>examples/</code></dt>
<dd>

Example XTCE files and a program per language that uses the code generated
from them (start with `simple-string`)

</dd>

</dl>

## Installation

[Installing](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#installing)
in the manual says what each way gives and where it puts it, and
[Getting started](https://vomlehn.github.io/tcs-xtce/docs/getting-started.html)
walks through it. In short:

* **Every language**, on Ubuntu 22.04 or later, Debian 12 or later or a
  current Fedora, on x86-64: download the two packages of the latest
  [release](https://github.com/vomlehn/tcs-xtce/releases), `tcsxtce` and
  `tcs-xtce`, and install them together, then log in again:

  ```sh
  sudo apt install ./tcsxtce_<version>-1_amd64.deb ./tcs-xtce_<version>-1_amd64.deb
  sudo dnf install ./tcsxtce-<version>-1.x86_64.rpm ./tcs-xtce-<version>-1.x86_64.rpm
  ```

  Then check the installation, which takes a few seconds and needs no
  `sudo`; it prints `ok:` or `FAIL:` for each check, and exits 0 if
  all passed:

  ```sh
  /opt/tcs/libexec/check/tcs-xtce
  ```

* **Rust alone**, from crates.io:

  ```sh
  cargo install tcs-xtce          # the tcs-xtce and xtce-digest commands
  cargo add tcsxtce@=<version>    # the runtime, at tcs-xtce's version
  ```

The Python packages come with the `tcsxtce` package. `pip install
tcsxtce-parse` and `pip install tcsxtce` will install them once they are
on PyPI; PyPI publication is pending.

## Generating code: packet codecs

```sh
tcs-xtce mission.xtce mission.rs --lang rust
tcs-xtce mission.xtce mission.h  --lang c        # or --lang c++: same file
tcs-xtce mission.xtce mission.py --lang python
```

`tcs-xtce`, the parser, is a Rust program: the packages install it (see
[Installation](#installation)), as does `cargo install tcs-xtce`, and in a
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

* every XTCE data type: integers (up to 128 bits, every signed encoding
  and BCD; past 64 bits they are Rust's `u128` and `i128`, and
  `tcsxtce.h`'s `xtce_u128` and `xtce_i128` in C and C++),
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
* custom algorithms, which the application supplies as functions;
* conformance to XTCE: where XTCE is undefined, incomplete, ambiguous or
  contradictory, the most restrictive reading by default, with options
  for others (see [Conformance to
  XTCE](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#conformance-to-xtce)).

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

## Reading and writing XTCE documents

The XML binding reads a whole XTCE document into typed data structures,
and writes it back. Rust:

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

The binding follows XTCE 1.3 strictly, and keeps a document as written:
[Behaviour](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#behaviour)
in the manual says what it checks and what it doesn't keep.

## Building

Building tcs-xtce yourself is for working on it.
[Building and testing](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#building-and-testing)
in the manual lists what it needs and every way of building, installing
and packaging; `make help` lists every target. In short, with
[tcs-helpers](https://github.com/vomlehn/tcs-helpers) beside this
checkout:

```sh
git clone https://github.com/vomlehn/tcs-helpers.git ../tcs-helpers
make install-tools    # what building needs, with apt-get or dnf
make                  # generate, build every language, and run every test
```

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

Table: XSD types in each language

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

## Contributing

This is an alpha release: it is not fully tested and not feature
complete. Comments and collaborators are very welcome. See
[CONTRIBUTING.md](https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html)
for how to report problems, ask for XTCE features, and build, test and send
changes. What each version changed is in
[CHANGELOG.md](https://vomlehn.github.io/tcs-xtce/CHANGELOG.html).

## License

Licensed under either of the Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/vomlehn/tcs-xtce/blob/main/LICENSE-APACHE)
or <http://www.apache.org/licenses/LICENSE-2.0>) or the MIT license
([LICENSE-MIT](https://github.com/vomlehn/tcs-xtce/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>), at your option.
This covers all of it: the generator, the Rust crate, the C/C++ library,
the Python package and the editor.

Each package lists the Rust crates compiled into what it installs, with
their licenses and the notices those require: tcs-xtce's programs in
`/opt/tcs/share/doc/tcs-xtce/THIRD-PARTY-NOTICES`, and tcsxtce's
libraries and Python extension modules in
`/opt/tcs/share/doc/tcsxtce/THIRD-PARTY-NOTICES`.

tcs-xtcee, the editor, is built with [Slint](https://slint.dev), under its
royalty-free license for desktop applications, which asks for this
attribution:

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

## Fixes

Faults fixed, by version, the newest first.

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

## Deliverables

- **crates.io:**
  - [`tcsxtce`](https://crates.io/crates/tcsxtce), the runtime that packs
    and unpacks the packets of generated Rust, and that the C, C++ and
    Python runtimes bridge to. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `libm`: crates.io; Cargo fetches it. With the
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
    - `num-bigint`, `num-traits`, `regex-syntax`, `self_cell` and
      `tcsxtce-validate`: crates.io; Cargo fetches them.
    - libxml2 2.9 or later, with its development files, and libclang, to
      build: the distribution (`libxml2-dev` and `libclang-dev`, or
      `libxml2-devel` and `clang-devel`); not supplied. libxml2 itself is
      needed to run too.
    - OMG's XTCE 1.3 schema, which every document is checked against
      before it is read: [OMG](https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd);
      not supplied, since OMG doesn't allow it to be shipped. Save it as
      `~/.local/share/tcs-xtcee/xtce-1.3.xsd`, or name its directory with
      `--schema-dir` ([Finding OMG's schema](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#finding-omg-s-schema)).
  - [`tcsxtce-validate`](https://crates.io/crates/tcsxtce-validate), which
    checks a document against an XML schema with libxml2 for
    `tcsxtce-parse`. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `libxml` and `pkg-config`: crates.io; Cargo fetches them.
    - libxml2 2.9 or later, with its development files, and libclang, to
      build: the distribution (`libxml2-dev` and `libclang-dev`, or
      `libxml2-devel` and `clang-devel`); not supplied. libxml2 itself is
      needed to run too.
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
    - libxml2 2.9 or later, with its development files, and libclang, to
      build: the distribution (`libxml2-dev` and `libclang-dev`, or
      `libxml2-devel` and `clang-devel`); not supplied. libxml2 itself is
      needed to run too.
    - OMG's XTCE 1.3 schema, which every document is checked against
      before it is read: [OMG](https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd);
      not supplied, since OMG doesn't allow it to be shipped. Save it as
      `~/.local/share/tcs-xtcee/xtce-1.3.xsd`, or name its directory with
      `--schema-dir` ([Finding OMG's schema](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#finding-omg-s-schema)).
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
    - libxml2, which reading XTCE checks documents with: the
      distribution; installed with it.
    - libxml2's development files (`libxml2-devel`), to link a C or C++ program
      with `libtcsxtce-parse`, whose `pkg-config` file names libxml2:
      the distribution; not installed.
    - OMG's XTCE 1.3 schema, which reading XTCE checks every document
      against: [OMG](https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd);
      not supplied, since OMG doesn't allow it to be shipped. Save it as
      `~/.local/share/tcs-xtcee/xtce-1.3.xsd`; the editor offers to
      download it.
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
    - libxml2, which reading XTCE checks documents with: the
      distribution; installed with it.
    - libxml2's development files (`libxml2-dev`), to link a C or C++ program
      with `libtcsxtce-parse`, whose `pkg-config` file names libxml2:
      the distribution; not installed.
    - OMG's XTCE 1.3 schema, which reading XTCE checks every document
      against: [OMG](https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd);
      not supplied, since OMG doesn't allow it to be shipped. Save it as
      `~/.local/share/tcs-xtcee/xtce-1.3.xsd`; the editor offers to
      download it.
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
    - libxml2, which it checks documents with: bundled in the wheel.
    - OMG's XTCE 1.3 schema, which reading XTCE checks every document
      against: [OMG](https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd);
      not supplied, since OMG doesn't allow it to be shipped. Save it as
      `~/.local/share/tcs-xtcee/xtce-1.3.xsd`.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, libxml2 2.9 or later with its development
      files, and libclang: the distribution; not supplied.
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

* [Getting started](https://vomlehn.github.io/tcs-xtce/docs/getting-started.html):
  installing tcs-xtce and a first program, step by step.
* [Troubleshooting](https://vomlehn.github.io/tcs-xtce/docs/troubleshooting.html):
  what goes wrong most often, and what to do about it.
* [The tcs-xtce manuals](https://vomlehn.github.io/tcs-xtce/docs/manual.html):
  what each manual covers.
* [The tcs-xtce manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html):
  the code generator, every data structure and method, and the packet
  codecs.
* [The tcs-xtcee manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtcee.html):
  the XTCE editor.
* [Not implemented](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#not-implemented): every part of
  XTCE that tcs-xtce doesn't implement, ranked by priority.
* [Issues in the XTCE specifications](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html): where the
  documents that define XTCE say nothing, can be read more than one way or
  contradict each other, and how tcs-xtce reads each.
* [Differences between XTCE versions](https://vomlehn.github.io/tcs-xtce/docs/xtce-version-differences.html):
  where XTCE 1.2 and 1.3 differ, and what each difference means for
  reading a 1.2 document.
* [Issues with other XTCE implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html):
  where other tools that read XTCE depart from those documents.
* [Extensions to XTCE in other implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-extensions.html):
  what other tools that read XTCE add to it, and what tcs-xtce does with
  each.
* [The tcs-xtce design](https://vomlehn.github.io/tcs-xtce/docs/design.html):
  the design and its rationale.
* [The change log](https://vomlehn.github.io/tcs-xtce/CHANGELOG.html):
  what each version changed, and what is changed since the last.
* [The examples](https://vomlehn.github.io/tcs-xtce/examples/index.html):
  what each example shows, and how to build and run it.
* [The tcs-xtce crate on crates.io](https://crates.io/crates/tcs-xtce):
  `cargo install tcs-xtce` installs the commands.
* [tcsxtce](https://crates.io/crates/tcsxtce): the packet runtime the
  generated codecs and the tcs-xtce crate use.
* The package pages, as crates.io and PyPI show them:
  [tcsccsds](https://vomlehn.github.io/tcs-xtce/ccsds/index.html) (crate),
  [tcsxtce-parse](https://vomlehn.github.io/tcs-xtce/README-pypi.html),
  [tcsxtce](https://vomlehn.github.io/tcs-xtce/python/README-pypi.html)
  and
  [tcsccsds](https://vomlehn.github.io/tcs-xtce/ccsds/python/README-pypi.html)
  (PyPI), and
  [tcsxtce-parse](https://vomlehn.github.io/tcs-xtce/rust/tcsxtce-parse/index.html)
  (crate), which reads XTCE, and is the run-time codec and the digest.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcs-xtce is one of the TCS projects around it.

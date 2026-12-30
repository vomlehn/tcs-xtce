# tcsxtce-parse

Reads OMG XTCE documents, and what is built on reading them: the
resolved model of a mission's packets, a run-time codec that packs and
unpacks those packets with values held dynamically, and the digest of
what a document means. It is operational code, used while a program
initializes: reading allocates memory, and nothing here is meant for a
loop that must not.

A vehicle that only packs and unpacks the packets whose definitions
tcs-xtce generated needs only [tcsxtce](https://crates.io/crates/tcsxtce),
the packet runtime, and need not carry this crate.

> **Warning:** tcsxtce-parse is an alpha release. It is not fully tested,
> it is not feature complete, and it is subject to rapid change. Until
> 1.0, any change to its API changes the minor version number. It isn't on
> crates.io yet. Feedback is welcome: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues.

## What it does

* Reads an XTCE 1.3 document in two ways: by typed callbacks, one for each
  element type (`handler::Handler`, or `handler::Observer` to see each
  element as it is made), or into a tree of a Rust type for each schema
  type (`Document`, which `handler::Tree` builds). It writes the tree back
  as XML too.
* Resolves a mission's documents into the model of its packets (`compile`,
  `model`), resolving what XTCE leaves open as `--resolve-open` says, and
  writes the model as canonical text (`dump`).
* Packs and unpacks packets at run time (`dynxtce`), for tools that are
  given their XTCE when they run, where generating code beforehand isn't
  possible. The same packets come out as from the definitions tcs-xtce
  generates.
* Computes the SHA-256 digest of what a document, or a set of documents,
  means (`digest`), which two programs compare to check that they were
  built from the same XTCE.

C, C++ and Python use it through bridges to this crate, not code of
their own. For C and C++, `libtcsxtce-parse`, built by
`rust/tcsxtce-parse-c` and declared by `cpp/include/tcsxtce.h`, gives the
tree as generated C structs, the typed callbacks as a table of function
pointers, the digest and the run-time codec. Python's is the
`tcsxtce-parse` distribution: its package, `tcsxtce_parse`, is this
crate through an extension module, with the same tree, typed callbacks
(`tcsxtce_parse.handler`), run-time codec (`tcsxtce_parse.dynxtce`) and
digest (`tcsxtce_parse.digest`).

## Threads

Everything here is `Send` and `Sync`, and the crate has no `unsafe`
code. A document, a resolved model and a run-time `Mission` are only
read once they are built, so they can be shared between threads as an
`Arc` with no lock.

### Sharing the codec between threads

A `Mission`, and every store, scratch, monitor, deframer, handle and type
made from it, is `Send` and `Sync`. One mission can be shared between
threads, as an `Arc<Mission>`, and packed and unpacked from all of them
at once, each thread with a `Store` and `Scratch` of its own, or sharing
a store behind a `Mutex`. Once the mission is read its model is only
read, so packing and unpacking take no lock and change no reference
count that other threads share. The functions supplied with
`set_algorithm` must be `Send + Sync`, since any thread that packs or
unpacks may call them, at the same time as others.

```rust
use std::sync::Arc;

let m = Arc::new(m);
std::thread::scope(|s| {
    for _ in 0..4 {
        let m = Arc::clone(&m);
        s.spawn(move || {
            let (mut scratch, mut store) = (m.scratch(), m.store());
            m.unpack(root, &packet, &mut scratch).unwrap();
            store.commit(&scratch).unwrap();
        });
    }
});
```

## Using it

Reading a document into a tree:

```rust
use tcsxtce_parse::Document;

let doc = Document::from_bytes(&std::fs::read("demo.xtce")?)?;
println!("{}", doc.root.name);
```

Reading it by callbacks, here only seeing each parameter type:

```rust
use tcsxtce_parse::handler::{parse, Observer, Observing};
use tcsxtce_parse::{ParameterType, Result};

struct Names(Vec<String>);

impl Observer for Names {
    fn parameter_type(&mut self, v: &ParameterType) -> Result<()> {
        self.0.push(v.name.clone());
        Ok(())
    }
}

let mut h = Observing(Names(Vec::new()));
parse(&std::fs::read("demo.xtce")?, &mut h)?;
println!("{} parameters", h.0 .0.len());
```

Resolving a mission's model:

```rust
use tcsxtce_parse::compile::Compiler;
use tcsxtce_parse::resolve::Resolutions;
use tcsxtce_parse::{Document, SpaceSystemType};

let mut doc = Document::new(SpaceSystemType::default());
doc.read_from(std::fs::File::open("demo.xtce")?)?;
let mut c = Compiler::new(vec![&doc.root], false)?;
// The demo mission reaches points XTCE leaves open, which tcs-xtce
// rejects by default; it is read as tcs-xtce 0 read them by default,
// its checksum fields not of whole bytes as their raw bits, and its
// inverted stream as inverted in its levels, which tcs-xtce 0 did too.
c.resolve = Resolutions::parse([
    "all:tcsxtce-0",
    "check-field:raw-bits",
    "invert-target:levels",
])?;
let mission = c.compile()?;
println!("{} packets", mission.nodes.len());
```

Unpacking a packet with the run-time codec:

```rust
use std::fs::File;
use tcsxtce_parse::dynxtce::{Datum, Mission, Resolutions};

// The demo mission reaches points XTCE leaves open, which tcs-xtce
// rejects by default; it is read as tcs-xtce 0 read them by default,
// its checksum fields not of whole bytes as their raw bits, and its
// inverted stream as inverted in its levels, which tcs-xtce 0 did too.
let old = Resolutions::parse([
    "all:tcsxtce-0",
    "check-field:raw-bits",
    "invert-target:levels",
])?;
// Each document goes with the name messages give it, here its file's.
let m = Mission::read_from_with(
    [("demo.xtce", File::open("demo.xtce")?)],
    &old,
)?;
let root = m.container(m.top(), "/Demo/CCSDSPacket")?;
let (mut scratch, mut store) = (m.scratch(), m.store());
// The demo mission's housekeeping packet, SeqCount 42.
let packet = [
    0x08, 0x64, 0xc0, 0x2a, 0x00, 0x12, 0x01, 0xa0, 0x4e, 0x28, 0x05, 0xdc,
    0x04, 0x03, 0x02, 0x01, 0x3f, 0xc0, 0x00, 0x00, 0xff, 0xfe, 0x80, 0x50,
    0xfc,
];
m.unpack(root, &packet, &mut scratch)?;
store.commit(&scratch)?;
let seq = m.parameter(m.top(), "/Demo/SeqCount")?;
assert_eq!(store.get(seq), Some(Datum::Int(42)));
```

Computing a digest:

```rust
println!("{}", tcsxtce_parse::digest::digest_file("demo.xtce")?);
```

## Documentation

* [The run-time codec's design](https://vomlehn.github.io/tcs-xtce/docs/runtime-codec-design.html):
  what it does and how, and its interfaces in each language.
* [The tcs-xtce manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html):
  the XTCE tcs-xtce supports, and where XTCE is undefined, ambiguous or
  contradictory.
* [Not implemented](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#not-implemented): every part of
  XTCE that tcs-xtce doesn't implement.
* [Issues in the XTCE specifications](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html): where the
  documents that define XTCE say nothing, can be read more than one way or
  contradict each other, and how tcs-xtce reads each.
* [Issues with other XTCE implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html):
  where other tools that read XTCE depart from those documents.
* [The migration to Rust](https://vomlehn.github.io/tcs-xtce/docs/rust-migration-design.html):
  how the parser was ported, and how each stage is checked.

## License

MIT or Apache-2.0, at your choice: see LICENSE-MIT and LICENSE-APACHE.

## Deliverables

- **crates.io:**
  - `tcsxtce-parse`, which reads XTCE into a tree or by typed callbacks,
    and is the run-time codec and the digest (not yet published).
    Its tests and examples come as source, for reference: they read
    documents the package leaves out, so they build only in a checkout of
    the repository.
    Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcsxtce`, the same version: crates.io; Cargo fetches it.
    - `num-bigint`, `num-traits`, `regex-syntax` and `self_cell`:
      crates.io; Cargo fetches them.
    - `tcsxtce-validate`, the same version: crates.io; Cargo fetches it.
    - libxml2 2.9 or later with its development files, and libclang:
      the distribution (`libxml2-dev` and `libclang-dev`, or
      `libxml2-devel` and `clang-devel`); not supplied.
    - OMG's XTCE 1.3 schema, which every document is checked against:
      [OMG](https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd),
      saved as `~/.local/share/tcs-xtcee/xtce-1.3.xsd` or found through
      `Resolutions::set_schema_dir`; not supplied, as OMG doesn't allow
      it to be shipped.
- **rpm:**
  - `tcsxtce`, the operational code: `libtcsxtce` and `libtcsxtce-parse`,
    the C and C++ libraries, and their header `tcsxtce.h`; the `tcsxtce`
    and `tcsxtce_parse` Python packages; and tcsccsds's time codes (not yet
    published). Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless weak dependencies are off.
    - pkgconf: the distribution; suggested, not installed.
    - libxml2: the distribution; the installer installs it.
    - OMG's XTCE 1.3 schema, to read XTCE: OMG; not supplied (see the
      crates.io entry).
- **deb:**
  - `tcsxtce`, the operational code: `libtcsxtce` and `libtcsxtce-parse`,
    the C and C++ libraries, and their header `tcsxtce.h`; the `tcsxtce`
    and `tcsxtce_parse` Python packages; and tcsccsds's time codes (not yet
    published). Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless recommends are off.
    - pkgconf: the distribution; suggested, not installed.
    - libxml2: the distribution; the installer installs it.
    - OMG's XTCE 1.3 schema, to read XTCE: OMG; not supplied (see the
      crates.io entry).
- **PyPI:**
  - `tcsxtce-parse`, which reads XTCE into a tree or by typed callbacks,
    and is the run-time codec and the digest, as a bridge to the Rust
    crate (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - `tcsxtce` 0.8: PyPI; pip installs it.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, maturin: PyPI; pip fetches it.
    - libxml2: bundled in each wheel; to build from source, its
      development files and libclang, from the distribution; not
      supplied.
    - OMG's XTCE 1.3 schema: OMG; not supplied (see the crates.io entry).

## See also

* [tcs-xtce](https://vomlehn.github.io/tcs-xtce/): the parser that
  generates Rust, C/C++ and Python definitions of a mission's packets from
  its XTCE, with this crate.
* [tcsxtce](https://crates.io/crates/tcsxtce): the packet runtime those
  definitions, and this crate's codec, pack and unpack with.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcsxtce-parse is one of the TCS projects around it.

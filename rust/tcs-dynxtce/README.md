# tcs-dynxtce

The tcs-xtce run-time codec: it reads a mission's OMG XTCE documents while
a program runs, and packs and unpacks their packets with values held
dynamically. It is for tools that are given their XTCE when they run, such
as a test or operations script, where generating code beforehand isn't
possible. The same packets come out as from the codecs tcs-xtce generates:
both share the compiler's analysis, tcs-xtce-model, and the packet runtime,
tcsxtce.

> **Warning:** tcs-dynxtce is an alpha release. It is not fully tested, it
> is not feature complete, and it is subject to rapid change. Until 1.0,
> any change to its API changes the minor version number. It isn't on
> crates.io yet. Feedback is welcome: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues.

## What it does

* Reads and resolves a mission from one or more XTCE documents, resolving
  what XTCE leaves open as `--resolve-open` says.
* Looks up SpaceSystems, containers, meta-commands, parameters, arguments
  and types by the paths XTCE documents use.
* Unpacks a packet into a scratch, committed to a store of current values,
  and packs one from a store, allocating nothing once they exist.
* Measures a packet from its first bytes, for reading packets of varying
  size from a stream.
* Encodes and decodes lone values of a parameter type.
* Evaluates alarms, derived values and custom algorithms, and deframes
  streams.

It has C and C++ interfaces, `tcs-dynxtce-c`, and a Python one,
`tcs_xtce.dynxtce`, both bridges to this crate.

## Threads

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

```rust
use std::fs::File;
use tcs_dynxtce::{Datum, Mission};

let m = Mission::read_from([File::open("demo.xtce")?])?;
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

## Documentation

* [The run-time codec's design](https://vomlehn.github.io/tcs-xtce/docs/runtime-codec-design.html):
  what it does and how, and its interfaces in each language.
* [The tcs-xtce manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html):
  the XTCE tcs-xtce supports, and where XTCE is undefined, ambiguous or
  contradictory.

## License

MIT or Apache-2.0, at your choice: see LICENSE-MIT and LICENSE-APACHE.

## Deliverables

- **crates.io:**
  - `tcs-dynxtce`, a codec that packs and unpacks packets from XTCE read at
    run time (not yet published). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `tcs-xtce`, `tcs-xtce-model`, `num-bigint` and `num-traits`:
      crates.io; Cargo fetches them.
- **PyPI:**
  - `tcs-xtce`, a Python library that reads, writes and builds XTCE
    documents, and compiles them into packet code (not yet published).
    Needs:
    - Python 3.10 or later: the system; not supplied.
    - `tcsxtce` 0.8: PyPI; pip installs it.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, maturin: PyPI; pip fetches it.

## See also

* [tcs-xtce](https://vomlehn.github.io/tcs-xtce/): the XTCE binding and
  compiler, whose XML binding this crate reads documents with.
* [tcs-xtce-model](https://vomlehn.github.io/tcs-xtce/rust/tcs-xtce-model/index.html):
  the compiler's analysis, which resolves the documents.
* [tcsxtce](https://crates.io/crates/tcsxtce): the packet runtime it packs
  and unpacks with.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcs-dynxtce is one of the TCS projects around it.

# tcs-xtce-model

The tcs-xtce compiler's analysis, in Rust: from a mission's OMG XTCE
documents, as the tcs-xtce binding reads them, to the resolved model of
its packets, which code generators and the run-time codec, tcs-dynxtce,
work from. It is a port of the Python compiler's analysis, made a stage at
a time, each stage compared with the Python's on every mission the tests
compile through a canonical text form of the model.

> **Warning:** tcs-xtce-model is an alpha release. It is not fully tested,
> it is not feature complete, and it is subject to rapid change. Until 1.0,
> any change to its API changes the minor version number. It isn't on
> crates.io yet. Feedback is welcome: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues.

## What it does

* Indexes a mission's documents, and resolves the references between
  them by XTCE's rules.
* Resolves parameter and argument types: their encodings, calibrators,
  valid ranges, alarms and the bit and byte order of their values.
* Compiles telemetry containers, meta-commands, messages and streams into
  the items a packet is read and written as.
* Resolves what XTCE leaves open as `--resolve-open` says
  (`resolve::Resolutions`).
* Writes the model as canonical text (`dump`), to compare it with the
  Python compiler's.

## Threads

The model is `Send` and `Sync`. Its shared records live in
`cell::Record`s: while the model is built, a record is borrowed to read
(`get`) or change (`get_mut`) as a `RefCell` is, counted with an atomic so
that it may be shared across threads. A program that reads the model
from many threads, as tcs-dynxtce does, builds it inside a
`cell::Building` and freezes it (`Building::freeze`): a frozen record is
then read with the `cell::Frozen` that owns it (`read`) with no atomic
operation, and is changed again only to free it (`edit`, with the
`Frozen` borrowed mutably), as `model::release` does.

## Using it

```rust
use tcs_xtce::{Document, SpaceSystemType};
use tcs_xtce_model::compile::Compiler;

let mut doc = Document::new(SpaceSystemType::default());
doc.read_from(std::fs::File::open("demo.xtce")?)?;
let mut c = Compiler::new(vec![&doc.root], false, None)?;
let mission = c.compile()?;
println!("{} packets", mission.nodes.len());
```

## Documentation

* [The migration to Rust](https://vomlehn.github.io/tcs-xtce/docs/rust-migration-design.html):
  how the compiler is being ported, and how each stage is checked.
* [The tcs-xtce design](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce-design.html):
  the model and how XTCE is compiled into it.

## See also

* [tcs-xtce](https://vomlehn.github.io/tcs-xtce/): the XTCE binding this
  crate reads documents with, and the Python compiler it is a port of.
* [tcs-dynxtce](https://vomlehn.github.io/tcs-xtce/rust/tcs-dynxtce/index.html):
  the run-time codec, which uses this model.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcs-xtce-model is one of the TCS projects around it.

## License

MIT or Apache-2.0, at your choice: see LICENSE-MIT and LICENSE-APACHE.

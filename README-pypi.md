# tcs-xtce: an XTCE library

tcs-xtce is a Python library for OMG **XTCE** (XML Telemetric and Command
Exchange), the XML that describes a mission's commands and telemetry. It
reads, writes and builds XTCE documents as Python objects, one class for
each type of the XTCE schema.

This package has no parser. The parser, the `tcs-xtce` command, which
turns a mission's documents into the data structures and code that pack
and unpack its packets, in C/C++, Rust and Python, is a Rust program:
install it with `cargo install tcs-xtce` (the
[tcs-xtce crate](https://crates.io/crates/tcs-xtce)), or from the
repository's `.deb` and RPM packages. It reads one XTCE document, or the
several a mission is split across, as Yamcs loads them.

What one language writes, any other reads, byte for byte. The packets are
bit-packed, so a field takes only the bits its encoding gives, and they
carry no field names or tags: two programs check that they were built
from the same definitions by comparing a digest of them, which every
language computes the same way.

> **Warning:** tcs-xtce is an alpha release. It is not fully tested, it is
> not feature complete, and it is subject to rapid change. Comments and
> contributions are encouraged, even at this stage: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues, and see
> [CONTRIBUTING.md](https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html)
> for how to send changes.

## Installing

```sh
pip install tcs-xtce
```

This installs the library, `tcs_xtce`, and
[tcsxtce](https://pypi.org/project/tcsxtce/), the packet runtime that the
generated Python code imports. It installs no commands. It needs Python
3.10 or later and nothing else from PyPI.

## Using it

Reading and writing a document:

```python
from tcs_xtce import Document

doc = Document.from_file("mission.xtce")
print(doc.root.name)
for item in doc.root.telemetry_meta_data.parameter_set.items:
    if item.name == "Parameter":
        print(item.value.name, item.value.parameter_type_ref)
doc.root.short_description = "Edited in Python"
with open("edited.xtce", "wb") as f:
    doc.write_to(f)
```

Generating code, with the parser, `tcs-xtce`, from the crate or the
packages:

```sh
tcs-xtce mission.xtce mission.py --lang python
tcs-xtce mission.xtce mission.h --lang c
tcs-xtce mission.xtce mission.rs --lang rust
```

The digest that programs built from the same documents compare is
`xtce-digest mission.xtce`, a Rust command installed with `tcs-xtce`;
from Python, `tcsxtce.digest.digest_file` (or `digest_files`) computes it.

What the generated code needs:

* **Python**: the `tcsxtce` package, which `pip install tcs-xtce`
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

* [The manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html):
  the command line, the generated code in each language, and every XTCE
  construct the parser supports.
* [The design](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce-design.html).
* [The repository](https://github.com/vomlehn/tcs-xtce), which also has
  tcs-xtcee, an XTCE editor, and tcsccsds, the CCSDS time codes.

## See also

* [tcsxtce](https://pypi.org/project/tcsxtce/): the packet runtime the
  generated codecs use.
* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcs-xtce is one of the TCS projects around it.

## License

MIT or Apache-2.0, at your option.

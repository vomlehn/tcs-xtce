# tcsxtce: the XTCE packet runtime

tcsxtce is what the Python code that the parser
[tcs-xtce](https://crates.io/crates/tcs-xtce) generates from a mission's
OMG **XTCE** (XML Telemetric and Command Exchange) definitions runs on:
the packing and unpacking of bit-packed packets, in managed, preallocated
buffers. It is operational code, run aboard and in the mission operations
center. It is the Rust crate
[tcsxtce](https://crates.io/crates/tcsxtce), through an extension
module, so that Python packs and unpacks packets exactly as Rust, C and
C++ do.

Two programs that exchange packets compare the XTCE digest, an MD5
digest of what an XTCE document means, to check that they were built from
the same definitions, rather than describing the data in every message.
The generated code carries its document's digest; computing the digest of
a document is
[tcsxtce-parse](https://pypi.org/project/tcsxtce-parse/)'s, which reads
XTCE. The Rust crate
[tcsxtce-parse](https://crates.io/crates/tcsxtce-parse), and C and C++
through its library `libtcsxtce-parse`, compute the same digest.

> **Warning:** tcsxtce is an alpha release. It is not fully tested, it is
> not feature complete, and it is subject to rapid change. Feedback is
> welcome: open an issue at https://github.com/vomlehn/tcs-xtce/issues.

## Installing

```sh
pip install tcsxtce
```

**PyPI publication is pending.** Until tcsxtce is on PyPI, pip answers
`No matching distribution found`; the Python packages come with
tcs-xtce's `.deb` and RPM packages, from its
[GitHub releases](https://github.com/vomlehn/tcs-xtce/releases).

It needs Python 3.10 or later. Its wheels serve every Python from 3.10
on; where there is no wheel for the platform, pip builds it from source,
which needs a Rust toolchain. A program that only runs generated code
needs this alone; `pip install tcsxtce-parse` installs the library that
reads XTCE, which depends on it. The parser, the `tcs-xtce` command, is not on PyPI:
it comes from the Rust crate (`cargo install tcs-xtce`) or the
repository's `.deb` and RPM packages.

## Using it

Generated code imports it itself: a packet class's `decode` reads a
packet from bytes, and its `to_bytes` writes one.

```python
import mission  # written by: tcs-xtce mission.xtce mission.py --lang python

packet = mission.CCSDSPacketKind.decode(data)
```

## Documentation

* [The tcs-xtce manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html),
  which describes the generated code and the runtime in each language.
* [Not implemented](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#not-implemented): every part of
  XTCE that tcs-xtce doesn't implement.
* [Issues in the XTCE specifications](https://vomlehn.github.io/tcs-xtce/docs/xtce-issues.html): where the
  documents that define XTCE say nothing, can be read more than one way or
  contradict each other, and how tcs-xtce reads each.
* [Issues with other XTCE implementations](https://vomlehn.github.io/tcs-xtce/docs/xtce-implementation-issues.html):
  where other tools that read XTCE depart from those documents, and how
  tcs-xtce reads a document written for one of them.
* [The repository](https://github.com/vomlehn/tcs-xtce).
* The same runtime in Rust is the
  [tcsxtce crate](https://crates.io/crates/tcsxtce).

## License

MIT or Apache-2.0, at your option.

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
  - `tcsxtce`, the runtime that packs and unpacks the packets of generated
    Python, as a bridge to the Rust crate (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.
    - to build from source, a Rust toolchain: [rustup](https://rustup.rs) or
      the system; not supplied.
    - to build from source, maturin: PyPI; pip fetches it.

## See also

* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcsxtce is one of the TCS projects around it.

# tcsxtce: the XTCE packet runtime

tcsxtce is what the Python code that
[tcs-xtce](https://pypi.org/project/tcs-xtce/) generates from a mission's
OMG **XTCE** (XML Telemetric and Command Exchange) definitions runs on:
the packing and unpacking of bit-packed packets, in managed, preallocated
buffers. It is operational code, run aboard and in the mission operations
center, and it needs nothing but the standard library.

It also computes the XTCE digest: an MD5 digest of what an XTCE document
means, unchanged by comments, whitespace, attribute order and the order of
unordered collections. Two programs that exchange packets compare digests
to check that they were built from the same definitions, rather than
describing the data in every message. The Rust crate and the C and C++
headers compute the same digest.

> **Warning:** tcsxtce is an alpha release. It is not fully tested, it is
> not feature complete, and it is subject to rapid change. Feedback is
> welcome: open an issue at https://github.com/vomlehn/tcs-xtce/issues.

## Installing

```sh
pip install tcsxtce
```

It needs Python 3.10 or later. A program that only runs generated code
needs this alone; `pip install tcs-xtce` installs the compiler, which
depends on it.

## Using it

Generated code imports it itself: a packet class's `decode` reads a
packet from bytes, and its `to_bytes` writes one.

```python
import mission  # written by: tcs-xtce mission.xtce mission.py --lang python

packet = mission.CCSDSPacketKind.decode(data)
```

The digest:

```python
from tcsxtce.digest import digest_file

print(digest_file("mission.xtce"))
```

## Documentation

* [The tcs-xtce manual](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html),
  which describes the generated code and the runtime in each language.
* [The repository](https://github.com/vomlehn/tcs-xtce).
* The same runtime in Rust is the
  [tcsxtce crate](https://crates.io/crates/tcsxtce).

## License

MIT or Apache-2.0, at your option.

## Deliverables

- **crates.io:**
  - [`tcsxtce`](https://crates.io/crates/tcsxtce), the runtime that packs
    and unpacks the packets of generated Rust. Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - `bnum`: crates.io; Cargo fetches it.
- **rpm:**
  - `tcsxtce`, the operational code: the C/C++ packet runtime headers, the
    `tcsxtce` Python runtime, and tcsccsds's time codes (not yet published).
    Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless weak dependencies are off.
    - pkgconf: the distribution; suggested, not installed.
- **deb:**
  - `tcsxtce`, the operational code: the C/C++ packet runtime headers, the
    `tcsxtce` Python runtime, and tcsccsds's time codes (not yet published).
    Needs:
    - Python 3.10 or later, for its Python packages: the distribution;
      recommended, so installed unless recommends are off.
    - pkgconf: the distribution; suggested, not installed.
- **PyPI:**
  - `tcsxtce`, the runtime that packs and unpacks the packets of generated
    Python (not yet published). Needs:
    - Python 3.10 or later: the system; not supplied.

## See also

* [TCSpecial](https://vomlehn.github.io/tcspecial/): flight software that
  relays commands and telemetry between an operations center and a
  vehicle's devices; tcsxtce is one of the TCS projects around it.

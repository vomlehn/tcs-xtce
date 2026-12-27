# tcsxtce-validate

Checks an XML document against an XML Schema with
[libxml2](https://gitlab.gnome.org/GNOME/libxml2), and gives every
problem libxml2 finds as a value: its level, libxml2's domain and code,
its message, line and column, the path of the node it is at, and the
strings and number libxml2 reports with it. It is operational code, used
while a program initializes, and is the part of
[tcsxtce-parse](https://crates.io/crates/tcsxtce-parse) that checks each
XTCE document against OMG's schema for its version before reading it;
tcsxtce-parse puts each problem into plain words.

It is a crate of its own because it calls libxml2's C interface, which
needs `unsafe` code: keeping that code here lets tcsxtce-parse forbid
unsafe code entirely. Each function with an `unsafe` block says, in its
`# Safety` section, why the block is sound.

> **Warning:** tcsxtce-validate is an alpha release. It is not fully
> tested, it is not feature complete, and it is subject to rapid change.
> Until 1.0, any change to its API changes the minor version number. It
> isn't on crates.io yet. Feedback is welcome: open an issue at
> https://github.com/vomlehn/tcs-xtce/issues.

## What it does

* `Schema::read` reads a schema from its text, once; `Schema::validate`
  checks a document against it, as often as wanted.
* Each run collects its own problems through libxml2's structured error
  handlers, set on that run's contexts; nothing is read from libxml2's
  global "last error", which another call could replace.
* Nothing is fetched from the network: documents and schemas are read
  with `XML_PARSE_NONET`, and no entity is expanded and no DTD loaded.
  The schema of XML's own namespace (for `xml:lang`, `xml:base` and the
  like), which schemas such as XTCE's import by its address at the W3C,
  is this crate's own, served from memory.

## Threads

`Schema` and `Problem` are `Send` and `Sync`. libxml2 is initialised
once, the first time it is needed, whichever thread asks first. A
`Schema` checks one document at a time, holding a lock, so that nothing
rests on whether libxml2 lets two threads use one compiled schema at
once; checks with different `Schema`s run in parallel.

## License

MIT or Apache-2.0, at your choice: see LICENSE-MIT and LICENSE-APACHE.

## Deliverables

- **crates.io:**
  - `tcsxtce-validate`, the libxml2 schema check tcsxtce-parse uses (not
    yet published). Needs:
    - a Rust toolchain: [rustup](https://rustup.rs) or the system; not
      supplied.
    - libxml2 2.9 or later with its development files, and pkg-config:
      the distribution (`libxml2-dev` and `pkg-config`, or
      `libxml2-devel` and `pkgconf-pkg-config`); not supplied.
    - libclang, which the `libxml` crate's bindgen reads libxml2's
      headers with: the distribution (`libclang-dev`, or `clang-devel`);
      not supplied.
    - `libxml`: crates.io; Cargo fetches it.

## See also

* [tcsxtce-parse](https://crates.io/crates/tcsxtce-parse): reads XTCE,
  checking each document with this crate first.
* [libxml2](https://gitlab.gnome.org/GNOME/libxml2): the XML and XML
  Schema library this crate calls.
* [libxml](https://crates.io/crates/libxml): the Rust bindings to libxml2
  it calls through.

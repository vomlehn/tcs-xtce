# Contributing to tcs-xtce

tcs-xtce is an alpha release: it is not fully tested and not feature
complete. Comments are very welcome, as are people interested in
collaborating on it. You don't need to write code to help: telling us what
is missing or wrong, or which XTCE documents it can't handle, is just as
useful.

## Ways to help

* **Report a bug.** Open an issue with the XTCE document (or the smallest
  part of it that shows the problem), the command you ran, and what
  happened. Packet bugs are easiest to fix with the bytes of the packet in
  hex.
* **Ask for an XTCE feature.** `tcs-xtce` names any construct it doesn't
  support and where it is. Open an issue with that message and, if you
  can, the document that uses it. The supported subset is listed under
  [Supported XTCE](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#supported-xtce)
  in the manual.
* **Discuss a larger idea**, such as the cFS and F´ integration, in an
  issue before writing code, so we can agree on the approach first.
* **Send a pull request.** Read the rules below first.

## Building and testing

[Building and testing](https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html#building-and-testing)
in the manual lists what building needs; `make install-tools` installs
all of it but the tcs-helpers checkout beside this one.

```sh
make          # fetch the XTCE references if missing, generate, build, test
make test     # run every test again
make fmt      # format the Rust code
```

`make test` must pass before a change is merged. CI runs `make`,
`make samples-check` and a `cargo publish --dry-run` on every push and pull
request, from a clean checkout.

## Rules for changes

**Rust, C/C++ and Python stay in step.** The three languages are generated
from the same model and must give byte-identical results; the tests compare
them on every build. A change to what the generated code does goes into all
parser's three emitters (`rust/src/emit/rust.rs`, `c.rs` and
`python.rs`) and their runtimes, with tests. Every example in
`examples/` has a Rust, C/C++ and Python version, a `README.rst`, and a
`Makefile` that runs it and, with `make html`, makes `index.html`.

**Line width and indentation.** All code, generated and hand-written, in
every language, keeps its lines within 80 columns; so do Makefiles and
scripts. `make test` checks this (`make line-width` checks it alone),
counting a tab as 8 columns, and names each line that is too wide.

* C and C++ indent with hard tabs, 8 columns wide, and spaces only for
  alignment within a line, as the Linux kernel does. `.clang-format` at
  the top level sets this, so format hand-written C and C++ with
  `clang-format -i`.
* Rust is formatted by `make fmt` (`rustfmt.toml` sets `max_width = 80`).
  Wrap by hand what rustfmt leaves long: comments, string literals (split
  them with a backslash at the end of the line, which keeps their value),
  and code inside `macro_rules!` bodies and macros such as `matches!`.
* Python indents 4 spaces. `make fmt` lays it out
  (`pyalign`, from `rust/tcs-xtce-format`, the same code that lays out
  the generated Python) and `make fmt-check` checks it: a long line
  breaks inside brackets, with the continuation lined up under the opening
  bracket, items packed, and the closing bracket at the end of the last
  line:

  ```python
  self.line(f"XTCE_PK_TRY(xtce_pk_read_utf8(r, n, {f}, "
            f"{dst}.data, &{dst}.len));", depth + 1)
  ```

  When the bracket is too far right for that, when lining up would make a
  staircase of nested brackets, or when the bracket holds comments, it uses
  a hanging indent of 4 instead, still with the closer on the last line. A
  long value after `=` or `return`, or a long `if` condition, goes in
  parentheses so it can break. Don't run black or `ruff format`, which
  would rewrite this style. Keep `# noqa` and `# pragma` comments on the
  line they apply to.
* The generators emit the same indentation and wrap their output at 80
  columns (`rust/tcs-xtce-format`, for the parser and the binding
  generator, `rust/tcs-xtce-binding`), so generated code needs no
  formatting.

**Every function has a header.** Each function, hand-written or
generated, whose body is more than three lines starts with a comment that
says what it does, lists its parameters with what each means, and says
what it returns (no return section for a function that returns nothing).
The parameters' descriptions, continuation lines included, start in one
column. Each follows its language's conventions: Rust's rustdoc as RFC
1574 and the standard library write it (`# Arguments` with
`` * `name` - Meaning ``, `# Returns`, and `# Errors`, `# Panics` and
`# Safety` where they apply), Doxygen `/** ... */` comments with `@param`
and `@return` in C and C++, and PEP 257 docstrings in Google's style
(`Args:`, `Returns:`, `Raises:`) in Python.
`tests/doc_headers.py` (part of `make test`, or `make doc-headers` alone)
gives the exact formats and the exemptions, such as tests and trait
implementations, and names each function whose header is missing or
wrong. The generators write such a header for every function they emit.
`make doc-check` (part of `make test`) makes the program documentation
from these comments with rustdoc, Doxygen and pydoc and fails on any
warning they give, such as a link to an item that isn't there, or a
public item's documentation linking a private one, which the published
pages leave out: say what the private item does in words instead.

**C and C++ headers are named with their library's prefix**, `tcsxtce`
(the packet runtime, `libtcsxtce`, and `libtcsxtce-parse`, which share
`tcsxtce.h`) or `tcsccsds-` (the time codes), and live straight in
`cpp/include/` or `ccsds/include/`, as they are installed straight in
`/opt/tcs/include`.

**`tcsxtce.h` agrees with the libraries.** It is written by hand, but for
the part between its `@generated-begin` and `@generated-end` lines, which
`make generate` writes. `make tcsxtce-h-check` (part of `make test`)
compares it with the declarations safer_ffi makes of what
`libtcsxtce-parse` exports, which is everything `libtcsxtce` exports too.
A function added to `rust/tcsxtce-c` or `rust/tcsxtce-parse-c` is
declared there in the same change, with a function-like macro of the same
name where it takes a buffer and its size as one slice. Neither crate
holds `unsafe` code: safer_ffi checks the types that cross into C.

**The digest is the same in every language.**
`rust/tcsxtce-parse/src/digest.rs` computes the XTCE digest, which Python
gets from it through `tcsxtce_parse.digest` and C and C++ through
`libtcsxtce-parse`, and `tests/digest_check.sh` (part of `make test`)
checks that Rust, C, C++ and Python agree with each other and with
`tests/digest/expected.txt`. A change to what the digest covers,
including the `UNORDERED` list, goes into the Rust, with the expected
digests updated.

**Don't edit generated files.** Files that start with `@generated` are
rewritten by `make generate` (the XML bindings and the C binding of
`libtcsxtce-parse`, from `rust/tcs-xtce-binding`; in
`cpp/include/tcsxtce.h`, only what lies between its `@generated-begin`
and `@generated-end` lines) or `make packets` (the demo mission's codecs,
from the parser, `tcs-xtce`, in `rust/`).
Change the generator and regenerate instead.

**Code generated with `--dynamic-allocations false` never allocates.**
`tests/packet_check.sh` fails if the Rust codecs generated that way allocate
while decoding, encoding or describing a packet. Keep heap use out of those
code paths.

**New XTCE support comes with tests and documentation.** Add tests of the
parser in `rust/tcsxtce-parse/tests` or `rust/tests`, and where it
affects packets, extend the demo mission (`tests/mission/demo.xtce`) and
its vectors (`tests/mission/vectors.txt` and `vectors.expected`). List
the construct under Supported XTCE in `docs/tcs-xtce.rst`.

**Keep the documentation current.** The parser's manual is
`docs/tcs-xtce.rst`, the editor's `docs/tcs-xtcee.rst`, and
`docs/manual.rst` says what each covers; their designs are
`docs/tcs-xtce-design.rst` and `docs/tcs-xtcee-design.rst`, and
`docs/design.rst` says what each covers.
Their HTML is committed beside them and served by GitHub Pages. `make` (or
`make hooks`) sets up a pre-commit hook, from tcs-helpers, that remakes the
page of each document a commit changes and adds it to the commit, and
`make html-check` fails where a committed page is behind its source.
`make xref-check` (part of `make test`) fails where a link between the
documents leads nowhere or runs one way only: each issue in
`docs/xtce-issues.rst` and its reading in `docs/tcs-xtce.rst` (an anchor
`reading-<kind>-<n>`), or its plan under "Not implemented" (an anchor
`planned-<kind>-<n>`), link to each other, every `--resolve-open` name
is named in a reading, and a message that names a section of the manual
or an issue names one that exists. `tests/xref_check.py` lists every
check.

**Say things in your own words.** Documents and comments in code say
things in the project's own words, never a source's, nor in a close
derivation of a source's words. `make copy-check` (part of `make test`,
and run by the pre-commit hook on what a commit stages) fails where a
document or comment shares 8 or more words in a row with the XTCE schemas
and specifications or the CCSDS books in `references/`. A short quotation
that is itself the point may stay, in quotation marks, with its source and
a section, page or line named in the same paragraph, at most 40 words.
The check is tcs-helpers' copy check, whose README, "The copy check",
says what it reads and how.

**Add an issue in files of its own.** `docs/xtce-issues.rst` and
`docs/tcs-xtce.rst` don't hold the issues: each issue has a directory,
`docs/issues/<kind>-<n>/` (such as `docs/issues/ambiguous-108/`), with its
row of the table in `table-row.rst`, its section in `section.rst`, its
reading in `reading.rst` and, if its section or reading doesn't belong
after the others under its area's heading, `place.txt`. A new
`--resolve-open` name's rows are `docs/issues/resolve-open/<name>.rst`.
`docs/issue_includes.py` (its head says what each file holds) makes the
lists the two documents include from these files, the link target of
each issue that `docs/tcs-xtce.rst` links to (such as `` `undefined
41`_ ``) among them, which `make` in `docs` runs, so a branch that adds
an issue adds files and edits no line the branches of other issues edit.
Copy the files of a neighbouring issue to start. (The committed HTML
pages of the two documents are still made from all of them, so each
branch's pages differ: remake them after a merge, with `make refresh`.)

**Add a `--resolve-open` name's code in files of its own too.** The
list of names in `rust/tcsxtce-parse/src/resolve.rs`, `ISSUES`, is made
from one file per name in `rust/tcsxtce-parse/src/issues/`:
`<name>.rs`, holding the name's comment and its `issue(...)` or
`was(...)`, and, where one of its resolutions isn't implemented or
built yet, `<name>.not-implemented.rs` or `<name>.not-built.rs`. The
directory's README says what each holds; `rust/tcsxtce-parse/build.rs`
puts them in alphabetical order. A name whose default in tcs-xtce 0 was
another resolution than its first also has
`rust/tcsxtce-parse/tests/tcsxtce-0/<name>.txt`, holding
`<name>:<resolution>`. rustfmt doesn't see these files: `make fmt`
formats them, and `make fmt-check` checks them.

**Add a reading the demo mission needs in a file of its own.** The
`--resolve-open` readings the demo mission, `tests/mission/demo.xtce`,
is read with are one file per issue in `tests/mission/demo-resolve-open/`,
`<issue>.txt` holding the line `<issue>:<reading>`; its README says
more, and `make demo-readings-check` (part of `make test`) checks each
file. A branch that makes the demo reach a new issue adds a file there.

**Run `make refresh` after merging main.** It brings everything
generated up to date: the bindings and the code generated from the test
missions, the Python extension modules, `libtcsxtce`, which the Rust tests
that run generated C link, and the committed HTML pages. `make test`
makes what it needs itself, but a test run on its own, such as `cargo
test` in `rust/`, reads what was generated before the merge until then.
The merge queue runs it too.

**Add a line to the change log.** A pull request that changes what
tcs-xtce does, or a public API in any language, adds its line under
`## [Unreleased]` in `CHANGELOG.md`, in the section that fits (Added,
Changed, Deprecated, Removed, Fixed or Security): one or two plain
sentences a user can act on, ending with the pull request as a link. A
change that makes something accepted before fail goes under Changed and
says how to get the old behaviour back. Changes to the tests, the build
or the code's structure alone need no line.

`make changelog-check`, which CI and the merge queue run, enforces this
for the public API: where the public items of the published crates
(listed by [cargo-public-api](https://github.com/cargo-public-api/cargo-public-api),
which needs a nightly toolchain), the declarations of
`cpp/include/tcsxtce.h`, or the public names of the `tcsxtce_parse` and
`tcsxtce` Python packages differ from main's, and the Unreleased section
doesn't, it fails, listing what changed. A public item counts even where
it is public only so that the crates can use it.

**Match the code around you.** Rust is formatted with `rustfmt`
(`make fmt`, checked by `make rust`), C and C++ with `clang-format`, and
Python with `make fmt` in the style above. Commit messages have a short summary
line and a body that says why the change was made.

## License

Unless you say otherwise, any contribution you intentionally submit for
inclusion in tcs-xtce, as defined in the Apache-2.0 license, is dual
licensed under the Apache License, Version 2.0 and the MIT license, as the
rest of the project is, without any additional terms or conditions.

=======================
tcs-xtce User Manual
=======================

.. contents:: Contents
   :depth: 2
   :local:


Summary
=======

.. note::

   This is an alpha release of tcs-xtce. It is not fully tested and not
   feature complete. Comments are very welcome, as are people interested in
   collaborating on it. Please open an issue or a pull request at
   https://github.com/vomlehn/tcs-xtce; the contributing guide,
   https://vomlehn.github.io/tcs-xtce/CONTRIBUTING.html, says
   how.

New to tcs-xtce? `Getting started <getting-started.html>`__ walks
through installing it and a first program, step by step. When something
goes wrong, `Troubleshooting <troubleshooting.html>`__ lists what goes
wrong most often and what to do about it.

**XTCE** (XML Telemetric and Command Exchange) is a standard for
describing the telemetry and command messages that a spacecraft,
instrument or ground system exchanges. It is published both by the
Object Management Group (OMG), at https://www.omg.org/spec/XTCE/, and
by the Consultative Committee for Space Data Systems (CCSDS), as
CCSDS 660.0-B-2, at https://ccsds.org/Pubs/660x0b2.pdf. The CCSDS
Blue Book adopts XTCE 1.2; tcs-xtce follows the latest OMG version,
currently 1.3. Where those documents leave a point undefined,
incomplete, ambiguous or contradictory, `Issues in the XTCE
specifications <xtce-issues.html>`__ says so and where, and `Where XTCE
is undefined, incomplete, ambiguous or contradictory`_ says what
tcs-xtce does; where other tools that read XTCE depart from those
documents, `Issues with other XTCE implementations
<xtce-implementation-issues.html>`__ says how.

tcs-xtce aims to be fully compliant, as the specification's conformance
clause puts it: to interpret any database that complies with XTCE.
`Not implemented`_ lists what stands between it and that. tcs-xtce
interprets an element that tells a ground system what to do, such as a
verifier or a transmission constraint, by reading it, checking it and
reporting it as data; acting on it is the commanding system's work (see
`reading-undefined-59`_).

An XTCE
document is a mission database. It describes each message's
parameters, their types, units and encodings, and how they are laid
out in packets. XTCE describes the messages, not the code that handles
them, so the same specification can be used from any programming
language and shared between organizations and tools.

tcs-xtce turns an XTCE document into code. From a mission's XTCE
document it generates data structures for every packet, along with
methods that encode them to the bytes that go on the wire and decode
them from those bytes. It presently generates code for C/C++, Rust and
Python 3.

The key use of XTCE here is to define the layout of data that programs
written in different languages exchange; tcs-xtce defines the data
structures that hold it in each language. The code generated for
each language writes exactly the same bytes, and reads the bytes any of
the others wrote. The packets are bit-packed: each field takes the bits
its encoding gives, and nothing more, so they are much smaller than the
languages' own data structures, which pad their fields for alignment.
And when both programs use the same XTCE document, which ``xtce-digest``
can check, each knows every field's type and position in advance, so
nothing on the wire has to describe them. That avoids the overhead of
self-describing formats such as JSON and Google Protocol Buffers. See
`Exchanging data between programs`_.

The generated code is written for flight software, where dynamic
memory allocation is often not allowed. tcs-xtce has a flag,
``--dynamic-allocations false``, that leaves out code that allocates
heap memory after initialization: Rust then gets fixed-capacity arrays,
strings and binary fields. The C/C++ code never allocates memory: the
caller provides the buffers, and the generated constants give the
largest size each packet can need. Python allocates every object on the
heap, so it always needs dynamic allocation. See
`Code without dynamic allocation`_.


Introduction
============

tcs-xtce is flight software. It provides libraries in Rust, C/C++ and Python
for working with OMG **XTCE** (XML Telemetric and Command Exchange) in two
layers:

**The XML binding**
   Typed data structures for the whole XTCE 1.3 schema, with code that
   reads and writes XTCE documents. Use it to load, inspect, edit,
   validate and write a mission database.

**The packet codecs**
   ``tcs-xtce`` compiles one mission's XTCE document into typed packet
   structures with encode and decode functions. Use it to read
   telemetry and build commands in the binary formats that the mission
   database describes.

Both layers serialize into *managed buffers*. These are allocated in
advance, reused for every operation, and released when the object that
owns them goes away.

All three languages are generated from the same model and produce
byte-identical output. The test suite checks this on every build.

Exchanging data between programs
--------------------------------

An XTCE document defines a data layout once, for every language. The
packet codecs generated from it are interchangeable: a packet that the
Rust code encodes, the C, C++ or Python code decodes to the same values,
and encoding those values again gives the same bytes. The ``to-from``
example (see `Examples`_) runs each of the four languages' writers
against each of their readers.

**Bit packing.** Each field occupies exactly the bits its XTCE encoding
gives: a 4-bit flag takes 4 bits and a 12-bit raw temperature 12 bits,
packed one after another with no padding between them. A language's own
data structures can't do this. A C compiler pads each field to its
alignment, and sending a structure as it is in memory also ties its
layout to one compiler, byte order and word size. In the ``housekeeping``
example, a ``Status`` with its heater on is 7 bytes on the wire, while
the C structure that holds it is 40 bytes, 14 of them padding.

**Agreeing on the definition.** The encoding has no field names, tags or
lengths in it: it is the field values and nothing else. That works
because both programs are built from the same XTCE document, so each
knows what every field is and where it is. To make sure they are, compare
the digests of their documents. Every runtime computes the digest: Rust,
C, C++ and Python (see `xtce-digest`_), and so does the ``xtce-digest``
command. Two documents get the same digest only when they say the same
thing, and so define the same packets, with the same fields, types and
order. (It errs the other way: some edits that change nothing tcs-xtce
generates still change the digest.) A program checks this once, before
any packets, rather than in every message: the sender sends the 32-byte
digest of its document first, and the receiver compares it with the
digest of its own. The ``to-from``, ``variable-array`` and
``housekeeping`` examples do this.

**Compared with self-describing formats.** JSON and Google Protocol
Buffers carry part of the definition in every message, so a reader can
cope with a writer it wasn't built with. They pay for it in every
message. The same ``Status`` is 77 bytes as compact JSON, which repeats
each field's name and writes numbers as text, and 29 bytes as Protocol
Buffers with ``double`` fields, which put a tag before each field and
use whole bytes for every value. Both must also be parsed field by field
to find what the message holds. With a shared, verified XTCE document,
none of that is needed: the 7 bytes are the whole message, and decoding
reads each field from where the document says it is.

.. list-table:: The repository's directories
   :header-rows: 1
   :widths: auto

   * - Directory
     - Contents
   * - ``references/``
     - Downloaded XTCE documents (``SpaceSystem.xsd``, ``XTCE.pdf``, ``VERSION``) plus ``xml.xsd`` and ``catalog.xml`` for offline validation
   * - ``rust/tcs-xtce-binding/``
     - Generates the XML bindings from the schema: tcsxtce-parse's Rust
       types, the Python classes, and the C structs of libtcsxtce-parse
   * - ``rust/``
     - The ``tcs-xtce`` Rust crate (imported as ``tcs_xtce``), with the
       ``tcs-xtce`` command, the parser that turns a mission's XTCE
       documents into packet codecs (``rust/src``, on the reader and model
       of ``rust/tcsxtce-parse``), and the ``xtce-digest`` command, which
       prints a digest of what an XTCE document means (see
       `xtce-digest`_); the digest itself is in ``rust/tcsxtce-parse``
   * - ``cpp/``
     - ``tcsxtce.h``, the header of the two C and C++ libraries built
       from Rust, ``libtcsxtce`` (``rust/tcsxtce-c``) and
       ``libtcsxtce-parse`` (``rust/tcsxtce-parse-c``), and their tests
   * - ``python/tcsxtce_parse/``
     - The ``tcsxtce_parse`` Python package (3.10+), only a bridge to the
       ``tcsxtce-parse`` crate through its extension module,
       ``tcsxtce_parse._native``, built from ``rust/tcsxtce-parse-python``:
       the Python binding's classes, reading XTCE into a tree of them or
       with typed callbacks and writing it, the run-time codec and the
       digest
   * - ``tests/``
     - Schema-coverage samples, the demo mission, packet vectors, the cross-language checks, and the list of public XTCE documents for ``make samples-check``
   * - ``docs/``
     - This manual and the design description
   * - ``examples/``
     - Example XTCE files and programs in each language that use the code generated from them


Installing
==========

`Getting started <getting-started.html>`__ walks through installing and
a first program, step by step, with what to expect at each step. This
chapter says what each way of installing gives, and where it puts it. To
build tcs-xtce yourself instead, see `Building and testing`_.

From the packages
-----------------

Each release on GitHub (https://github.com/vomlehn/tcs-xtce/releases)
has a .deb and an RPM of two packages, built on Ubuntu 22.04, so that
they install on Ubuntu 22.04 or later, Debian 12 or later and a current
Fedora, on x86-64:

``tcsxtce``
    The operational code: the header ``tcsxtce.h``, the packet runtime
    the generated code runs on, ``libtcsxtce`` and the ``tcsxtce`` Python
    package, ``libtcsxtce-parse``, which reads XTCE, computes digests and
    is the run-time codec for C and C++, the ``tcsxtce_parse`` Python
    package, which does the same for Python, and tcsccsds's
    ``tcsccsds-time.h`` and Python package, with ``tcsxtce.pc``,
    ``tcsxtce-parse.pc`` and ``tcsccsds.pc``.
``tcs-xtce``
    The software tools: the ``tcs-xtce``, ``xtce-digest`` and
    ``tcs-xtcee`` commands, with the documents and examples. It requires
    the ``tcsxtce`` built with it.

=======

Requirements: the README's "Building" lists them all, and ``make
install-tools`` installs them. In short: ``curl``, ``xmllint``, Python
3.11 or later (the packages themselves run on 3.10), a Rust toolchain
1.92 or later with ``rustfmt``, a C11 and a C++23 compiler, fontconfig's
headers, ``rst2html``, and a checkout of tcs-helpers beside this one;
and clang, only for the examples' link-time optimized builds.
=======
Install the two together, of the same version, with the system's own
installer, which fetches what they depend on:

.. code-block:: sh

   sudo apt install ./tcsxtce_<version>-1_amd64.deb ./tcs-xtce_<version>-1_amd64.deb
   sudo dnf install ./tcsxtce-<version>-1.x86_64.rpm ./tcs-xtce-<version>-1.x86_64.rpm

and remove them with ``sudo apt remove tcs-xtce tcsxtce`` or ``sudo dnf
remove tcs-xtce tcsxtce``.

Besides ``/opt/tcs``, ``tcs-xtce`` installs
``/etc/profile.d/tcs-xtce.sh``, which puts ``/opt/tcs/bin`` on ``PATH``. ``tcsxtce``, which holds the libraries
and the Python packages, installs ``/etc/ld.so.conf.d/tcsxtce.conf``, so
the loader finds the libraries in ``/opt/tcs/lib``;
``/etc/profile.d/tcsxtce.sh``, which puts ``/opt/tcs/lib/pkgconfig`` on
``PKG_CONFIG_PATH``; and ``tcsxtce.pth`` in ``python3``'s own
site-packages, which puts the Python packages on its path. The
``profile.d`` files are read when you log in, so a shell started before
installing has neither variable: log out and in again, or run ``.
/etc/profile.d/tcs-xtce.sh`` and ``. /etc/profile.d/tcsxtce.sh`` in it.

``/etc/profile.d`` is read only by login shells, so ``sudo``, cron and
other minimal environments do not see ``/opt/tcs/bin``. The package's
``/opt/tcs/sbin/tcs-xtce-links`` links its programs, ``tcs-xtce``,
``xtce-digest`` and ``tcs-xtcee`` and no others, into
``/usr/local/bin``, which they all
search (``sudo``'s ``secure_path`` included):

.. code-block:: sh

   sudo /opt/tcs/sbin/tcs-xtce-links             # make the links
   sudo /opt/tcs/sbin/tcs-xtce-links --remove    # take them away again
   sudo /opt/tcs/sbin/tcs-xtce-links --dir /opt/bin

A link already there is left as it is; anything else of the same name is
left alone and named, and the script exits with 1 once it has linked the
rest. A missing directory is not made. ``--remove`` removes only links to
``/opt/tcs/bin``. Installing the package never makes the links; removing it
removes them from ``/usr/local/bin`` and ``/opt/bin``.

Checking the installation
~~~~~~~~~~~~~~~~~~~~~~~~~

The package installs a check of its programs, which anyone can run
once it is installed, with no ``sudo``, network or display:

.. code-block:: sh

   /opt/tcs/libexec/check/tcs-xtce

It parses a small document into C and Python, digests it, has the
editor read it with ``tcs-xtcee --check``, and has each program refuse
a broken document, in a few seconds and in a temporary directory it
removes. Each check prints a line, ``ok: <program> <what>`` or ``FAIL:
<program> <what>: <why>`` followed by the program's last lines of
output; a summary ends it. It exits 0 if every check passed, 1 if any
failed, and 2 if a program is missing. A failure usually means a library
the programs need is missing or the package was damaged: install the
package again with ``apt`` or ``dnf``, which brings what it needs.

From crates.io
--------------

For Rust alone, the crates come from crates.io and need no ``sudo``:

.. code-block:: sh

   cargo install tcs-xtce          # the tcs-xtce and xtce-digest commands
   cargo add tcsxtce@=<version>    # the runtime, in a program that uses
                                   # code tcs-xtce generated

``cargo install`` puts the commands in ``~/.cargo/bin``. The runtime
must be the version of ``tcs-xtce`` that generated the code, which the
``=`` keeps it at; ``cargo install --list`` shows that version. A program
that reads XTCE itself, computes digests or runs the run-time codec adds
``tcsxtce-parse`` too, and one that uses the CCSDS time codes
``tcsccsds``.

Python
------

The Python packages come with the ``tcsxtce`` package, for the
system's own ``python3``, 3.10 or later; they aren't on PyPI yet. A
virtual environment needs them added to its path (see `Troubleshooting
<troubleshooting.html#no-module-named-tcsxtce>`__), and `Building and
testing`_ says how to build wheels of them instead. There are three:
``tcsxtce``, the runtime the generated Python imports; ``tcsccsds``,
the CCSDS time codes; and ``tcsxtce_parse``, which reads XTCE. They
install no commands: ``tcs-xtce`` and ``xtce-digest`` are Rust
programs.

``tcsxtce_parse`` is only a bridge to the ``tcsxtce-parse`` crate,
through its extension module,
``tcsxtce_parse._native``: the XML binding at its top, reading XTCE into a
tree and writing it; ``tcsxtce_parse.handler``, reading it with typed
callbacks; ``tcsxtce_parse.dynxtce``, the run-time codec; and
``tcsxtce_parse.digest``, the digest. Its version is the Rust crate's.

What is installed where
-----------------------

Everything installs under ``/opt/tcs``, the tree the TCS packages share
(FHS 3.0's ``/opt/<package>``):

.. list-table:: What is installed where
   :header-rows: 1
   :widths: auto

   * - Under ``/opt/tcs``
     - What
   * - ``bin/tcs-xtce``, ``bin/xtce-digest``
     - The parser and the digest, Rust programs
   * - ``bin/tcs-xtcee``
     - The editor (the `tcs-xtcee manual <tcs-xtcee.html>`__), which finds
       the Python package in ``lib/python3/site-packages`` by itself to run
       the Python codecs it generates
   * - ``sbin/tcs-xtce-links``
     - Links those three into ``/usr/local/bin``, or removes the links
   * - ``include/tcsxtce.h``, ``include/tcsccsds-time.h``
     - The C and C++ headers
   * - ``lib/libtcsxtce.so.2``, ``lib/libtcsxtce.so``,
       ``lib/libtcsxtce.a``
     - The packet runtime for C and C++, shared, under its soname with
       the name programs link with a link to it, and static
   * - ``lib/libtcsxtce-parse.so.2``, ``lib/libtcsxtce-parse.so``,
       ``lib/libtcsxtce-parse.a``
     - Reading XTCE, the digest and the run-time codec for C and C++,
       shared and static as libtcsxtce is, with the packet runtime's
       functions too
   * - ``lib/pkgconfig/tcsxtce.pc``, ``lib/pkgconfig/tcsxtce-parse.pc``,
       ``lib/pkgconfig/tcsccsds.pc``
     - For ``pkg-config``; tcsccsds is header only, so its file gives
       only ``-I``
   * - ``lib/python3/site-packages/``
     - The Python packages ``tcsxtce``, ``tcsxtce_parse`` and
       ``tcsccsds``, for any Python 3.10 or later
   * - ``share/doc/tcs-xtce/``, ``share/examples/tcs-xtce/``
     - This manual, the design, the README and licenses; the examples'
       sources

Compiling and linking C and C++
-------------------------------

A C or C++ program that only runs generated codecs, as flight software
does, links ``libtcsxtce``; one that reads XTCE, computes digests or runs
the run-time codec links ``libtcsxtce-parse`` alone, which carries
``libtcsxtce``'s functions too:

.. code-block:: sh

   cc  prog.c   $(pkg-config --cflags --libs tcsxtce)
   cc  prog.c   $(pkg-config --cflags --libs tcsxtce-parse)
   c++ prog.cpp $(pkg-config --cflags --libs tcsxtce-parse)
   cc  prog.c   $(pkg-config --cflags --libs --static tcsxtce-parse)

``tcsxtce-parse.pc`` names no other library: naming ``libtcsxtce`` too
would link a second copy of Rust's standard library into a static
program.

The headers are straight in the include directory, each named with its
library's prefix: ``tcsxtce`` for both libraries of tcs-xtce, which share
``tcsxtce.h``, and ``tcsccsds-`` for the CCSDS time codes.


Generating code
===============

``tcs-xtce`` reads a mission's XTCE documents and writes the code for
its packets in one language. This chapter says how to run it, what it
checks, and what it can report.


Overview
--------

``tcs-xtce`` reads a mission's XTCE document, or the documents it is split
across, and generates, for one language:

* a **struct per concrete container or meta-command** with one field
  per value the user supplies;
* **decode** and **encode** functions for each struct;
* a **dispatch type** (a *kind*) per inheritance tree, which decodes a
  packet into whichever concrete container or command it matches;
* an **enumeration type** per enumerated parameter or argument type in
  use.

The generated code uses a small runtime: ``tcsxtce::packet`` in Rust,
``libtcsxtce`` and its header ``tcsxtce.h`` in C and C++, and
``tcsxtce.packet`` in Python. ``libtcsxtce`` is the Rust runtime, built
for C by ``rust/tcsxtce-c``.


Running the parser
------------------

.. code-block:: sh

   tcs-xtce INPUT... OUTPUT --lang LANG

   tcs-xtce demo.xtce demo.rs --lang rust
   tcs-xtce demo.xtce demo.h  --lang c
   tcs-xtce demo.xtce demo.py --lang python
   tcs-xtce dt.xtce pus.xtce pus17.xtce pus.rs --lang rust

Each run writes one language. Run it once per language you need.

The parser, ``tcs-xtce``, is a Rust program, from the ``tcs-xtce`` crate
(``cargo install tcs-xtce``) or the packages (see `Installing`_). In a
checkout, ``make`` builds it as ``rust/target/release/tcs-xtce``, as
does ``cd rust && cargo build --release --bin tcs-xtce``.

.. list-table:: tcs-xtce's arguments and options
   :widths: auto

   * - ``INPUT...``
     - The mission's XTCE documents: usually one, or several when the
       mission is split across documents (see `Missions in several
       documents`_)
   * - ``OUTPUT``
     - The file to write, always the last name; ``-`` writes to standard
       output. It may be left out with ``--size-report`` or a
       ``--dump-*`` option and one ``INPUT``. A name
       ending in ``.xtce`` or ``.xml`` is refused, so that leaving
       ``OUTPUT`` out can't overwrite the last document
   * - ``--lang LANG``
     - Required, except with ``--size-report`` and the ``--dump-*``
       options.
       ``rust`` writes a Rust module, formatted with ``rustfmt``
       (which must be installed). ``python`` writes a Python module.
       ``c`` and ``c++`` write the same file: a header that compiles both
       as C11 and as C++.
   * - ``--prefix P``
     - C/C++ only: prefix of every name the header defines (default: the
       root SpaceSystem name, of the last document when there are several,
       in snake_case followed by ``_``, such as ``demo_``)
   * - ``--skip-unsupported``
     - Leave out containers and meta-commands that use unsupported XTCE
       features, and the alarms, alarm contexts, validity conditions and
       algorithms a packet can't evaluate or list (see Alarms, Validity
       conditions and Algorithms), with a warning, instead of failing. A loop in the
       documents is never left out: a type, container or meta-command
       that inherits from or includes itself, an aggregate that contains
       itself, or streams that feed one another always fail the run,
       naming what is in the loop. Nor is an issue in the documents,
       which always fails the run (see `Issues in the documents`_).
   * - ``--resolve-open ISSUE:RESOLUTION[,...]``
     - Resolve what XTCE leaves undefined, incomplete, ambiguous or
       contradictory another way than the default, such as
       ``--resolve-open=overlap:runtime-error,unused-bits:must-be-zero``; it may
       be given more than once, and a later resolution of an issue wins (see
       `Resolving open issues: --resolve-open`_)
   * - ``--match-implementation DEPARTURE:IMPLEMENTATION[,...]``
     - Copy another implementation's departure from XTCE, such as
       ``--match-implementation=element-namespace:yamcs``, which reads
       elements in any namespace or none; it may be given more than once
       (see `Matching other implementations: --match-implementation`_)
   * - ``--allow-behaviour KIND[,...]``
     - In a build without the ``behaviour`` feature, read documents with
       these kinds of behaviour instead of refusing them: ``alarms``,
       ``algorithms``, ``calibrators``, ``verifiers``, or ``all``; it may
       be given more than once (see `Structure and behaviour:
       --allow-behaviour`_)
   * - ``--size-report``
     - Write a size report instead of code (see `Size report`_), to
       ``OUTPUT`` or standard output
   * - ``--dump-model``
     - Write the resolved model the code is generated from instead of
       code, to ``OUTPUT`` or standard output, as canonical text, for
       testing the parser (see `tcs-xtce in Rust
       <rust-migration-design.html>`__); its form is described in
       ``rust/tcsxtce-parse/src/dump.rs`` and may change with the model
   * - ``--dump-types``
     - Write every parameter and argument type of the documents instead,
       each resolved alone, or the error it gives, as the same canonical
       text: the first stage of the model. The documents need not
       compile
   * - ``--dump-containers``
     - Write every telemetry container instead, each compiled alone as
       the parser compiles it before it finishes the mission, as the
       same canonical text: the second stage
   * - ``--dump-commands``
     - Write every meta-command and message instead, each compiled as the
       parser compiles it after the telemetry containers, as the same
       canonical text: the third stage

   * - ``--dynamic-allocations true|false``
     - Whether the generated code may allocate heap memory at any time
       (``true``, the default) or only during initialization (``false``).
       See `Code without dynamic allocation`_
   * - ``--source-name NAME``
     - Mission file name recorded in the generated headers (default: the
       ``INPUT`` file names)
   * - ``--fatal-warnings``
     - Fail if there is any warning, as GNU ld's option of the name does:
       every warning is still printed, nothing is written, and the exit
       status is 1

By default the parser stops if any container or meta-command uses an
unsupported construct, and lists every such construct with its cause.
`Not implemented`_ lists the constructs, and what
``--skip-unsupported`` does with each.

It warns, on standard error, and writes the code all the same, where a
document leaves the generated code to guess:

* binary data whose size another value gives, where nothing bounds that
  value below the maximum field size -- no ``ValidRange``, and a width
  that allows more -- so that its buffer is the maximum field size, which
  the document does not state (give the size a ``ValidRange``).

A string always states its maximum, as XTCE requires. ``--skip-unsupported``
warns of each construct it leaves out too. ``--fatal-warnings`` turns every
warning into a failure, for a build that must know each buffer's size.


Missions in several documents
-----------------------------

Large missions often split their XTCE across documents: one of data types,
one of the packet header, and one per service or application, each building
on the others. Yamcs loads such a mission from a list of documents, and
``tcs-xtce`` reads it the same way. The root SpaceSystem of each document
sits at the top of one tree, so a reference in one document can name a
definition in another (the ``split-mission`` example, under `Examples`_,
is one such mission):

.. code-block:: xml

   <!-- dt.xtce -->
   <SpaceSystem name="dt"> ... <IntegerParameterType name="uint16"> ...

   <!-- pus.xtce -->
   <SpaceSystem name="PUS"> ... <SequenceContainer name="pus-tm"> ...

   <!-- pus17.xtce -->
   <SpaceSystem name="PUS17"> ...
     <SequenceContainer name="are-you-alive-report">
       <BaseContainer containerRef="/PUS/pus-tm"> ...
       <ParameterRefEntry parameterRef="..."/> <!-- of type /dt/uint16 -->

* An absolute reference, such as ``/PUS/pus-tm``, starts with the name of a
  document's root SpaceSystem under ``--resolve-open
  absolute-path:root-named``. XTCE doesn't say whether the first name is
  instead that of a SpaceSystem within the root (`undefined 101`_), so
  tcs-xtce refuses an absolute path by default; give
  ``absolute-path:root-named`` for this example.
* A relative path, such as ``../cfs-ccsds/cfs-cmd``, names what it
  points to from the SpaceSystem it appears in. Yamcs also looks one
  that doesn't start with ``.`` or ``..``, such as ``cfs-ccsds/cfs-cmd``,
  up from each enclosing SpaceSystem, to the top of the tree, which
  documents written for it rely on; XTCE doesn't say whether it is
  (`undefined 91`_). By default tcs-xtce refuses such a path where only
  that search finds what it names; ``--resolve-open path-scope:upward``
  searches as Yamcs does, and ``path-scope:exact`` names only what the
  path points to, as the Element Description (3.3.1 b: "a qualified
  NameReference refers to an item specifically pointed to by the path")
  says. A path that starts with ``.`` or ``..``, or an absolute path,
  names the same under every reading.
* An unqualified name is looked up in the SpaceSystem it appears in and
  then in each enclosing one, as the Element Description (3.3.1 a)
  says; ``--resolve-open name-scope:local`` looks in that SpaceSystem
  alone, as the schema says (see `Resolving open issues:
  --resolve-open`_).
* Two documents can't have root SpaceSystems with the same name.

Code is generated for the packets of every document, in one file. List the
documents in the order they build on each other (types, headers, then
services), since the mission, the default C ``--prefix`` and the generated
module's description are named for the last; the order changes nothing
else. Two programs agree on the mission's packets when they used the same
set of documents, which the digest of the set checks (see `xtce-digest`_).


Including documents: XInclude
-----------------------------

A SpaceSystem may also be kept in a file of its own and included where
it belongs with XInclude, which XTCE says is available at the
SpaceSystem element (the XTCE 1.3 schema, line 172; the Element
Description, 4.2.4 and 4.2.5, p. 4-3), though not which of XInclude's
features apply (see `reading-incomplete-5`_). tcs-xtce reads it under
``--resolve-open xinclude:xml``; by default it refuses every
``xi:include`` (``xinclude:reject``), naming it, its file and line, and
that option.

.. code-block:: xml

   <!-- sat.xtce -->
   <SpaceSystem name="Sat" xmlns="http://www.omg.org/spec/XTCE/20250214"
       xmlns:xi="http://www.w3.org/2001/XInclude">
     <TelemetryMetaData>
       ... <ParameterRefEntry parameterRef="Power/Volts"/> ...
     </TelemetryMetaData>
     <xi:include href="subsystems/power.xtce"/>
   </SpaceSystem>

   <!-- subsystems/power.xtce -->
   <SpaceSystem name="Power" xmlns="http://www.omg.org/spec/XTCE/20250214">
     <TelemetryMetaData> ... <Parameter name="Volts" .../> ...
   </SpaceSystem>

.. code-block:: sh

   tcs-xtce --resolve-open xinclude:xml --lang c sat.xtce sat.h

``sat.xtce`` is then read as though ``power.xtce``'s SpaceSystem stood
in place of the ``xi:include``, as ``/Sat/Power``. This is XInclude 1.0
(W3C Recommendation, second edition, 2006) with ``parse="xml"`` of a
local file:

* An ``xi:include`` stands for a SpaceSystem, so it may be only where a
  SpaceSystem may: in a SpaceSystem, after its ``Header``,
  ``TelemetryMetaData``, ``CommandMetaData`` and ``ServiceSet``. The file
  it names must hold a SpaceSystem as its root element. The schema
  allows ``xml:base``, which XInclude puts on what it includes, only on
  a SpaceSystem, so nothing else included would be valid XTCE.
* ``href`` names the file, relative to the directory of the file that
  includes it, or absolute; a ``file:`` URL (``file:///path``) may name
  it too, and ``%`` escapes are decoded.
* An included file may include others. A file that includes itself,
  directly or through others, is refused, naming each include of the
  loop, such as ``a.xtce: 3:3 includes b.xtce, b.xtce: 4:3 includes
  a.xtce``; one file included from two places is not a loop.
* Each included file is read as a document of its own: its namespace
  declarations are its own, and its elements must be in XTCE 1.3's
  namespace as the top file's are.
* A message about an included element names the included file and its
  line: a reading error as ``sat.xtce: 8: in subsystems/power.xtce at
  3:7 (included here): ...``, giving the line of the top file's
  ``xi:include`` and then the included file's own, and an issue the
  parser finds as ``subsystems/power.xtce: 3:7: ...``.

Everything else XInclude has is refused as not supported, naming the
``xi:include``: ``parse="text"``, ``xpointer``, ``encoding``,
``accept`` and ``accept-language``, an ``xi:fallback``, any other
element or text inside an ``xi:include``, other attributes on it, an
absent or empty ``href``, a fragment identifier (``#``), and URLs other
than of a local file. An ``xml:base`` in force at an ``xi:include`` is
refused too, as it would change where ``href`` is found from.

Includes are followed only where the document has a file to find them
from: the command line, and in Rust ``Document::read_at`` with the
file's path, whose document ``Mission::from_documents_opts`` reads
with its includes in place. A document given as bytes (``Document::
from_bytes``, and the C and Python run-time codecs, which take documents
in memory) has no directory to find an ``href`` from, so its includes
are refused under every reading. ``xtce-digest`` digests each document
as written, so it refuses one with an ``xi:include``, whose digest
wouldn't cover what it includes; the run-time codec's digest of a
mission read with its includes in place covers them. The editor,
``tcs-xtcee``, checks and edits each document by itself and keeps an
``xi:include`` as written, reporting it as one it doesn't follow.


Issues in the documents
-----------------------

What tcs-xtce reads as going against XTCE's rules is refused as invalid
rather than as unsupported: ``--skip-unsupported`` skips only what
tcs-xtce can't do, never such an issue, and one fails the run with or
without it, as a loop does. tcs-xtce's reading may be what is at fault:
each message says what was found and what XTCE says, so that it can be
judged. These issues are

* a reference that names nothing, in an entry, a criterion, a size, a
  trigger or anywhere else; two items of one name where XTCE says names
  must be unique; and a name the schema's ``NameType`` doesn't allow;
* two inputs of one ``InputSet`` with one name, in any algorithm: a
  criterion's, a ``CustomAlgorithm``'s, a ``CustomAlarm``'s, a
  checksum's, a transform's, a stream's, or a verifier's, context's or
  transmission constraint's. An input is named by its ``inputName``,
  else by the last part of what it reads, and a ``Constant`` by its
  ``constantName``, so ``A/Temp`` and ``B/Temp`` without an
  ``inputName``, or a parameter and an argument both called ``Temp``,
  have one name. XTCE doesn't say that inputs' names must differ, but
  an application is given the inputs by name (a hook's inputs, the C
  bridge's ``xtce_dyn_verifier_condition_input``, Python's
  ``verifiers``) and could not tell the two apart. No reading of such an
  ``InputSet`` is reasonable, so this is refused with no
  ``--resolve-open`` choice to relax it (`reading-undefined-103`_); the
  message names both inputs:
  give one of them an ``inputName`` of its own, or a ``Constant``
  another ``constantName``;
* a type that doesn't fit what uses it: a ``baseType`` of another kind,
  a ``DimensionList`` on a value that isn't an array or with the wrong
  number of dimensions, an index or member that the type doesn't
  have, ``ChangeAlarmRanges`` or alarm ranges on a value that isn't an
  integer or a float, or a size or comparison from an argument outside
  a command, where there are no arguments;
* a contradiction: an ``EndingIndex`` before its ``StartingIndex``, a
  range with two minimums or two maximums, an encoding and a
  ``byteOrder`` that disagree, entries that take more than the
  container's ``SizeInBits``, a transformed container that takes the
  rest of the packet with entries after it, an entry of a repeated
  container located from the end of the packet (under ``--resolve-open
  end-unsized-container:packet-end``), which every copy would place on
  the same bits, an ``InvertAlgorithm`` on a
  ``VariableFrameStream``, which can't be inverted, a sync pattern
  that lies outside its frame or is empty, though its
  ``patternLengthInBits`` must be positive, or an entry located from the
  next entry (``nextEntry``) with no entry after it in its entry list
  (see `reading-undefined-28`_);
* a value that is invalid in itself: text that isn't hexBinary, a size,
  count or offset that is negative or zero where it must be positive
  (a string ``SizeInBits`` of ``-1`` among them), two enumeration labels
  of one value or whose ``value`` to ``maxValue`` ranges overlap
  (`undefined 20`_), a size or count that an assignment in a repeated
  container fixes (under ``--resolve-open included-assignment:fixed``)
  at a value no copy could have -- not a whole, non-negative number of
  its units, or more than its largest -- a ``LinearAdjustment`` that
  isn't finite, a value a
  type or its encoding
  can't hold, a malformed spline or ``MathOperation``, an operand of one
  that is a string, binary data, an array or an aggregate
  (`undefined 56`_), or a
  ``matchPattern`` whose syntax is invalid (one that uses what isn't
  supported, a backreference or look-around, is unsupported instead).

``AncillaryData`` whose name starts ``tcs-xtce.`` is not an issue but
unsupported (see Ancillary data under `Supported XTCE`_).

The parser checks every definition, whether or not anything uses it, as
a compiler refuses an invalid function that nothing calls: every
parameter type, argument type, parameter, algorithm, service, container
and meta-command. An issue in one that nothing uses fails the run, and
what tcs-xtce refuses in one, as unsupported or as a ``--resolve-open``
``reject``, is refused as it is where a packet uses it, or, under
``--skip-unsupported``, listed with what was skipped. Two things are left
for where a packet uses a definition, as only a packet gives them a
meaning: a type without a data encoding (``no-encoding`` and
``time-no-encoding``), refused only where a packet lays it out; and what
binds a definition to a packet's values, such as an alarm's context
criteria, a ValidityCondition, an algorithm's inputs and the checks
(ErrorDetectCorrect) of an abstract container. It lists every issue it
finds, under ``issues in the XTCE documents``, and writes nothing.

Each issue, each construct listed as unsupported and each loop starts
with where the definition it is in starts: the file, then the line and
column of its start tag, as an error reading the XML gives them, such as
``app.xtce: 12:5: container /app/Status: ...``. The definition is the
container, meta-command, message, stream, algorithm, parameter or type
that holds the problem, not the element inside it. The run-time codec
reads documents rather than files, and names each as its caller does: by
its file's path, as ``standard input``, or by a name of the caller's
own; a caller with only the documents' text has them named
``document 1``, ``document 2`` and so on. It says where the containers
and meta-commands it can't run are too. A problem in a type that a container
uses, and an alarm, alarm context or validity condition a packet can't
evaluate, is placed at the container. A name that isn't an XTCE name is
placed at the element that has it. A name given twice where XTCE allows
it once is placed at the second definition, and says where the other is
after it, so that both can be found, as in
``app.xtce: 40:5: SpaceSystem /app: two containers are named 'Packet'``
and then ``(the other at app.xtce: 12:5)``. Two documents whose root
SpaceSystems have one name are placed so too. Documents built in code,
rather than read, have no places.

Issues are their own class of error
everywhere: ``Error::Invalid`` in Rust, ``XTCE_DYN_ERROR_MODEL_INVALID``
in C and ``InvalidError``, a ``ValueError``, in Python.

Where an issue is, as numbers
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A program that reads a mission with the run-time codec gets where each
issue is as numbers and names as well as in the message, so that it can
point at the place itself, as an editor does:

* the document it is in, by its place in the order the documents were
  given, from 0;
* the name of the file it is in: the document's own name, or, for a
  place in a file an ``xi:include`` put in place, that file's;
* its line and column, from 1, the column counting characters, not
  bytes, as an error reading the XML counts them.

Every error that reading a mission gives carries these, for each issue
it lists: one that can't be read, what isn't supported, an issue and a
loop. An issue that isn't in one document, such as an argument that
isn't usable, has no document; one about a document as a whole, such as
one that couldn't be read at all, has no line and column. The message
keeps the form it always had, ``NAME: LINE:COLUMN: ...``, as compilers
write theirs.

Rust
   ``Mission::read_from``, ``read_from_with`` and ``read_from_opts`` take
   each document as a pair of its name and its reader, the name
   anything that becomes a ``DocumentName``: a ``&str`` or ``String`` of
   the caller's own, ``DocumentName::file(path)`` for a file, or
   ``DocumentName::standard_input()``; ``dynxtce::numbered(readers)``
   names readers alone ``document 1`` and so on.
   ``Mission::from_documents``, ``from_documents_with`` and
   ``from_documents_opts`` take ``&[(DocumentName, Document)]``. Each
   ``Error`` variant -- ``Read``, ``Unsupported``, ``Invalid`` and
   ``Cycle`` -- holds a ``Reason``, whose ``issues()`` (also
   ``Error::issues()``) lists each ``Issue``: its ``location``, an
   ``Option<Location>`` of ``document``, ``name`` and ``position``, an
   ``Option<Position>`` of ``line`` and ``column``, and its
   ``message``, without where. ``Reason::heading()`` gives the heading of
   a list, such as ``issues in the XTCE documents:``, and ``None`` for
   one issue alone.
C
   Each document is an ``xtce_dyn_document``, its ``name`` (NULL to
   number it) and ``text``, which ``XTCE_DYN_DOC(name, p, n)`` makes.
   The ``xtce_dyn_result`` of a mission that couldn't be read holds the
   first issue's ``document`` (``SIZE_MAX`` for none), ``line`` and
   ``column`` (0 for none), and the number of ``issues``; the read
   functions' last argument, an ``xtce_dyn_read_error **``, if not NULL,
   is given every issue, which ``xtce_dyn_read_error_issue`` (an
   ``xtce_dyn_issue`` of the three numbers), ``xtce_dyn_read_error_name``,
   ``xtce_dyn_read_error_message`` and ``xtce_dyn_read_error_text`` (the
   whole message) give one by one, into the caller's buffer for text;
   ``xtce_dyn_read_error_free`` frees it. No call keeps an error for a
   later one to ask about.
C++
   ``tcsxtce::Mission::make(docs, resolve, dynamic, matched, names)``
   names the documents by ``names``, one for each, or numbers them; its
   ``std::expected`` error, a ``tcsxtce::Error``, gives ``document()``,
   ``name()``, ``line()``, ``column()`` and ``issues()``, a vector of
   ``tcsxtce::Issue``.
Python
   ``Mission(docs, names=[...])`` names the documents, one name for each,
   or numbers them. The exception reading raises, ``InvalidError`` or
   ``ValueError``, carries ``document``, ``name``, ``line`` and
   ``column``, its first issue's, each ``None`` where it isn't known, and
   ``issues``, a list of ``Issue``, each with those and its ``message``.


Values as text, fields by name, and packets in hexadecimal
----------------------------------------------------------

Tools and tests that run the run-time codec, such as a conformance
suite's adapter or a test script, give and take values as text and
packets as hexadecimal digits. The Rust crates have what they need, so
that each tool doesn't convert values its own way. The C and Python
bridges don't have these yet.

**A value as text.** A value's text is what a document's
``initialValue`` attribute holds for its type: XTCE's own text for a
scalar, and the JSON that XTCE 1.3 gives an array's or an aggregate's
``initialValue`` in. ``Mission::read_text(&Type, text, each)`` reads it
with the same reader as a document's ``initialValue``, and with the
readings of ``--resolve-open`` the mission was read with: a document's
value and a tool's mean the same. It gives each scalar, as a
``Datum``, to ``each(place, Option<Datum>)``, in the order of the
value's slots. ``Mission::value_text(&Type, &[Option<Datum>], &mut dyn
fmt::Write)`` writes a value from its scalars in that order. Every text
it writes is read back before it is given, so it always reads back as
the same value; a value with no such text is refused with
``ValueError::Write``, saying why, rather than written in a form of its
own. The forms are:

.. list-table:: A value's text
   :header-rows: 1
   :widths: auto

   * - Kind
     - Text
     - Refused
   * - Integer, of any size
     - Base 10, such as ``-128`` or ``340282366920938463463374607431768211455``
     - In JSON, one outside 64 bits, which the reader of an
       ``initialValue``'s JSON doesn't take
   * - Float
     - ``xs:double``'s canonical form, the fewest digits that read back
       as the same double: ``1.0E-1``, ``-0.0E0``, ``INF``, ``-INF``,
       ``NaN``
     - In JSON, NaN and the infinities, which JSON has no form for. A NaN
       reads back as a NaN, without its sign and payload
   * - Enumeration
     - Its label; a value no label has exactly is written as its number,
       which ``--resolve-open enum-number`` decides about
     - A value that no form reads back as
   * - Boolean
     - The type's own string, ``oneStringValue`` or ``zeroStringValue``,
       else ``true`` or ``false``; in JSON, ``true`` or ``false``
     - Under ``--resolve-open boolean-values:reject``, the default, a
       boolean whose strings aren't ``true`` and ``false``, as a document's
       is
   * - String
     - The string, with each backslash doubled, as XTCE's C escapes read
       it; in JSON, a JSON string
     - One that doesn't fit its field, or its type's character count or
       pattern
   * - Binary
     - ``hexBinary``, upper-case
     - One shorter than a fixed size, unless ``--resolve-open
       initial-binary-short:pad``
   * - Relative time
     - An ``xs:duration`` of seconds, such as ``PT1.5S`` or ``-PT0S``
     - NaN and the infinities
   * - Absolute time
     - An ``xs:dateTime`` of UTC, such as ``2020-01-01T00:00:00.5Z``
     - One outside years 1 to 9999; for the TAI, GPS and J2000 epochs,
       one before 1972, past the leap-second table or in a leap second
       (``23:59:60``), which ``xs:dateTime`` as tcs-xtce reads it doesn't
       give; one whose type counts from another value
   * - Array
     - A JSON array, nested a level for each dimension in the document's
       order, the last fastest, under ``--resolve-open
       json-dimensions:nested``
     - One of more than one dimension under ``json-dimensions:reject``,
       the default; one of more than one dimension, one of whose sizes
       another value gives; one of fixed size some of whose elements
       have no value
   * - Aggregate
     - A JSON object of its members, in order, leaving out those with no
       value
     -

Binary data whose size, and an array whose count, another value gives
are read whole, taking the size the text gives, whatever
``--resolve-open initial-binary-size`` and ``initial-array-count`` say:
those govern a document's ``initialValue``, which must be fitted to a
size the document doesn't know, while text given at run time carries
its own size, as their ``current`` reading takes it. Every other point
is read as the mission's readings say, as a document's ``initialValue``
is. Under ``--resolve-open boolean-values:reject``, the default, that
means a boolean outside JSON whose type's strings aren't ``true`` and
``false`` is refused both ways -- and XTCE's default strings are
``True`` and ``False``, so under the default reading every such
boolean is; ``boolean-values:either`` reads and writes them. The
members of an aggregate that its JSON leaves out start with their
type's ``initialValue``, as they do in a document, or with no value
where the type gives none. Reading and writing text
allocate, as the reader does: they are for tools, not for programs that
mustn't allocate once started, which give and take ``Datum`` values.

**Fields by name.** ``Mission::set_field(&mut Store, node, name, Form,
Datum)`` and ``Mission::get_field(&Store, node, name, Form)`` give and
get a field of a container or meta-command by the name
``Mission::entry`` takes, such as ``Voltage`` or ``Att.q[2]``; ``Form``
says whether the value is the engineering value
(``Form::Engineering``) or the raw one (``Form::Raw``). An engineering
value the store lacks, but that a restriction criterion of the node
fixes, is given as ``Mission::required`` gives it.
``Mission::set_field_text`` and ``Mission::get_field_text`` do the same
with the value's text, for a scalar or, as an engineering value, an
aggregate's or array's whole; setting checks every slot of the field
before it changes any. Each refusal is a ``ValueError`` that names the
field as ``NAME of CONTAINER`` and says what was expected:
``ValueError::Kind`` gives the kind the field holds and the kind given,
``Set`` what setting the slot refused, ``Read`` what the reader of an
``initialValue`` says of the text, and ``Lookup`` a field the node
doesn't have.

**A packet in hexadecimal.** ``tcsxtce::hex::packet_from_hex(text)``
reads a packet written as two hexadecimal digits for each octet, upper or
lower case, such as ``01c0FF``, and refuses anything else with a
``HexError`` that says what it found and where: ``Empty``, ``Odd`` for
an odd number of digits, and ``NotHex``, giving the place and the
character, for a space, a separator, a ``0x`` prefix, a sign or any
other character. ``packet_from_hex_into(text, &mut buf)`` writes into
the caller's buffer and allocates nothing, refusing with ``TooLong`` a
packet the buffer can't hold and writing nothing into it unless the
text is good. This is apart from the ``hexBinary`` of a document's
values.


Showing values as text: NumberFormat
------------------------------------

An integer or float type's ``ToString`` gives a ``NumberFormat``: how a
value of the type is shown to people, as on a display. tcs-xtce reads
it, and the runtimes show a value with it, writing the text into the
caller's buffer, allocating nothing, and returning any error as a value.
Every attribute is read, each with the schema's default where it is left
out: ``numberBase`` (``Decimal``), ``minimumFractionDigits`` (0),
``maximumFractionDigits`` (no upper bound), ``minimumIntegerDigits`` (1),
``maximumIntegerDigits`` (no upper bound), ``negativePrefix`` (``-``),
the other prefix and suffixes (none), ``showThousandsGrouping`` (false)
and ``notation`` (``normal``). The integer part is padded to
``minimumIntegerDigits`` with zeros. A derived type's ``ToString``
replaces its base type's, as the Element Description's inheritance rules
say; a type without one has no format.

What XTCE leaves open is read through ``--resolve-open``, each setting
refusing by default what relies on its point:

* ``number-format-rounding`` and ``number-format-negative``
  (`reading-incomplete-11`_): how digits beyond
  ``maximumFractionDigits`` are dropped, and how a negative value is
  shown in another base;
* ``number-format-symbols`` (`reading-undefined-124`_): the characters
  of the fraction's separator, the thousands groups, NaN and the
  infinities, hexadecimal digits from 10 to 15, and any mark of a base
  other than 10;
* ``number-format-exponent`` (`reading-undefined-125`_): scientific and
  engineering notation;
* ``number-format-zero`` (`reading-undefined-126`_): the prefix and
  suffix of zero and of negative zero;
* ``number-format-unbounded`` (`reading-ambiguous-103`_): a fraction with
  no ``maximumFractionDigits``;
* ``number-format-overflow`` (`reading-incomplete-13`_): more integer
  digits than ``maximumIntegerDigits``;
* ``number-format-no-integer`` (`reading-incomplete-14`_): a zero
  integer part with a ``minimumIntegerDigits`` of 0;
* ``number-format-twos-affixes`` and ``number-format-twos-size``
  (`reading-incomplete-15`_ and `reading-incomplete-16`_): the prefixes
  and the size of a two's complement.

A least number of digits above the most is refused as invalid, as no
value can be shown with both. A float is rounded from its exact binary
value, not from its shortest decimal form: 2.675, whose double is just
below it, is 2.67 to two places. A fraction, thousands grouping, or
scientific or engineering notation in a base other than 10 isn't
supported, nor are scientific notation with a ``minimumIntegerDigits``
of 0 and engineering notation with a ``minimumIntegerDigits`` other than
1 or with a ``maximumFractionDigits``, whose digits have no reading yet.
Reading a document refuses a type only where a value it can have
reaches one of these points: an integer type's values are those its
encoding and calibrator give, a float type in an integer encoding
without a calibrator has whole values only, and any other float type may
have any value. NaN, the infinities and negative zero, which almost
every float type can hold, are refused where such a value is shown,
with ``Unformattable``, rather than when the document is read, and so is
a negative float shown as zero once rounded.

The runtimes:

Rust
   ``tcsxtce::packet::NumberFormat`` holds a format, its attributes as
   fields and each setting's reading as an enumeration of its own
   (``FractionRounding``, ``NegativeBase``, ``Symbols``, ``ExponentForm``,
   ``UnboundedFraction``, ``ZeroSign``, ``IntegerOverflow``,
   ``NoInteger`` and ``TwosAffixes``), with ``size_in_bits``, the size of
   a two's complement, and ``float_bits``, the size of the float a value
   is, 32 for single precision; ``NumberFormat::DEFAULT`` is every
   attribute left out, every reading ``reject``, and a float size of 64.
   ``format_int(&format, i128, field, &mut [u8])``, ``format_uint``
   (``u128``) and ``format_float`` (``f64``) write the text and return
   its length, or a ``PacketError``: ``Unformattable``, its message
   saying why, ``OutOfRange`` for a negative value beyond its two's
   complement size, or ``NoSpace``.
C and C++
   ``xtce_pk_number_format`` holds a format, its prefixes and suffixes
   ``NULL`` for none, its maximums ``XTCE_PK_NO_MAXIMUM`` for no upper
   bound, and each reading an ``XTCE_PK_FORMAT_`` constant, its name the
   reading's in capitals, ``XTCE_PK_FORMAT_REJECT`` (0) for each
   ``reject``; ``xtce_pk_format_int``, ``xtce_pk_format_uint``,
   ``xtce_pk_format_i128``, ``xtce_pk_format_u128`` and
   ``xtce_pk_format_float`` write the text and its NUL into the buffer
   and return 0 or an ``XTCE_PK_`` code, filling in the ``xtce_pk_error``,
   whose ``detail`` says why for ``XTCE_PK_UNFORMATTABLE``.
Python
   ``tcsxtce.packet.NumberFormat(...)`` takes the attributes as keywords,
   each with the schema's default, and the readings as ``rounding``,
   ``negative``, ``symbols``, ``exponent``, ``unbounded``, ``zero``,
   ``overflow``, ``no_integer`` and ``twos_affixes``, each named as
   ``--resolve-open`` names it and ``"reject"`` by default, with
   ``size_in_bits`` (0) and ``float_bits`` (64) as in Rust; its
   ``format(value, field="value")`` returns the text or raises
   ``PacketError``.
The run-time codec
   ``Type::number_format()`` gives a type's format, with the readings
   the mission was read with, and ``Type::format(Datum, &mut [u8])``
   shows a value of it, failing with ``FormatError``: ``NoFormat``,
   ``NotNumber`` or ``Packet``. In C, ``xtce_dyn_type_format(m, type,
   &datum, buf, cap, &len)`` does the same, failing with
   ``XTCE_DYN_ERROR_NO_FORMAT`` or ``XTCE_DYN_ERROR_FORMAT``, whose
   ``packet`` is the ``XTCE_PK_`` code; in C++, ``Mission::format(type,
   datum)``; in Python, ``Mission.format(type_or_slot, value)``.
Generated code
   Each integer or float type with a ``ToString`` that the code uses has
   a constant holding its format, named for the type in capitals with
   ``_FORMAT`` after: ``pub const VOLTS_FORMAT:
   pk::NumberFormat<'static>`` in Rust, ``static const
   xtce_pk_number_format prefix_VOLTS_FORMAT`` in C, and ``VOLTS_FORMAT =
   pk.NumberFormat(...)`` in Python, which the runtime's functions show
   values with.


Code without dynamic allocation
-------------------------------

Flight software often may not allocate heap memory once it has started.
``--dynamic-allocations false`` generates code for those programs: it
allocates nothing after initialization.

Rust
   Arrays, strings and binary fields become ``FixedVec<T, N>``,
   ``FixedString<N>`` and ``FixedBytes<N>`` (from ``tcsxtce::fixed``, also
   exported by ``tcsxtce::packet``). These hold up to ``N`` elements inline
   and dereference to ``[T]``, ``str`` and ``[u8]``. Build them with
   ``try_from`` or ``push``, which fail instead of growing.
   ``Packet::decode``, ``encode`` and ``Display`` then never allocate.
   During initialization, create a ``Codec`` with
   ``Codec::for_packet::<P>()``: its output buffer already fits the
   largest packet, so encoding never grows it. Decode with
   ``P::decode(&bytes)`` rather than ``Codec::load``, which grows the
   input buffer for input longer than it, and avoid
   ``Packet::to_bytes``, which returns a new ``Vec``.
C and C++
   The generated code never allocates, so both values produce the same
   header.
Python
   Every Python object lives on the heap, so ``false`` is rejected for
   ``--lang python``.

``tests/packet_check.sh`` runs the demo mission's codecs generated both
ways and checks that they give identical results. The check fails if the
code generated with ``false`` allocates while decoding, encoding or
describing a packet.

The run-time codec
   Allocates nothing once its stores, scratches, monitors, streams and
   value spaces are made, failures and their messages included, unless
   the mission is read with dynamic allocations, a designation made at
   setup and off by default: ``Options::dynamic_allocations`` with
   ``Mission::read_from_opts`` in Rust, the
   ``XTCE_DYN_DYNAMIC_ALLOCATIONS`` flag of
   ``xtce_dyn_mission_read_opts`` in C,
   ``tcsxtce::DynamicAllocations::On`` in C++'s ``Mission::make``, and
   ``Mission(docs, dynamic_allocations=True)`` in Python. It governs
   string and binary values with no largest size of their own: with it
   they start empty and grow, and without it they have room for the
   maximum field size from the start. No array allocates, as every array
   in a packet has a largest count. Lookups are made while setting up,
   and may allocate; a program keeps the handles they give.
   ``Mission::describe_into`` writes an error's message into a buffer
   without allocating. The Python bridge makes Python objects on every
   call, so the option governs only the core codec beneath it. See
   `Run-time Codec Design <runtime-codec-design.html>`__.


Size report
-----------

``tcs-xtce INPUT... --size-report`` writes no code. For each
packet it lists every field with the bits it takes on the wire and the
bits the XTCE document says its values need, to show where the mission
database could make packets smaller. It changes nothing: the codecs
always use the encodings as written.

A field's need comes only from the document:

* an integer needs the fewest bits that hold its ``ValidRange`` (for an
  argument, every range in its ``ValidRangeSet``) in the same encoding,
  or as unsigned when the range has no negative values;
* an enumeration needs the bits for its smallest and largest listed
  values;
* a boolean needs one bit;
* a BCD field needs 8 bits per decimal digit of its largest value, and
  a packed BCD field 4, rounded up to whole bytes;
* a field with a byte order list is rounded up to whole bytes, which its
  encoding requires.

Integers without a ``ValidRange``, floats and binary fields have no
stated need and show ``-``. The ``sizeInBits`` and ``signed`` attributes
of engineering types are not used: XTCE defines them only as hints.
Fixed-size strings are flagged, because shorter strings are padded to
the full size. Bits that ``LocationInContainerInBits`` skips over are
counted separately.

::

   /Sat/Status (container Status): at most 196 bits, 25 bytes
     field  type         bits  needs  saves
     C      /Sat/Count     32     10     22  ValidRange 0..1000
     L      /Sat/Level     16      7      9  ValidRange 0..100, as unsigned
     LE     /Sat/Little    32      9     23  ValidRange 0..300
     O      /Sat/Open      16      -         no ValidRange
     M      /Sat/Mode       8      3      5  values 0..5
     F      /Sat/Flag       8      1      7  boolean
     N      /Sat/Name      64      -         fixed size: strings shorter than 8 bytes are padded
     ...
     right-sized fields save 74 bits: at most 122 bits, 16 bytes

``=`` after a field name marks a constant: a value fixed by a
restriction criterion or argument assignment, or a ``FixedValueEntry``.
A summary at the end names the packets that would be whole bytes
smaller, and the integer types that have no ``ValidRange`` and so could
not be checked. A size report refuses what generating code refuses,
so that it never describes a packet the code would not have; with
``--skip-unsupported``, containers and meta-commands with unsupported
constructs are listed rather than analysed. Savings for packets whose
entries are placed with ``LocationInContainerInBits`` assume the layout
is repacked.

Using the generated code:

* **Rust**: add the file as a module (``mod demo;``) in a crate that
  depends on ``tcsxtce``, the packet runtime.
* **C and C++**: include the header with ``cpp/include`` on the include
  path; it includes the runtime's header, ``tcsxtce.h``. Link with
  ``libtcsxtce`` and ``-lm``: ``-ltcsxtce -lm``, as ``pkg-config --libs
  tcsxtce`` gives, statically linked or not: the library is built
  without Rust's standard library (``#![no_std]``) and allocates
  nothing, so it needs no operating system, only the C library's
  ``abort``, ``memcpy`` and the like, and the maths library's
  floating-point environment. Link with ``-Wl,--gc-sections`` too, so
  that a program carries only the part of the library it calls: the
  examples' C programs are 34-580 KB with it and 0.9-7.2 MB without.
  Built with clang and cross-language link-time optimization, as
  ``make size-report`` shows for the examples, they are 3-17% smaller
  again. In this repository ``make -C cpp tcsxtce-lib``
  builds ``cpp/build/libtcsxtce.a`` and ``libtcsxtce.so``.
* **Python**: import the module with the ``tcsxtce`` package, the packet
  runtime, on the path: the ``tcsxtce`` package installs it, and in this
  repository it is in ``python/``, with its extension module, the Rust
  runtime, which ``make python`` builds.

``make packets`` regenerates the demo mission
(``tests/mission/demo.xtce``) into ``rust/tests/mission/demo.rs``,
``cpp/tests/mission/demo.h`` and ``python/tests/mission/demo.py``.


Using the generated code
========================

What the generated code holds, in each language, and the runtime it
runs on: the packet types and their methods, the codec that encodes and
decodes them, the errors they report, and the libraries beside them.


Generated packet types
----------------------

Names are derived from XTCE names, and are the same in every language.
In C and C++, every name the header defines also starts with the
prefix (``demo_Housekeeping``, ``demo_Housekeeping_decode``), because C
has no namespaces.

* Structs and enumeration types use CamelCase (``CCSDSPacket`` stays
  ``CCSDSPacket``, ``ccsds_header`` becomes ``CcsdsHeader``).
* Fields use snake_case. A name reserved in any of the three languages,
  or by the generated code (such as ``data``, ``type`` or ``bytes``),
  gets a trailing ``_``.
* Clashes are resolved by qualifying with the SpaceSystem path, then
  with a numeric suffix.

**Packet structs.** There is one struct per non-abstract
``SequenceContainer`` and per non-abstract ``MetaCommand``. Its fields
are, in packet order:

* every value the container's inheritance chain encodes, base container
  first, with included containers (``ContainerRefEntry``) flattened in;
* **except** values fixed by an ``==`` restriction criterion or argument
  assignment along the chain. These are constants: they are written
  automatically when encoding and checked when decoding. For example,
  the demo's ``Housekeeping`` has no ``apid`` field because its
  ``BaseContainer`` requires ``APID == 100``.

Command structs hold the command's arguments, including those inherited
from base meta-commands that are not assigned. They also hold any
parameters the command container includes. ``FixedValueEntry`` bits are
written automatically; decoding ignores them under ``--resolve-open
fixed-value-check:ignore``, and refuses a packet whose bits differ under
``fixed-value-check:check`` (see `reading-undefined-10`_).

Field types:

.. list-table:: Field types in each language
   :header-rows: 1
   :widths: auto

   * - Engineering type
     - Rust
     - C/C++
     - Python
   * - integer (by encoded size and sign; with a calibrator, by the
       type's ``sizeInBits`` and ``signed``)
     - ``u8`` … ``u128``, ``i8`` … ``i128``
     - ``uint8_t`` … ``int64_t``; over 64 bits ``demo_uint128`` or
       ``demo_int128``, in ``uint8_t bytes[16]`` (see `Integers of more
       than 64 bits`_)
     - ``int``
   * - float (with any encoding), time
     - ``f64``
     - ``double``
     - ``float``
   * - enumerated
     - generated type
     - generated ``int64_t`` typedef
     - generated ``IntEnum``
   * - boolean
     - ``bool``
     - ``bool``
     - ``bool``
   * - string
     - ``String`` (``FixedString<N>``)
     - ``demo_strN``: ``size_t len`` and ``char data[N + 1]``
     - ``str``
   * - binary
     - ``Vec<u8>`` (``FixedBytes<N>``)
     - ``demo_bytesN``: ``uint8_t data[N]``
     - ``bytes``
   * - binary whose size another field gives
     - ``Vec<u8>`` (``FixedBytes<N>``)
     - ``demo_varbytesN``: ``size_t len`` and ``uint8_t data[N]``
     - ``bytes``
   * - array, or entry with a ``RepeatEntry``, of element type ``T``
     - ``Vec<T>`` (``FixedVec<T, N>``)
     - ``demo_<T>_listN``: ``size_t len`` and ``T data[N]``
     - ``list[T]``
   * - aggregate
     - generated struct
     - generated struct
     - generated dataclass
   * - with an ``IncludeCondition``
     - ``Option<T>``
     - ``bool has_<field>`` before the field
     - ``Optional[T]``

The Rust types in parentheses are those generated with
``--dynamic-allocations false``. In them, and in C/C++, ``N`` is the most
bytes (or elements) the field's encoding can hold, so fields need no
allocation. A string's ``data`` always has
room for a terminating NUL, which decoding writes. Encoding uses ``len``,
not the NUL. In the names of list types, ``<T>`` is the element's C type
without the prefix and any ``_t`` (``demo_int16_list6``,
``demo_str8_list4``).

**Field comments.** Every field of a packet struct, and every member of
an aggregate, carries a comment naming it in XTCE, and every packet
type and kind its ``NAME`` (see `Methods`_). Both are stable: tools that
read generated code, such as a test suite's adapters, may rely on their
form, and a change to it is an incompatible change. The comment's text
is::

   Q NAME Q (TYPE[; NOTE][; present only when its include condition holds])

with no spaces around ``NAME``, where:

* ``Q`` marks the name: a backquote in Rust, two backquotes in Python,
  nothing in C and C++.
* ``NAME`` is the field's qualified XTCE name: the parameter's
  (``/Demo/Temperature``); a command argument's, the meta-command's
  qualified name, ``#`` and the argument's name (``/Demo/Arm#Force``);
  a segment of a container's or stream's bits, the container's
  qualified name or the stream's name as the entry gives it, then
  ``#segment`` and the segment's number from 0
  (``/Demo/SegPart#segment0``, ``Downlink#segment0``). For an aggregate
  member it is the member's name (``X``). XTCE names have no
  spaces, so ``NAME`` ends at the first space.
* ``TYPE`` is the qualified name of the field's type (``/Demo/U8``), or
  for a segment the name before ``#``, a space and ``segment``. It ends at the
  first ``;``, or at the closing ``)`` if there is none.
* ``NOTE`` says what the type adds, such as ``absolute time, seconds
  since epoch TAI``.
* ``; present only when its include condition holds`` ends the comment
  of a field or member that may be absent (an ``Option``, a field with
  ``has_<field>``, or ``Optional``).

Each language puts it where its own comments go: Rust in a ``///``
line before the field; C and C++ in a ``/* */`` comment after the
member on its line, or on the lines before the member where that line
would pass 80 columns; Python in a docstring on the line after the
field. For ``/Demo/Temperature``:

.. code-block:: text

   /// `/Demo/Temperature` (/Demo/TemperatureType)
   pub temperature: f64,

   double temperature; /* /Demo/Temperature (/Demo/TemperatureType) */

   temperature: float = 0.0
   """``/Demo/Temperature`` (/Demo/TemperatureType)"""

A comment too long for its line goes on over the next lines, each
starting with ``///`` in Rust, with a space, ``*`` and a space in C, and
with the field's indentation in Python; joining the lines with single
spaces, without those marks, gives the text above.

The ``NAME`` constant is the qualified name of the container or
meta-command, or for a kind its root's: Rust's ``const NAME: &'static
str``, C's ``#define T_NAME "..."`` and Python's ``NAME:
ClassVar[str]``, as in ``/Demo/Housekeeping``. The tests in
``rust/tests/field_comments.rs`` fail if either form changes.

**Values fixed by inheritance.** A packet type's own comment says what
its inheritance fixes, which has no field: the values a derived
container's ``RestrictionCriteria`` or a meta-command's
``ArgumentAssignmentList`` fix, its own and its bases'. It is stable
too, as the field comments are, and is a sentence of its own in the
type's comment (Rust's ``///`` lines, C's ``/* */`` block, Python's
docstring)::

   Fixed by its inheritance: Q NAME Q = VALUE[, Q NAME Q = VALUE ...].

with no spaces around ``NAME``, where ``Q`` and ``NAME`` are as for a
field's comment and ``VALUE`` is the value in canonical text, as
describe writes a value of its type (see `Canonical text`_): an
enumeration's label, ``true`` or ``false``, a quoted string. For the
demo's ``ScienceHousekeeping``::

   Fixed by its inheritance: `/Demo/APID` = 100, `/Demo/PacketType` = TM,
   `/Demo/Mode` = Science.

Values are listed in the order they are fixed, each name and value
once; a value fixed the same in several copies of an included container
is followed by `` in each of its N copies`` (with ``N`` the count). A
name may be listed more than once with different values: a
meta-command's container that includes another meta-command's container
copies in that one's fixed values too, after its own, as the demo's
``Forward`` does with ``SetMode``'s ``/Demo/CCSDSCommand#APID`` = 300.
It wraps over lines as a field's comment does. Types with nothing fixed
have no such sentence.

**Aggregates.** An ``AggregateParameterType`` or
``AggregateArgumentType`` becomes a struct named like the type
(``PositionType``, ``demo_PositionType`` in C), with one field per
member, named like packet fields (snake_case, with a trailing ``_`` for
reserved names). Members are encoded one after another in the order of
the ``MemberList`` and may have any supported type, including other
aggregates, and arrays with ``--resolve-open aggregate-array:allow`` or
``--match-implementation aggregate-array:yamcs``. In Rust the struct derives ``Debug``, ``Clone``,
``PartialEq`` and ``Default``. In Python it is a dataclass, and a field
of an aggregate type defaults to a new instance. In C, each type is
declared after the types it contains. Errors in a member name the
packet field that holds it.

**Repeated containers.** A ``ContainerRefEntry`` with a ``RepeatEntry``
becomes one field: a list of a struct that holds one copy of the
included container's entries, named like the container (or
``<Name>Item`` when a packet already has that name). In the demo,
``Log`` has ``log_record``, a list of ``LogRecord {channel, reading}``.
A repeated container with a ``BaseContainer`` holds its bases' entries,
then its own, and each base's ``RestrictionCriteria`` must hold of every
copy: decoding and encoding fail with ``Mismatch`` otherwise. Its bases
can't have transform algorithms or ``ErrorDetectCorrect``. In the demo,
``Tagged`` repeats ``TaggedTemp``, whose base ``TaggedRecord`` gives each
copy a ``RecKind`` that must be 3.
Each copy is decoded and encoded by the included container's entries,
as the container itself would be, so they can have locations, including
ones that other values give or that follow a value whose size varies,
and entries that overlap where ``--resolve-open overlap`` allows them;
they can include containers whose size varies and transformed data
whose size varies, and hold values in segments. In the demo, each
``PlacedEntry`` in ``Placed`` has ``PlBoth`` overlapping ``PlLen`` and
``PlGap`` and ``PlTail`` ``PlGap`` bits after a text of ``PlLen``
bytes, so a copy may start in the middle of a byte; each
``PlacedMoreEntry`` in ``PlacedMore`` holds ``PmBox``, ``PmSize``
bytes, ``PmWord`` in halves around ``PmMid``, and ``PmZip``,
transformed, ``PmZipLen`` bytes. Entries can have an
``IncludeCondition``, which may read the copy's own values or the
including container's; a member a copy may lack is an ``Option`` in
Rust, ``None`` in Python when absent, and in C has a ``has_<member>``
flag beside it, and is described as ``none`` when absent. In the demo,
each ``CcEntry`` in ``CondCopies`` has ``CcExtra`` when its ``CcFlag``
is 1 and ``CcBonus`` when the packet's ``CcMode`` is 2. Transformed
data an ``IncludeCondition`` holds is refused in a copy. An entry can take its size or count from an
earlier entry of the same copy, as the demo's ``RecordElement`` takes
``RecData``'s from ``RecLen``, or from a value the including container
decodes before the copies; and the criteria of the container's bases can
read such values too. In the demo, ``OuterA`` and ``OuterB`` both
repeat ``OutEntry``, whose ``OutVal`` is ``OutScale`` bytes and whose
base requires ``OutTag`` to equal ``OutScale``; each reads its own
packet's ``OutScale``, and both hold their copies in one struct. A copy
that breaks a criterion other than a comparison of one of its values
with a constant fails with ``Mismatch`` without saying which copy. Gaps
that locations leave are written as zeros. A ``containerStart``
location is relative to the start of each copy.

**Container sizes.** A ``BinaryEncoding`` with a fixed ``SizeInBits`` on
a container (other than one with a ``BaseContainer``) makes it take
exactly that many bits. The bits its entries leave are padding:
encoding writes zeros, and decoding ignores their value but fails with
``Truncated`` if they are missing. Its entries must fit. When their
size varies, or the ``SizeInBits`` is a ``DynamicValue``, it is padded
up to its size at run time, and decoding and encoding fail with
``BadSize`` if its entries take more. A repeated container's size may
come only from an earlier entry of the same copy, and each copy is
padded up to its own: in the demo, each ``SizedRec`` in ``SizedRecs``
is ``SrSize`` bytes, and each ``PadRec`` 6 bytes whatever the size of
its ``PrData``. A repeated container with transform algorithms is the
other way about: its size, on the wire, may come only from a value
read before the copies (see Transform algorithms).

**Arrays and repeated entries.** An ``ArrayParameterType`` or
``ArrayArgumentType``, and a parameter or argument entry with a
``RepeatEntry``, is a list of its elements in the order they are
encoded. An array with several dimensions is flattened: its elements
are in the order of the ``DimensionList``, without further structure.
A ``RepeatEntry`` ``Offset`` puts that many bits between the elements
(not after the last one). Encoding fails with ``BadSize`` unless the list
has exactly the number of elements its type gives, including for a
fixed count, which decoding always fills. Whether encoding takes a value
for each copy of a repeated entry, as here, or one value it writes into
every copy, is a reading of ``--resolve-open repeat-encode``; a
``RepeatEntry`` whose count can be above 1 is refused until one is
chosen (see `reading-ambiguous-107`_).

An array entry with a ``DimensionList`` carries part of the array: the
elements from each dimension's ``StartingIndex`` to its
``EndingIndex``, in the type's index space, last dimension fastest (the
first under ``--resolve-open array-order:column-major``; see
`reading-contradictory-50`_). An ``ArrayParameterRefEntry``'s field
holds just those elements. A program gives a command's arguments
whole, though, so the field of an ``ArrayArgumentRefEntry`` whose
argument and part both have a fixed size holds every element of the
argument, in the order its type lays them out, as the run-time codec's
slots for the argument do. Encoding takes the part from it, failing
with ``BadSize`` unless it holds every element of the argument;
decoding puts the part back, and gives each element the packet doesn't
hold the value the field starts with: the argument's ``initialValue``,
else its type's, else its element type's starting value, else zero or
empty. The field of an argument's entry whose part or array has a size
another value gives, or which a ``RepeatEntry`` repeats, holds just the
part, as a parameter's does. In the demo, ``MatrixMiddle``'s
``Matrix`` is rows 1..2 and columns 1..2 of a 3×4 parameter, so its
field holds 4 elements, and ``Fill``'s ``Slots`` field holds elements 2
to ``Last`` of 6, as ``Last`` gives the part's size.

**Sizes and counts from other fields.** XTCE can take a size or count
from another value of the packet with a ``DynamicValue``: an array
dimension's ``EndingIndex``, a ``RepeatEntry`` ``Count``, a binary
encoding's ``SizeInBits``, or the ``DynamicValue`` of a variable string
(the bits the string occupies; its content ends inside them at the
termination character or after its leading size, like a fixed-size
string). The value is ``slope * x + intercept`` (its
``LinearAdjustment``), where ``x`` is the referenced integer parameter
or argument. That value must be decoded earlier in the same packet,
outside any ``IncludeCondition``.

A ``DiscreteLookupList`` can stand in for the ``DynamicValue`` (or, in
a binary or string encoding, for its ``DynamicValue``): ``x`` is then
the ``value`` of the first ``DiscreteLookup`` whose criteria hold, or
``defaultValue`` if none do. Its
comparisons follow the rules of restriction criteria, and in commands
may name arguments (``ArgumentInstanceRef``). In the demo, ``Frame``'s
``FrameBody`` is 2 bytes when ``FrameKind`` is 1, 4 when it is 2 and
empty otherwise, and ``Tune``'s ``Setting`` depends on its ``Mode``.

The referenced value may be a member of an aggregate parameter or
argument, named with XTCE's dot syntax: in the demo, ``Route``'s
``Stops`` are counted by ``RouteHdr.Count`` and its ``Detour`` is
included when ``RouteHdr.Kind`` is 2, and ``Plan``'s ``Points`` are
counted by its argument ``Leg.Count``. Criteria use the same syntax.

Inside an aggregate type, a reference names a parameter or argument, as
XTCE says, and so does a ``DiscreteLookupList``: each reads the values
decoded before the aggregate where it is used, as for a value outside
one: the demo's ``OuterSized`` has its ``Body`` sized by ``OuterLen``.
Yamcs reads a command's reference to a member of an aggregate around an
array as that member, for the array's count; ``--match-implementation
member-reference:yamcs`` does too (see `Matching other implementations:
--match-implementation`_). Without it, such a reference that names no
argument of the command is refused, naming the option.

When the referenced value counts an array or gives the size of a binary
value, encoding computes it from that data's length, and it is not a
field of the generated struct. Criteria, locations and lookups may read
it too: encoding computes it first, and they read the computed value. In the demo,
``SampleCount``, ``PayloadSize``, ``TargetCount``, ``LogCount``,
``BatchCount``, ``WordCount`` and ``Fill``'s ``Last`` are computed this
way: set ``Readings`` to three values and ``SampleCount`` is written as
3. In the demo, ``Tally``'s ``TallyCount`` counts ``Tallies`` and also
decides whether ``TallyMore`` is included, and it is computed all the
same. The value must be an integer without a calibrator, outside any
``IncludeCondition``, and it must give the size of a whole field (not a
member, element or part of one) that is also outside any
``IncludeCondition``. Encoding fails with ``BadSize`` if no value of the
field gives the data's length, or if that length is above the field's
bound (below), and with ``OutOfRange`` if the value doesn't fit the
field.

Otherwise the referenced value stays an ordinary field: when it also
sizes a string, gives the size of a member or element, or sizes a value
that may be absent, or when it is an aggregate member such as
``RouteHdr.Count``. Encoding then computes the
size or count from the field and fails with ``BadSize`` if the data
doesn't match: set both. When decoding, a size or count that is
negative, not whole, not a whole number of bytes (for sizes in bits of
strings and binary), or above the field's bound fails with
``BadSize``.

The bound is the largest value the referenced field's ``ValidRange``
allows, or, without one, its encoding, or the largest of a
``DiscreteLookupList``'s values. It is limited to what fits in the
mission's maximum field size on the wire, 64 KiB unless the document
says otherwise, which keeps C structs bounded. In C this bound is
``N`` in the field's type, so give count fields a ``ValidRange``: the
demo's ``SampleCount`` (``0..6``) makes ``Readings`` a
``demo_int16_list6``, where an 8-bit count without a range would allow
255 elements, and a 32-bit one 32768 of them.

**The maximum field size** is fixed at 64 KiB. It bounds every value
whose size, count or location another value gives. A packet too large
to count its bits in a 32-bit ``size_t`` (over 512 MiB) still builds on
64-bit targets, but its generated C and Rust refuse to compile on
32-bit ones.

**Packet length fields.** XTCE has no way to say that a field holds the
length of its packet: it can use a field's value to size a later entry,
but not compute the field from the entries after it. So a packet length
field, such as the CCSDS ``PacketLength``, is an ordinary field of the
generated struct:

* encoding writes the value the program sets; the program computes it
  from the packet's size;
* decoding reads it like any other field and doesn't use it to find
  the packet's end. Decoding stops after the packet's last entry and
  ignores any bytes after it, so packets that follow one another in a
  buffer can be decoded one at a time when the program splits them by
  their length fields; it fails with ``Truncated`` if the data ends
  before the last entry does.

Where a standard construct sizes an entry from the field, as a
``DynamicValue`` that refers to it does, encoding works the field out
from that entry, as it does for any size field: the demo's ``Poke``
sizes its ``Data`` from ``PacketLength``, so ``PacketLength`` is not a
field of ``Poke``'s struct.

Integer field widths come from the *encoding*: an 11-bit unsigned field
is a ``u16``, and a 12-bit sign-magnitude field is an ``i16``. Floats
are always 64-bit in memory. 32-bit encodings round when written.
Time types are in seconds, as described below.

**Enumeration types** hold the raw integer, so values the enumeration
doesn't list survive decoding and re-encoding:

* **Rust**: ``pub struct ModeType(pub i64)`` with associated constants
  (``ModeType::NOMINAL``), ``label() -> Option<&'static str>`` and
  ``Display``.
* **C/C++**: ``typedef int64_t demo_ModeType`` with a macro per label
  (``demo_ModeType_NOMINAL``) and ``const char* demo_ModeType_label(demo_ModeType)``,
  which returns ``NULL`` for an unlisted value.
* **Python**: ``class ModeType(enum.IntEnum)`` with a ``label``
  property. ``tcsxtce.packet.enum_value(ModeType, 20)`` builds a value
  even when it isn't listed.

A range entry (``maxValue``) gives one label to all values in the range.
The constant uses the range's first value. A label may also be given
by several entries. A comparison with a label, in any criterion, holds
for every raw value the label stands for, and an ``EnumerationAlarm``
on a label covers all of them. Ordering such a label (``<``, ``>=``,
...) is not supported, as XTCE doesn't say how labels order; a label
of one value orders by it.

On an integer encoding of more than 64 bits, an enumeration holds the
type a wide integer of that encoding would have instead of the 64-bit
one: the demo's 128-bit ``WideHugeType`` is
``pub struct WideHugeType(pub u128)`` in Rust and a
``typedef xtce_u128 demo_WideHugeType`` in C, whose label macros are
``XTCE_U128_LIT`` constants; a 72-bit one holds a ``u128`` or ``i128``
in Rust and an ``xtce_u128`` or ``xtce_i128`` in C too. Python's ``IntEnum`` already holds any integer.

**Kinds.** An inheritance tree whose root has descendants gets a dispatch
type named ``<Root>Kind``. Its members are every concrete container (or
command) in the tree, in document order:

* **Rust**: ``enum CCSDSPacketKind { Housekeeping(Housekeeping), ... }``,
  with ``From<Member>`` for each member.
* **C/C++**: ``struct demo_CCSDSPacketKind { demo_CCSDSPacketKind_tag tag; union { demo_Housekeeping Housekeeping; ... } u; }``,
  where ``tag`` is ``demo_CCSDSPacketKind_Housekeeping_tag``, and so on.
* **Python**: ``class CCSDSPacketKind`` with ``MEMBERS``. Its ``decode``
  returns an instance of the matching member class.


Methods
-------

Every packet struct and kind has the members below. Rust implements the
``tcsxtce::packet::Packet`` trait. Python classes derive from
``tcsxtce.packet.Packet`` (structs) or ``tcsxtce.packet.PacketKind`` (kinds).
In C/C++ they are macros and ``static inline`` functions named after the
type, shown here for ``T`` = ``demo_Housekeeping``.

.. list-table:: A packet type's methods
   :header-rows: 1
   :widths: auto

   * - Rust
     - C/C++
     - Python
     - Meaning
   * - ``NAME``
     - ``T_NAME``
     - ``NAME``
     - Qualified XTCE name (the root, for kinds)
   * - ``MAX_BYTES``
     - ``T_MAX_BYTES``
     - ``MAX_BYTES``
     - Upper bound on the encoded size
   * - ``Default``
     - ``T_init(T*)``
     - constructor
     - A packet with every field zero
   * - ``decode(&[u8]) -> Result<Self>``
     - ``int T_decode(T* out, const uint8_t* data, size_t len, xtce_pk_error* err)``
     - ``decode(data)`` (class or static method)
     - Decode a packet that starts at byte 0; trailing bytes are ignored
   * - ``encode_into(&mut BitWriter)``
     - ``int T_encode_into(const T*, xtce_pk_writer*)``
     - ``encode_into(w)``
     - Write with a bit writer
   * - ``encode(&mut Buffer)``
     - ``int T_encode(const T*, uint8_t* buf, size_t cap, size_t* len, xtce_pk_error* err)``
     - ``encode(buf)``
     - Replace a buffer's contents with the packet
   * - ``to_bytes()``
     - —
     - ``to_bytes()``
     - Encode into a new byte vector
   * - ``Display``
     - ``size_t T_describe(const T*, char* buf, size_t cap)``
     - ``describe()``, ``str()``
     - Canonical text (below)
   * - ``FromStr`` (``text.parse()``), ``scan(&mut pk::Scanner)``
     - ``int T_parse(T* out, const char* text, size_t len, xtce_pk_scan_error* err)``,
       ``T_scan(xtce_pk_scan*, T*)``
     - ``parse(text)`` (class method)
     - Read the canonical text back (see `Reading canonical text back`_)
   * - ``PartialEq``, ``Clone``
     - assignment; compare ``T_describe`` output
     - dataclass ``==``
     - Comparison
   * - ``alarms(&mut pk::Alarms<N>)``, ``ALARMS``
     - ``size_t T_alarms(const T*, xtce_pk_alarm* out)``, ``T_ALARMS``
     - ``alarms()``
     - The alarm level of each value with one: field, member or element
       (see Alarms)
   * - ``monitor(&mut AlarmMonitor, t, &mut pk::Alarms<N>)``
     - ``size_t T_monitor(const T*, P_AlarmMonitor*, double t, xtce_pk_alarm* out)``
     - ``monitor(m, t)``
     - The same, counting earlier samples
   * - ``validity() -> pk::Validities<N>``, ``VALIDITY``
     - ``size_t T_validity(const T*, xtce_pk_validity* out)``, ``T_VALIDITY``
     - ``validity()``
     - Whether each field's ValidityCondition holds (see Validity
       conditions)
   * - ``algorithms() -> pk::Outputs<N>``, ``ALGORITHMS``
     - ``size_t T_algorithms(const T*, xtce_pk_output* out)``, ``T_ALGORITHMS``
     - ``algorithms()``
     - The output of each MathAlgorithm it triggers

The C/C++ functions return ``0`` on success, or an ``XTCE_PK_*`` error
code after filling in ``*err`` (``err`` may be ``NULL``); ``T_parse``
returns an ``XTCE_PK_SCAN_*`` code and fills in an
``xtce_pk_scan_error``. ``T_describe`` works like ``snprintf``: it
returns the full length of the text and writes as much as fits in
``cap`` bytes, NUL included.

Decoding a single container (``Housekeeping::decode``) decodes its whole
inheritance chain and checks every restriction criterion along it.
Decoding a kind reads the root's entries, then tries each child in
document order and takes the first whose criteria match; the messages
of a container are tried after the containers derived from it. It repeats
this down the tree and returns the deepest match. If the deepest match
is abstract, decoding fails with ``NoMatch``, unless ``--resolve-open
abstract-packet:pack`` makes it a packet (see
`reading-contradictory-61`_).

Encoding checks every criterion that involves a field (for example the
demo's ``Temperature < 40`` for ``ScienceHousekeeping``). It writes the
fixed values and fails with ``Mismatch`` if a criterion doesn't hold.


The codec
---------

A ``Codec`` owns one input and one output buffer, sized for the largest
packet of its type. It reuses them for every packet until it is dropped.

Rust:

.. code-block:: rust

   use tcsxtce::packet::{Codec, Packet};

   let mut codec = Codec::for_packet::<demo::CCSDSPacketKind>();
   codec.load(&frame_bytes);                       // copy into the input buffer
   match codec.decode::<demo::CCSDSPacketKind>()? {
       demo::CCSDSPacketKind::Housekeeping(hk) => println!("{hk}"),
       other => println!("{other}"),
   }
   let cmd = demo::SetMode { seq_count: 5, mode: demo::ModeArgType::SCIENCE };
   let wire: &[u8] = codec.encode(&cmd)?;           // view of the output buffer

Rust ``Codec`` methods: ``with_capacity(n)``, ``for_packet::<P>()``,
``load(&[u8])``, ``read_from(impl Read)``, ``input() -> &[u8]``,
``decode::<P>() -> Result<P>``, ``encode(&P) -> Result<&[u8]>``,
``input_capacity()``, ``output_capacity()``.

C and C++ have no codec object. The caller owns the buffers and
nothing is allocated. Size the buffers with the ``*_MAX_BYTES``
constants and reuse them for every packet. The same code compiles as C
and as C++:

.. code-block:: c

   #include "demo.h"

   static uint8_t out[demo_CCSDSCommandKind_MAX_BYTES];

   demo_CCSDSPacketKind packet;
   xtce_pk_error err;
   if (demo_CCSDSPacketKind_decode(&packet, frame, frame_len, &err) != 0) {
           char msg[128];
           xtce_pk_error_message(&err, msg, sizeof msg);
           fprintf(stderr, "%s: %s\n", xtce_pk_error_kind(err.code), msg);
   } else if (packet.tag == demo_CCSDSPacketKind_Housekeeping_tag) {
           printf("%f\n", packet.u.Housekeeping.temperature);
   }

   demo_SetMode cmd;
   size_t len;
   demo_SetMode_init(&cmd);
   cmd.seq_count = 5;
   cmd.mode = demo_ModeArgType_SCIENCE;
   if (demo_SetMode_encode(&cmd, out, sizeof out, &len, &err) == 0) {
           send(sock, out, len, 0);
   }

Python (``tcsxtce.packet.Codec``):

.. code-block:: python

   from tcsxtce.packet import Codec
   import demo

   codec = Codec.for_packet(demo.CCSDSPacketKind)
   codec.load(frame)
   packet = codec.decode(demo.CCSDSPacketKind)     # a demo.Housekeeping, ...
   with codec.encode(demo.SetMode(seq_count=5, mode=demo.ModeArgType.SCIENCE)) as wire:
       sock.send(wire)                              # memoryview of a copy of it

``Codec(capacity=4096)``: ``Codec.for_packet(cls)``, ``load(data)``,
``read_from(stream)``, ``decode(cls)``, ``encode(packet) -> memoryview``,
and the properties ``input``, ``output``, ``input_capacity`` and
``output_capacity``.


Batches
-------

A batch sends several packets in one buffer: the number of bytes that
follow, as a 32-bit big-endian integer, then the packets one after
another. Because the length is always sent, a receiver needs only two
reads, one for the length and one for the rest, however many packets
there are and however their sizes vary.

The packets carry no tags, so the receiver must decode them in the order
the sender added them. A packet that reads to the end of its data -- a
packet's own transformed container without a ``SizeInBits``, or an
entry located from the packet's end -- takes the rest of the batch, so
it must come last.

Rust has ``tcsxtce::packet::Batch`` and Python ``tcsxtce.packet.Batch``.
In C/C++ (``tcsxtce.h``) an ``xtce_pk_batch`` is kept in a buffer the
caller gives; each packet type ``T`` has ``T_batch_add`` and
``T_batch_next``. The C/C++ functions return ``0`` or an ``XTCE_PK_*``
error code, filling in ``err``, the last argument, which may be ``NULL``.

.. list-table:: The batch functions
   :header-rows: 1
   :widths: auto

   * - Rust
     - C/C++
     - Python
     - Meaning
   * - ``Batch::with_capacity(n)``
     - ``xtce_pk_batch_init(b, buf, cap, err)``
     - ``Batch(capacity)``
     - An empty batch. Rust and Python allocate room for ``n`` bytes of
       packets and refuse more than 4294967295. C uses the ``cap`` bytes at
       ``buf``, length included, and fails with ``XTCE_PK_NO_SPACE`` if
       they can't hold the length.
   * - ``clear()``
     - ``xtce_pk_batch_clear(b)``
     - ``clear()``
     - Remove every packet
   * - ``capacity()``
     - ``b.cap``
     - ``capacity``
     - The most bytes the batch holds: of packets in Rust and Python,
       of the whole batch in C
   * - ``push(&P)``
     - ``T_batch_add(p, b, err)``
     - ``push(packet)``
     - Encode a packet after those already in the batch. One that doesn't
       fit fails (``TooLong``, or ``XTCE_PK_NO_SPACE`` in C), leaving the
       batch as it was
   * - ``len()``, ``is_empty()``
     - ``b.len``
     - ``len(batch)``
     - The bytes of packets; in C, of the whole batch
   * - ``as_bytes()``, ``packets()``
     - ``b.buf``
     - ``view()``, ``getvalue()``
     - The whole batch, length first, as it is sent (``packets()``:
       without the length; ``getvalue()``: a copy)
   * - ``write_to(impl Write)``
     - —
     - ``write_to(stream)``
     - Send the batch with one write
   * - ``read_from(impl Read)``
     - ``xtce_pk_batch_read(b, fn, ctx, err)``
     - ``read_from(stream)``
     - Replace the batch with one read from a stream: its length, then
       that many bytes. C calls ``fn(ctx, buf, n)`` twice; it returns
       nonzero if it can't read ``n`` bytes. A length above the capacity
       fails before the second read, and a stream that ends early fails
       and leaves the batch empty
   * - ``load(&[u8])``
     - ``xtce_pk_batch_load(b, data, n, err)``
     - ``load(data)``
     - Replace the batch with a copy of a whole batch received at once (a
       datagram, say). It fails, leaving the batch as it was, unless the
       length is the number of bytes after it and they fit
   * - —
     - ``xtce_pk_batch_received(b, n, err)``
     - —
     - Take the ``n`` bytes already received into ``b.buf`` as a whole
       batch, without a copy; a wrong length fails and empties the batch
   * - ``next::<P>()``
     - ``T_batch_next(out, b, err)``
     - ``next(cls)``
     - Decode the next packet, which must be of that type
   * - ``remaining()``
     - ``xtce_pk_batch_remaining(b)``
     - ``remaining``
     - The bytes of packets not yet decoded
   * - ``finish()``
     - ``xtce_pk_batch_finish(b, err)``
     - ``finish()``
     - Check that every packet has been decoded; fails with ``BadLength``
       if bytes are left over

Reading or loading a batch starts decoding again at its first packet.


Errors
------

Errors are ``tcsxtce::packet::PacketError`` (a Rust enum) and
``tcsxtce.packet.PacketError`` (a Python ``ValueError``). In C and C++
they are the code a function returns, plus the ``xtce_pk_error`` it
fills in: ``code``, the ``field`` involved and, for ``Mismatch``, the
criterion in ``detail``, for ``Excluded``, why the field is left out,
for ``Undecodable``, the include condition that can't be tested, for
``Unformattable``, why the value can't be shown as text, or for
``Undefined``, the operation that is undefined and its operand.
Each error carries a *kind* that is the same in every language:
``kind()`` in Rust, ``.kind`` in Python, and
``xtce_pk_error_kind(code)`` in C/C++. ``xtce_pk_error_message()``
formats the message.

.. list-table:: The kinds of error
   :header-rows: 1
   :widths: auto

   * - Kind
     - Meaning
   * - ``Truncated``
     - The packet ends before a field does
   * - ``BadPosition``
     - A location offset places a field before the start of the packet
   * - ``NoMatch``
     - No concrete container or command in the tree matches
   * - ``Mismatch``
     - A restriction criterion or argument assignment doesn't hold
   * - ``OutOfRange``
     - A value doesn't fit its encoding or is outside its type's
       ``ValidRange`` (or an argument's ``ValidRangeSet``; `contradictory 34`_),
       or a binary value is too short, or a string has fewer or more
       characters than its ``SizeRangeInCharacters`` allows (under
       ``--resolve-open size-range:characters``), or doesn't match its
       ``restrictionPattern`` (under ``--resolve-open
       restriction-pattern:whole`` or ``search``)
   * - ``InvalidString``
     - A string isn't valid in its character set, or contains its
       termination character
   * - ``TooLong``
     - A string or binary value is longer than its encoding allows
   * - ``Calibration``
     - A value is outside the range of a spline calibrator without
       extrapolation, or no context calibrator's criteria hold for it and
       its encoding has no default calibrator, under ``--resolve-open
       context-no-match:runtime-error`` (`undefined 94`_)
   * - ``NotInvertible``
     - Encoding a field whose calibrator can't be inverted
   * - ``Missing``
     - An optional field is absent although its include condition holds
   * - ``BadSize``
     - A size or count that another field gives is invalid or above its
       bound, or an array or binary value doesn't have it
   * - ``BadLength``
     - A batch's packets don't fill the length it gives
   * - ``InvalidValue``
     - A field's bits are not a value of its encoding: a BCD digit above 9,
       a DEC reserved operand, or a digit above 9 for a check digit; or an
       enumerated value that no label lists, or a boolean's raw value other
       than 0 and 1 (`undefined 13`_); or a
       ``FixedValueEntry``'s bits aren't its value, under ``--resolve-open
       fixed-value-check:check`` (`undefined 10`_)
   * - ``BadChecksum``
     - A checksum field (see "Error detection" under `Supported XTCE`_)
       doesn't match the data it checks
   * - ``NoAlgorithm``
     - No function is registered for a custom algorithm the packet needs
       (see "Custom algorithms" under `Supported XTCE`_)
   * - ``Unset``
     - The run-time codec only: a field with no include condition has no
       value in the store being packed
   * - ``Unused``
     - With ``--resolve-open unused-bits:must-be-zero``, bits that no entry
       occupies (padding, a gap a location leaves, space left after a string
       within the size another value gives it, or the bits after the last
       entry in its byte) aren't zero
   * - ``NoSpace``
     - C/C++ only: the output buffer is smaller than the packet; in every
       language, the buffer given to show a value as text is smaller than
       the text
   * - ``Ambiguous``
     - With ``--resolve-open derived-match:runtime-error``, the criteria
       of more than one of the containers or meta-commands derived from
       one hold; with ``derived-match:most-derived``, two of the deepest
       hold (``XTCE_PK_AMBIGUOUS``, 19, in C)
   * - ``BadOverlay``
     - With ``--resolve-open dynamic-match:overlay``, the containers
       derived from an included abstract one whose criteria hold, laid
       over one another, disagree: when encoding, in the bits they give
       where they overlap; when the run-time codec decodes, in the values
       of a parameter they both hold (``XTCE_PK_BAD_OVERLAY``, 20, in C)
   * - ``Excluded``
     - With ``--resolve-open excluded-value:runtime-error``, the default,
       encoding is given a value for a field that is left out of the
       packet, as its include condition doesn't hold or another
       alternative was chosen, so that the value would be lost
       (`undefined 97`_; ``XTCE_PK_EXCLUDED``, 21, in C)
   * - ``Unterminated``
     - When decoding, a string holds no terminator within the bytes it is
       given, where one must end it: a size a ``DynamicValue`` or
       ``DiscreteLookupList`` gives, with ``--resolve-open
       missing-terminator:runtime-error``, the default (`undefined
       102`_), or a fixed size its terminator always follows, with
       ``string-size-includes:counted-apart`` (``XTCE_PK_UNTERMINATED``,
       22, in C)
   * - ``Undecodable``
     - With ``--resolve-open forward-condition:given-value``, decoding
       reaches an include condition that compares an argument whose entry
       comes after it in the command, which it hasn't read yet: such a
       command can be built but not decoded (`contradictory 79`_;
       ``XTCE_PK_UNDECODABLE``, 23, in C)
   * - ``Unformattable``
     - A value can't be shown as text as its type's ``NumberFormat``
       asks: the ``reject`` reading of one of its ``--resolve-open``
       settings refuses it, ``number-format-overflow:value-error`` does,
       or it reaches a point tcs-xtce doesn't support (see `Showing
       values as text: NumberFormat`_; ``XTCE_PK_UNFORMATTABLE``, 24, in
       C)
   * - ``Undefined``
     - With ``--resolve-open undefined-arithmetic:runtime-error``, the
       default, an operation of a MathOperation that XTCE leaves
       undefined, such as ``/`` by 0, gives a field's value; the error
       says which operation and which operand (`undefined 47`_;
       ``XTCE_PK_UNDEFINED``, 25, in C). A ``MathAlgorithm``'s output
       fails the same way, written ``error(Undefined)``


Canonical text
--------------

``describe()`` / ``Display`` produce text that is identical in every
language. The cross-language tests compare it directly.

::

   Housekeeping{version=0, sec_hdr_flag=true, seq_flags=Unsegmented, ..., temperature=25.19685039370079}

* Integers are written in decimal, and booleans as ``true`` or ``false``.
* Floats use the shortest round-trip form.
* Enumerations show their label, or the number if the value is unlisted.
  A label that names several values, by a range (``maxValue``) or by
  several entries, is followed by the value in parentheses, without
  spaces, so that the text says which: the demo's ``Error`` names 16 to
  31, and 17 is ``Error(17)``. A label that names one value has no
  number.
* A label is written as it is if it can't be taken for anything else:
  if it starts with an ASCII letter or ``_``, has only ASCII letters,
  digits and ``_``, and is not ``none``. Any other label is quoted and
  escaped as a string is, so a label ``2`` is ``"2"``, never the number
  ``2``, and ``LOW POWER`` is ``"LOW POWER"``; with a value it is
  ``"LOW POWER"(17)``.
* Strings are double-quoted. ``"`` and ``\`` are escaped with a
  backslash, and control characters are written as ``\xNN``.
* Binary values are written as ``0x`` followed by lowercase hex.
* Arrays and repeated entries are written as ``[a, b, c]``, each element
  as above.
* Aggregates are written as ``{x=1, y=-2}``, with the members' field
  names.
* Absent optional fields are written as ``none``.


Reading canonical text back
---------------------------

Every packet type and kind reads the text its ``describe()`` writes back
into a value: Rust's ``FromStr`` (``text.parse::<Housekeeping>()``), C's
``T_parse`` and Python's ``parse(text)`` class method. A kind reads the
packet its name names and gives that member: Rust's
``CCSDSPacketKind::Housekeeping(..)``, C's kind with ``tag`` set, and in
Python an instance of the member class. The value read describes as the
same text, and equals the value described (``==`` in Rust and Python),
except for what describe leaves out: the raw values a decoded packet
keeps for its alarm and validity conditions (``raw_values``), which a
value read has none of, as one the application made; and NaN, which is
never equal to itself.

The grammar is held once, in the Rust runtime (``tcsxtce::scan``),
which C reaches through ``libtcsxtce`` and Python through its extension
module; the generated code only calls it in the order of the type's
fields::

   packet    = NAME "{" [field *(", " field)] "}"
   field     = NAME "=" value
   value     = "none" / integer / float / bool / string / bytes / enum
             / array / aggregate
   integer   = "0" / ["-"] nonzero-digit *digit
   bool      = "true" / "false"
   string    = DQUOTE *(char / "\" DQUOTE / "\\" / "\x" 2lowerhex) DQUOTE
   bytes     = "0x" *(2lowerhex)
   enum      = label / label "(" integer ")" / integer
   label     = bare / string
   bare      = (ALPHA / "_") *(ALPHA / DIGIT / "_")    ; not "none"
   array     = "[" [value *(", " value)] "]"
   aggregate = "{" [field *(", " field)] "}"

The text is read strictly: anything describe would not have written is
refused, rather than read in part. An integer has no ``+``, no leading
zero and no ``-0``, and must fit the field's type (``u8`` holds 0 to 255,
whatever the encoding's size). A float must be the text describe writes
for its value, the fewest digits that read back as it: ``1.5`` is
accepted, and ``1.50``, ``1.5e0`` and ``inf`` are not. A string's only
escapes are ``\"``, ``\\`` and ``\x`` with two lower-case hex digits for
a control character, which must be escaped. A label that names several
values needs its value in parentheses, one the label names; a number
that a label names is refused, as describe writes the label. There are
no spaces but the ``, `` between fields and elements, and nothing may
follow the value. A string, binary value or array longer than a C (or
``--dynamic-allocations false``) field holds is refused, and so is a
binary value of other than the size of a C field that always has one.

An error says where the text went wrong, in bytes from its start, which
field was being read, what was expected and what was found, for
example::

   at byte 37 of the text, in `sec_hdr_flag`: expected `true` or `false`,
   but found `yes}`

Rust gives it as ``pk::ScanError``, whose ``kind`` is a
``pk::ScanErrorKind``; Python raises ``tcsxtce.packet.ScanError``, a
``ValueError``. C's ``T_parse`` returns its ``XTCE_PK_SCAN_*`` code, 0 on
success, and fills in the ``xtce_pk_scan_error`` it is given (it may be
``NULL``): the code, ``at``, ``field``, ``expected``, the range ``lo`` to
``hi`` of an integer, and up to 24 bytes of the text ``found`` there;
``xtce_pk_scan_error_message`` writes the message into a buffer, as
``snprintf`` does. There is no hidden state, and nothing is allocated:
the C functions read the text where it is, and Rust's allocates only
the ``String``, ``Vec`` and arrays of code generated with dynamic
allocations.

Every text is read one way: a label is bare only where it can't be
taken for a number, ``none`` or the end of a value, and quoted
otherwise, and a quoted label is read only as the label it quotes. A
label written the other way is refused: ``"Safe"`` for ``Safe``, or
``LOW POWER`` unquoted.


Integers of more than 64 bits
-----------------------------

Integers are at most 128 bits (see `Limitations`_). Rust has integers of
up to 128 bits, ``u128`` and ``i128``, which generated Rust and the Rust
runtime use. C and C++ have standard integers of up to 64 bits, so
``tcsxtce.h`` declares two of 128: ``xtce_u128`` and ``xtce_i128``, each a
struct of two 64-bit words, ``lo`` and ``hi`` (``hi`` signed in
``xtce_i128``, two's complement). Generated C and C++ packets hold
integers of more than 64 bits in them. Python's ``int`` has no size
limit; the Python runtime, which is the Rust one, takes integer fields
of up to 128 bits, and raises ``OverflowError`` for a wider one.

The functions on them, defined by ``libtcsxtce`` in Rust on ``u128`` and
``i128``, compile as C11 and as C++, allocate nothing, and take and
return the integers by value:

.. code-block:: c

   #include <tcsxtce.h>

   xtce_u128 a = XTCE_U128_LIT(1, 0); /* hi, lo: 2^64 */
   xtce_u128 sum;
   char text[XTCE_INT128_STR_MAX];
   if (!xtce_u128_checked_add(a, xtce_u128_from_u64(1), &sum))
           /* it overflowed */;
   xtce_u128_to_str(sum, text, sizeof text); /* "18446744073709551617" */

They cover:

* conversions to and from 64-bit integers (``xtce_u128_from_u64``,
  ``xtce_i128_to_i64``, ...), between the two (``xtce_u128_to_i128``),
  and to and from doubles (``xtce_u128_to_f64``, nearest, ties to even;
  ``xtce_i128_from_f64``, toward zero and saturating, as Rust's ``as``);
* comparison (``xtce_u128_cmp``, ``xtce_i128_cmp`` and
  ``xtce_u128_cmp_i128``, which compares across the sign), each giving
  -1, 0 or 1;
* addition, subtraction, multiplication, division (toward zero) and
  remainder in checked forms, which return whether the result fits and
  leave the output alone when not, negation checked, and addition,
  subtraction and multiplication modulo 2\ :sup:`128` (``_wrapping_``);
* decimal text: ``xtce_u128_to_str`` and ``xtce_i128_to_str`` write it
  NUL-terminated and return its length as ``snprintf`` does, and
  ``XTCE_INT128_STR_MAX`` chars always hold it; ``xtce_u128_from_str`` and
  ``xtce_i128_from_str`` parse it exactly (digits, after a ``-`` for a
  negative signed value, with no ``+``, space or anything else) and
  return an ``xtce_int_parse``: ``XTCE_INT_OK``, or why it failed
  (``XTCE_INT_EMPTY``, ``XTCE_INT_INVALID_DIGIT``, ``XTCE_INT_POS_OVERFLOW``
  or ``XTCE_INT_NEG_OVERFLOW``) and, for a bad character, where.

``cpp/tests/int128_test.c``, built as C and as C++, checks them through
the header.


CCSDS time codes (tcsccsds)
---------------------------

.. warning::

   tcsccsds is an alpha release. It is not fully tested, it is not
   feature complete, and it is subject to rapid change. Until 1.0, any
   change to its API changes the minor version number (0.1 to 0.2), so a
   release that changes only the patch number never breaks code built
   against it. Feedback is welcome, even at this stage: open an issue at
   https://github.com/vomlehn/tcs-xtce/issues.

tcsccsds is a second library, in ``ccsds/``, for CCSDS standards that XTCE
knows nothing about. It doesn't depend on tcs-xtce: it is plain functions
over bytes, which a packet codec can use as hooks, or any program can use
by itself. It has the binary time codes of CCSDS 301.0-B-4, *Time Code
Formats*:

CUC (CCSDS Unsegmented time Code)
   1 to 7 coarse octets of whole seconds, then 0 to 10 fine octets of
   binary fractions of a second.

CDS (CCSDS Day Segmented time code)
   Days in 16 or 24 bits, milliseconds of the day in 32, and optionally
   microseconds (16 bits) or picoseconds (32) of the millisecond.

A time is seconds since the code's epoch, as a double: the CCSDS epoch
(1958-01-01, TAI) or the agency's (the mission's), as the code's P-field,
its preamble, says. A layout gives its P-field and decodes and encodes
its T-field; decoding a time that starts with its P-field reads the layout
from it. Decoding gives the octets read and the seconds; encoding gives
the octets, rounding to the layout's unit, halves up, and gives nothing
for a negative time or one the layout can't hold. A CDS time's
milliseconds may reach a leap second's.

.. list-table:: The time code libraries
   :header-rows: 1
   :widths: auto

   * - Language
     - Library
     - Decode a time with its P-field
   * - Rust
     - crate ``tcsccsds``, ``tcsccsds::time``
     - ``decode_cuc(&data) -> Option<(usize, f64)>``
   * - C/C++
     - ``ccsds/include/tcsccsds-time.h``, ``ccsds_`` names
     - ``bool ccsds_decode_cuc(data, n, &k, &s)``
   * - Python
     - package ``tcsccsds``, ``tcsccsds.time``
     - ``decode_cuc(data) -> (k, s) or None``

The layouts are ``Cuc`` and ``Cds`` (``ccsds_cuc`` and ``ccsds_cds``),
with ``pfield``, ``from_pfield``, ``decode_t``, ``encode_t`` and
``encode``. In Rust and C, encoding into too small an output writes
nothing and gives the octets it needs, more than the room given.

**Exact times.** A double holds about a quarter of a microsecond at
today's times, which is coarser than a CUC time of more than three fine
octets or a CDS time of microseconds or picoseconds. So each code also has
an exact form, in integers, that holds every time its layouts can:

.. list-table:: The time codes' exact forms
   :header-rows: 1
   :widths: auto

   * - Code
     - Rust and Python
     - C/C++
     - Fields
   * - CUC
     - ``CucTime``
     - ``ccsds_cuc_time``
     - ``seconds``, and ``fraction``: the fraction of a second in units of
       2\ :sup:`-80`, ten fine octets' worth. Rust holds it in a ``u128``
       below 2\ :sup:`80`, Python in an ``int``, and C as ten octets, most
       significant first; all three are the same number.
   * - CDS
     - ``CdsTime``
     - ``ccsds_cds_time``
     - ``day``; ``ms``, milliseconds of the day, below 86 401 000 for a
       leap second's; ``picos``, picoseconds of the millisecond, below
       10\ :sup:`9`.

The layouts' ``decode_t_exact``, ``encode_t_exact`` and ``encode_exact``,
and ``decode_cuc_exact`` and ``decode_cds_exact``
(``ccsds_cuc_decode_t_exact`` and so on in C), are the exact decoders and
encoders. Decoding is exact for every layout. Encoding is exact wherever
the layout has the resolution, and otherwise rounds to its unit, halves
up: a CUC fraction to its fine octets, carrying into the seconds, and CDS
picoseconds to its microseconds or milliseconds, carrying into the
milliseconds and the day. A time in a leap second carries into the next
day only past the leap second. A field out of range, or a time the layout
can't hold once rounded, gives nothing. ``to_seconds``
(``ccsds_cuc_time_seconds`` and ``ccsds_cds_time_seconds``) converts an
exact time to a double: the double decoders are the exact ones followed by
it, except that a CDS microsecond layout divides microseconds rather than
picoseconds, as it always has.

**Calendar time codes.** ``calendar`` (``tcsccsds.calendar`` in Python,
the ``ccsds_calendar``, ``ccsds_ccs`` and ASCII functions in C) has the
codes that give a date and a time of day, usually UTC, held exactly as a
``CalendarTime`` (``ccsds_calendar_time``): year 1 to 9999, month, day,
hour, minute, second (60 in a leap second, which only ends a day, at
23:59) and picoseconds.

CCS (CCSDS Calendar Segmented time code)
   An optional one-octet P-field, then BCD digits: the year in two octets,
   the month and day in one each or the day of the year in two, the hour,
   minute and second in one each, and 0 to 6 octets of two decimal digits
   of a second, hundredths first. The layout is ``Ccs`` (``ccsds_ccs``),
   with the same ``pfield``, ``from_pfield``, ``decode_t``, ``encode_t``
   and ``encode`` as the binary codes, and ``decode_ccs``.

ASCII time codes A and B
   ``YYYY-MM-DDThh:mm:ss.d...dZ`` and ``YYYY-DDDThh:mm:ss.d...dZ``. The
   fraction and the ``Z`` are optional; here a fraction has at most twelve
   digits, a picosecond. ``parse_ascii`` reads one from the start of some
   characters, saying how many it read and which code it was;
   ``format_ascii`` writes one with as many fraction digits as asked.

Decoding and parsing check every field: digits, a Gregorian date, and a
second of 60 only at 23:59. Encoding and formatting round the picoseconds
to the unit asked for, halves up, carrying through the calendar; a carry
out of second 59 goes to the next minute, because the codes do not know
which days had leap seconds.

**TAI and UTC.** ``utc`` (``tcsccsds.utc``; ``ccsds_utc_to_tai`` and
``ccsds_tai_to_utc`` in C) converts between a ``CalendarTime`` of UTC and a
``TaiTime`` (``ccsds_tai_time``): seconds since the CCSDS epoch,
1958-01-01T00:00:00 TAI, and picoseconds, exactly, with ``to_seconds`` for
the binary codes' double encoders. It takes a table of leap seconds:
``LEAP_SECONDS`` (``ccsds_leap_seconds_table``) is the IERS's
``leap-seconds.list``, updated through Bulletin C and expiring on 28 June
2027, with TAI - UTC at 37 seconds since 2017-01-01; a mission can give its
own ``LeapSeconds`` as newer bulletins come. A second of 60 is accepted only
before a midnight where TAI - UTC goes up, and converts to the one TAI
second the leap second is. A time before 1972-01-01, when UTC took its
present form, or from the table's expiry is refused: nobody can say how
many leap seconds it is from TAI.

``make ccsds-check`` runs ``tests/ccsds_check.sh``: Rust, C, C++ and
Python decode and encode the cases of ``tests/ccsds/known.txt``, worked
out by hand from the formats (extended P-fields, a leap second, rounding
that carries, times a layout can't hold, the exact forms keeping every bit
and picosecond, CCS and ASCII codes, and the leap second at the end of
2016 and the table's expiry), and must give their results;
on random cases from ``tests/ccsds_cases.py`` they must agree with each
other.


xtce-digest
-----------

``xtce-digest`` prints a SHA-256 digest of what each XTCE document given to
it means, so that a change to a mission database that would change the
generated data structures and methods can be noticed, and an edit that
only rearranges the document can be told apart from one that doesn't.

Two programs that exchange packets can use it to check that they were
built from the same definition: if their documents have the same
digest, they agree on every packet's fields, types and order (see
`Exchanging data between programs`_).

.. code-block:: sh

   xtce-digest FILE...
   xtce-digest --set FILE...

   xtce-digest tests/mission/demo.xtce \
       examples/simple-string/simple_string.xtce

``xtce-digest`` is a Rust program, installed with the parser (see
`Running the parser`_); in a checkout, ``make`` builds it as
``rust/target/release/xtce-digest``. From Python,
``tcsxtce_parse.digest``'s ``digest_file`` and ``digest_files`` compute
the same digests, and its ``checked_digest`` checks the document as
``xtce-digest`` does.

It reads the files in the order given. For each one it prints the file
name as given, a colon, a space and the digest, in hex:

.. code-block:: text

   tests/mission/demo.xtce: 51d06b84b099d65fe4599d1e4ccc78cd9ed837dfc75182ea7a9876b6afc1b62a

Each file gets its own digest, computed afresh, so a file gives the same
digest wherever it appears in the list. A file that can't be read, isn't
well-formed XML or isn't valid XTCE is reported on standard error and
ends the command with status 1; the files before it have been printed,
and the ones after it are not read. Status 0 means every file was
digested.

A document with an ``xi:include`` is refused, as the digest is of a
document as written and wouldn't cover what it includes (see `Including
documents: XInclude`_).

A mission split across several documents (see `Missions in several
documents`_) has one digest for the whole set, which ``--set`` prints,
alone on a line. It is the SHA-256 hash of the documents' canonical
encodings (described below), sorted by their bytes and joined. So the
order the files are given in doesn't matter, a set of one document has
that document's digest, and changing any document of the set changes it.
Two programs built from the same set of documents get the same digest
for it, though the digests of the individual documents would not tell
them that a document is missing from one of the sets.

Every runtime computes the same digest, so that a program in any
language can compute its document's digest, send it, and compare it with
the digest it receives. Each has functions that give the digest of a
document in memory or in a file, as 32 bytes (to send) or as 64 lowercase
hex digits (to print):

.. list-table:: The digest functions
   :header-rows: 1
   :widths: auto

   * - Language
     - Functions
     - Errors
   * - Rust (``tcsxtce_parse::digest``)
     - ``digest_bytes(&[u8]) -> [u8; DIGEST_SIZE]`` (``DIGEST_SIZE`` is
       32), ``digest(&[u8])``,
       ``digest_string(&str)``, ``digest_file_bytes(path)``,
       ``digest_file(path)``, ``hex(&[u8; DIGEST_SIZE])``; for a set,
       ``digest_set_bytes(&[D])``, ``digest_set(&[D])`` (each ``D`` bytes),
       ``digest_files_bytes(&[P])`` and ``digest_files(&[P])`` (each ``P``
       a path); ``checked_digest(&[u8])``, which checks the document
       first; ``encoding(&[u8])``, the canonical encoding;
       ``sha256(&[u8])``, the hash alone
     - ``Err(tcsxtce_parse::Error)``
   * - C and C++ (``tcsxtce.h``, from ``libtcsxtce-parse``)
     - ``xtce_digest_bytes(data, len, out, &err)``,
       ``xtce_digest(data, len, hex, &err)``,
       ``xtce_digest_string(text, hex, &err)``,
       ``xtce_digest_file_bytes(path, out, &err)``,
       ``xtce_digest_file(path, hex, &err)``,
       ``xtce_digest_hex(out, hex)``, with ``out`` of
       ``XTCE_DIGEST_SIZE`` (32) bytes and ``hex`` of
       ``XTCE_DIGEST_HEX_SIZE`` (65); for a set,
       ``xtce_digest_set_bytes(docs, n, out, &err)``,
       ``xtce_digest_set(docs, n, hex, &err)`` (``docs`` an array of
       ``xtce_bytes_ref``, which ``XTCE_REF(p, len)`` makes),
       ``xtce_digest_files_bytes(paths, n, out, &err)`` and
       ``xtce_digest_files(paths, n, hex, &err)``; in C++ also
       ``tcsxtce::digest(std::string_view)``,
       ``tcsxtce::digest_file(path)``, ``tcsxtce::digest_set(texts)``
       (a ``std::span<const std::string_view>``) and
       ``tcsxtce::digest_files(paths)`` (a
       ``std::span<const std::string>``), each giving a
       ``std::expected`` of the ``std::string``
     - ``XTCE_PARSE_FAILED`` (-1) and ``err.message``, an
       ``xtce_parse_error``; in C++, the ``tcsxtce::Error``
   * - Python (``tcsxtce_parse.digest``, the Rust through an extension
       module)
     - ``digest_bytes(data)``, ``digest(data)``, ``digest_string(text)``,
       ``digest_file_bytes(path)``, ``digest_file(path)``; for a set,
       ``digest_set_bytes(documents)``, ``digest_set(documents)``,
       ``digest_files_bytes(paths)`` and ``digest_files(paths)``;
       ``checked_digest(data)``, ``encoding(data)``, ``DIGEST_SIZE``
       and ``UNORDERED``, as in Rust. A document is ``str``, or bytes-like UTF-8 or UTF-16, a
       path ``str`` or ``os.PathLike``, and a set any iterable
     - ``XtceError``, and ``OSError`` for a file that can't be read

.. code-block:: python

   from tcsxtce_parse.digest import digest_file, digest_file_bytes

   digest_file("tests/mission/demo.xtce")
   # '51d06b84b099d65fe4599d1e4ccc78cd9ed837dfc75182ea7a9876b6afc1b62a'
   digest_file_bytes("tests/mission/demo.xtce")  # the same 32 bytes

The document must be well-formed XML 1.0 whose root element is
``SpaceSystem``, in UTF-8 or UTF-16, the two encodings XML 1.0 requires
every reader to accept, and it gives the same digest in either. UTF-16
is found from a byte order mark (FE FF or FF FE), or, without one, from
a document that starts ``<?xml`` and declares ``encoding="UTF-16BE"`` or
``"UTF-16LE"``, as Appendix F of XML 1.0 finds it; any other document is
read as UTF-8. A document that declares an encoding its bytes are not
in, such as ``UTF-16`` without a byte order mark (section 4.3.3), or
another encoding, such as ``ISO-8859-1``, is rejected, as is one that
has a DOCTYPE. A Python ``str`` is text already decoded: its
declaration may name UTF-8 or UTF-16, and it is read as that. Line and
column numbers in errors count characters. The functions but ``checked_digest`` don't check
the document against the XTCE schema: ``xtce-digest`` does, before it
digests each file. Computing
a digest allocates memory, so programs that must not allocate compute it
at start-up.

The digest covers every element, attribute and piece of text, but not
what leaves the document meaning the same:

* comments and processing instructions;
* whitespace (spaces, tabs, carriage returns and line feeds) between
  elements, and at the start and end of text;
* the order of attributes, and the namespace prefixes used;
* the order of the children of an element that holds an unordered
  collection: the nested ``SpaceSystem`` elements of a
  ``SpaceSystem``, the ``…Set`` elements (``ParameterTypeSet``,
  ``ParameterSet``, ``ContainerSet``, ``MetaCommandSet``,
  ``ArgumentTypeSet``, ``AncillaryDataSet``, ``ValidRangeSet`` and the
  others whose members are named or independent), and
  ``ANDedConditions``, ``ORedConditions``, ``ComparisonList``,
  ``ArgumentAssignmentList``, ``EnumerationList``,
  ``EnumerationAlarmList`` and ``PolynomialCalibrator``. Their children
  are taken in a fixed (sorted) order instead.

The children of every other element keep their order, as it carries
meaning: the entries of an ``EntryList``, the members of a
``MemberList``, the dimensions of a ``DimensionList``, the arguments of
an ``ArgumentList``, spline points, and the cases of a
``DiscreteLookupList``, ``ContextCalibratorList`` or ``ContextAlarmList``,
where the first match wins. The full list is ``UNORDERED`` in
``rust/tcsxtce-parse/src/digest.rs``.

The digest errs on the side of changing: anything a document says is
covered, including descriptions, aliases and ancillary data, even where
tcs-xtce ignores them. An attribute given its default value explicitly
also changes the digest, though the meaning is the same.


Runtime reference
-----------------

Generated code calls these, and they are also available for hand-written
codecs. The names are the same in every language unless noted.

In C/C++ (``tcsxtce.h``) every name has the prefix ``xtce_pk_``,
types are structs operated on by functions, and fallible functions
return an error code and their result through a pointer. Examples:
``xtce_pk_reader_init(data, len, err)`` and
``xtce_pk_read_be(&r, bits, field, &value)``;
``xtce_pk_writer_init(buf, cap, err)`` and
``xtce_pk_write_be(&w, bits, value)``.
``xtce_pk_text`` accumulates canonical text into a fixed buffer, like
``snprintf``. A function that takes a buffer and its size, such as
``xtce_pk_write_bytes(&w, data, n)``, is a macro of the same name over the
library's function, which takes the two as one ``xtce_bytes_ref`` or
``xtce_bytes_mut``. Any function may be called from several threads at
once on different objects; a reader, writer, error or other object that
a function changes is used by one thread at a time.

``BitReader(data)``
   ``position()``, ``seek(start, offset, field)``, ``skip(offset, field)``;
   ``be(bits, field)`` reads 1–64 bits, big endian, most significant bit
   first; ``le(bits, field)`` whole bytes, little endian;
   ``be_or_le(bits, little_endian, field)`` either, chosen when it runs;
   ``le_yamcs`` and ``le_spp`` little endian as Yamcs and
   space_packet_parser lay it out; ``bytes(n, field)``;
   ``binary(bits, field)`` (``xtce_pk_read_binary``) a binary value of
   any number of bits, right-aligned in its bytes.
   ``ordered(bits, lsb, order, field)`` (``xtce_pk_read_ordered``, and
   ``xtce_pk_read_ordered64`` for at most 64 bits) reads 1–128 bits in any
   bit and byte order (see "Bit and byte order" under `Supported XTCE`_):
   ``lsb`` for least significant bit first, and ``order`` big endian, little endian or a byte
   order list (Rust ``ByteOrder::Big``, ``Little`` or ``List(&[...])``;
   C ``XTCE_PK_BIG``, ``XTCE_PK_LITTLE`` or ``XTCE_PK_LIST`` with the list;
   Python ``"be"``, ``"le"`` or a tuple). Values of more than 64 bits are
   a ``u128`` in Rust and a (``hi``, ``lo``) pair in C. Integers of more
   than 64 bits are read with ``wide::<N>(bits, lsb, order, field)``
   (``xtce_pk_read_wide``) into ``N`` bytes, least significant first,
   and ``wide_to_signed``, ``wide_from_signed``, ``wide_from_unsigned``,
   ``wide_bcd_decode`` and ``wide_bcd_encode`` convert them as their
   64-bit counterparts do. Python's ``ordered`` reads any size.

``BitWriter(buffer)``
   Clears the buffer, then ``be(bits, value)``, ``le(bits, value)``,
   ``be_or_le(bits, little_endian, value)``, ``le_yamcs``, ``le_spp``,
   ``ordered(bits, lsb, order, value)`` (``xtce_pk_write_ordered``),
   ``bytes(data)``, ``seek`` and ``skip``, each of which fails, in Rust
   and C, only when the packet outgrows its buffer: C's writer writes
   into a buffer the caller gives, which never grows, and Rust's into a
   ``Buffer``, which grows, but they are one writer, ``Writer``, over
   either (``FlatWriter`` and ``BitWriter``). In Rust and C/C++, ``zeros(bits)``
   (``xtce_pk_write_zeros``) writes a run of zero bits. The buffer grows,
   zero filled, to cover the furthest bit written. Writing over earlier
   bits replaces them. Byte-aligned ``bytes`` and ``zeros`` copy or fill
   whole bytes at once.

Integers
   ``to_signed(raw, bits, encoding)`` and
   ``from_signed(value, bits, encoding, field)`` handle the unsigned,
   two's-complement, sign-magnitude and ones'-complement encodings.
   ``from_unsigned`` checks unsigned ranges. ``int_to_f64`` (Rust),
   ``xtce_pk_int_to_double`` (C/C++) and ``int_to_float`` (Python) convert raw
   values to floats. ``f64_to_int`` / ``double_to_int`` /
   ``float_to_int`` round, in the way their last argument gives (Rust
   ``Rounding::HalfAway``, ``HalfUp``, ``Trunc`` or ``HalfEven``; C
   ``XTCE_PK_ROUND_HALF_AWAY``, ``XTCE_PK_ROUND_HALF_UP``,
   ``XTCE_PK_ROUND_TRUNC`` or ``XTCE_PK_ROUND_HALF_EVEN``; Python
   ``ROUND_HALF_AWAY`` and so on), and
   check the range; ``rounded`` rounds alone.
   ``bcd_decode(raw, bits, packed, field)`` and
   ``bcd_encode(value, bits, packed, field)`` convert BCD and packed BCD;
   decoding fails with ``InvalidValue`` for a digit above 9.

Floats
   ``float_from_raw(raw, bits)`` and ``float_to_raw(value, bits)`` for
   IEEE 754 binary32 and binary64. Converting to 32 bits rounds to
   nearest, and overflows to infinity. ``float_fit(value, bits, field)``
   fails with ``OutOfRange`` for a finite value an IEEE encoding of
   ``bits`` bits would hold as an infinity, and gives back any other, as
   ``--resolve-open float-overflow:reject`` asks (see
   `reading-undefined-98`_). ``float_decode(format, bits, raw,
   field)`` and ``float_encode(format, bits, value, field)`` convert every
   float format (see "Float encoding" under `Supported XTCE`_): Rust
   ``FloatFormat::Ieee``,
   ``Mil1750a``, ``Dec``, ``Ibm`` or ``Ti``; C ``XTCE_PK_IEEE``,
   ``XTCE_PK_MIL1750A``, ``XTCE_PK_DEC``, ``XTCE_PK_IBM`` or
   ``XTCE_PK_TI``; Python the XTCE names.

Calibrators
   ``polynomial(x, terms)``, ``polynomial_inverse(y, intercept, slope)``,
   ``spline(x, points, order, extrapolate, field)``,
   ``spline_orders(x, points, orders, extrapolate, field)`` (a spline
   whose segments have their own orders) and
   ``spline_inverse(y, points, extrapolate, field)``. ``math(op, a, b)``
   (Rust, with a ``MathOperator``), ``xtce_pk_math`` (C, with an
   ``XTCE_PK_OP_`` code) and ``math_op(op, a, b)`` (Python, with the XTCE
   operator) apply a ``MathOperationCalibrator`` operator, ``%`` read as
   truncated being ``Rem``, ``XTCE_PK_OP_REM`` and ``"rem"``; Python's
   ``not_invertible(field)`` raises ``NotInvertible``.
   ``round_to_int(y, lo, lim, field, mode)`` rounds a calibrated value
   as ``mode`` says and fails with ``OutOfRange`` unless ``lo <= result <
   lim``.

Strings and binary
   ``read_string``, ``write_string`` (with a ``StringSpec``: fixed bits,
   maximum bits, the terminator's bytes, size-tag bits and character set)
   and ``write_binary``, with ``write_binary_bits``
   (``xtce_pk_write_binary``) for a size in bits that needn't be whole
   bytes. Rust's ``read_fixed_string::<N, W>`` reads a
   string of at most ``N`` bytes of UTF-8 from at most ``W`` bytes on the
   wire. Python's ``decode_text(bytes, charset, field)`` and
   ``encode_text(string, charset, field)`` convert a character set.
   ``StringSpec::sized(bytes)`` (Rust), ``xtce_pk_string_spec_sized``
   (C/C++) and ``sized(spec, bytes)`` (Python) give the spec of a string
   whose size another field gives. The reader's ``pad(bits, field)``
   (``xtce_pk_read_pad``) skips padding that must be present.
   ``string_from_bytes(bytes, field)`` (Rust,
   Python), ``xtce_pk_read_utf8`` and ``xtce_pk_write_utf8`` (C/C++) read
   and write strings encoded as binary. Python's ``bool_from_string(s,
   one, zero, field)`` decodes a boolean encoded as a string; the other
   languages generate it inline.

Error detection
   ``checksum(spec, data, start, end, field)`` (``xtce_pk_checksum``)
   computes an ``ErrorDetectCorrect`` algorithm over bits ``start`` to
   ``end`` of ``data``: a Rust ``Checksum``, a C
   ``xtce_pk_checksum_spec``, or a Python tuple (see the runtime's
   documentation). The reader's ``checksum(spec, start, end, field)`` and
   ``packet_end()``, and the writer's ``patch_checksum(spec, start, end,
   at, bits, little_endian, field)`` and ``packet_end()``, are what
   generated code uses.

Sizes from other fields
   ``dynamic_size(x, slope, intercept, unit, max, field)`` computes
   ``(slope * x + intercept) / unit`` and fails with ``BadSize`` unless it
   is a whole number from 0 to ``max``; ``unit`` is 8 for a size in bits
   used in whole bytes. ``size_source(n, slope, intercept, unit, factor,
   field)`` (``xtce_pk_size_source``) is its inverse, for a field that
   encoding computes: the value that gives a size or count of ``n``,
   failing with ``BadSize`` if there is none. Python also has
   ``read_list(r, n, gap, field,
   read)``, ``check_size(value, n, field)`` and ``describe_list(values,
   describe)``, which the other languages generate inline.


Examples
========

``examples/`` holds self-contained examples. Every example supports all
four languages ``tcs-xtce`` generates: C, C++, Rust and Python 3, one for
each ``--lang`` value. ``make examples`` fails if an example is missing
one. Each has an XTCE file, a program per language that uses the code
``tcs-xtce`` generates from it, a ``README.rst`` that explains the example
and how to run each program, and a ``Makefile``. The C and C++ programs share one source
file, which is compiled once as C11 against the ``--lang c`` header and once
as C++20 against the ``--lang c++`` header. ``make`` in an example's
directory, or ``make examples`` at the top level:

* regenerates the code for all four languages if the XTCE file or the
  generator changed;
* builds and runs the C, C++, Rust and Python programs;
* checks that their output is identical.

Every example that sends packets first sends the 32-byte digest of its
XTCE file, and the side that receives them checks it against the digest
of its own copy before it reads a packet (see `Exchanging data between
programs`_).

``make html`` in an example's directory converts its ``README.rst`` into
``index.html``. ``make`` in ``examples/`` itself does that for every
example and for ``examples/README.rst``, the `index of examples
<../examples/index.html>`__.

The examples are:

* `enum-labels <../examples/enum-labels/index.html>`__: a status whose
  mode is an enumeration that its include conditions, a derived packet
  and an alarm all compare by label, with a label for a range of values
  and a value that no label names.
* `housekeeping <../examples/housekeeping/index.html>`__: status packets
  with a packet length field that the program sets, calibrated
  temperatures, voltages and powers, and a field present only when a
  heater is on, stored one after another in a stream and split apart
  again by their length fields.
* `simple-string <../examples/simple-string/index.html>`__: a structure
  holding one string of up to 8 bytes, serialized into and deserialized
  from managed buffers.
* `split-mission <../examples/split-mission/index.html>`__: a rover's
  PUS telemetry described in three documents (data types, packet headers
  and the rover's packets), with types derived by ``baseType``, recorded
  after the digest of the set of documents.
* `to-from <../examples/to-from/index.html>`__: words of varying
  length, with a leading size tag, written by the program in one language
  and read by the program in another, for any pair of C, C++, Rust and
  Python.
* `variable-array <../examples/variable-array/index.html>`__: two
  two-dimensional arrays whose dimensions both vary, the lines and words of
  a paragraph, sent one after the other over one TCP connection from one
  thread to another, each after its length.

Each is summarized below; its README has the details.

``housekeeping``
----------------

``examples/housekeeping/housekeeping.xtce`` describes a container,
``Status``:

::

   PacketLength    16 bits   bytes after this field; set by the program
   HeaterOn         4 bits   0 for false, anything else for true
   Temperature     12 bits   raw / 16 - 50 degrees C
   BusVoltage       8 bits   raw / 8 volts
   HeaterPower     16 bits   raw / 64 watts, only when HeaterOn is true

``PacketLength`` is a packet length field, an ordinary field of the
structure (see `Generated packet types`_): the program sets it before
encoding and checks it after decoding. ``Temperature``, ``BusVoltage``
and ``HeaterPower`` have ``PolynomialCalibrator``\ s, so the structure
holds degrees, volts and watts while the packet holds raw counts.
``HeaterPower`` has an ``IncludeCondition`` on the boolean ``HeaterOn``,
so it is optional: ``Option<f64>`` in Rust, ``has_heater_power`` and
``heater_power`` in C/C++, and ``Optional[float]`` in Python.

Each program starts a stream with the digest of ``housekeeping.xtce`` and
encodes four readings into it, one packet after another, then walks the
stream: it checks the digest against that of its own copy, then reads each
packet's ``PacketLength`` to
find where the packet ends, decodes it, and checks it against the reading,
rounded to the nearest step of each calibrator. It then shows the errors
for a missing heater power, a temperature out of range and a packet cut
short, and its own check's for a wrong ``PacketLength``:

::

   XTCE digest: 0e258e7f37416b6e82934474c8290962360508fc61a04752d192a2be5436c789, the same on both sides
   decode at 37: 7 bytes -> Status{packet_length=5, heater_on=true, temperature=-12.25, bus_voltage=27.5, heater_power=4.5}
   decode at 44: 7 bytes -> Status{packet_length=5, heater_on=true, temperature=-20.0, bus_voltage=26.875, heater_power=12.734375}
   encode Status{packet_length=5, heater_on=true, temperature=20.0, bus_voltage=28.0, heater_power=none} -> error:Missing (HeaterPower has no value, but its include condition requires one)

See the `housekeeping README <../examples/housekeeping/index.html>`__ for
more.

``simple-string``
-----------------

``examples/simple-string/simple_string.xtce`` describes a container,
``SimpleString``, holding one parameter, ``Text``. ``Text`` is a string
that always occupies 64 bits and ends at a NUL byte, so it holds up to
8 bytes:

.. code-block:: xml

   <StringParameterType name="String8Type">
     <StringDataEncoding encoding="UTF-8">
       <SizeInBits>
         <Fixed><FixedValue>64</FixedValue></Fixed>
         <TerminationChar>00</TerminationChar>
       </SizeInBits>
     </StringDataEncoding>
   </StringParameterType>

``tcs-xtce`` generates a ``SimpleString`` structure in each language:

* Rust: ``struct SimpleString { pub text: String }``
  (``rust/src/simple_string.rs``)
* C/C++: ``simple_string_SimpleString``, whose ``text`` is a
  ``simple_string_str8`` (``c/simple_string.h`` for C,
  ``cxx/simple_string.h`` for C++)
* Python: ``@dataclass class SimpleString`` with ``text: str``
  (``python/simple_string.py``)

Each has the methods described in `Methods`_. The Rust and Python
programs use a ``Codec``, whose two buffers are preallocated to
``MAX_BYTES`` (8). The C program (``c/main.c``) uses two arrays of
``simple_string_SimpleString_MAX_BYTES`` bytes instead. Each program
serializes several strings into the codec's output buffer and
deserializes them from its input buffer. It shows that a 9-byte string
fails with ``TooLong``, and that the buffers were never reallocated:

::

   serialize "Hi" -> 4869000000000000
   deserialize 4869000000000000 -> SimpleString{text="Hi"}
   serialize "ABCDEFGHI" -> error:TooLong (Text is too long for its encoding)
   buffers reused without reallocation: true

See the `simple-string README <../examples/simple-string/index.html>`__
for more.

``to-from``
-----------

``examples/to-from/to_from.xtce`` describes a container, ``Word``,
holding one parameter, ``Text``. ``Text`` is a string of varying length
with a 32-bit size tag before it. The tag and the string together occupy
at most 288 bits, so a word holds up to 32 bytes:

.. code-block:: xml

   <StringParameterType name="WordType">
     <StringDataEncoding encoding="UTF-8">
       <Variable maxSizeInBits="288">
         <LeadingSize sizeInBitsOfSizeTag="32"/>
       </Variable>
     </StringDataEncoding>
   </StringParameterType>

The example shows that code generated for one language reads what code
generated for another wrote. Each language's program takes one argument.
With ``write``, it writes the digest of ``to_from.xtce``, then serializes
each of the 69 words of the lorem ipsum paragraph into a ``Word`` packet
and writes the packets, to standard output. With ``read``, it checks the
digest against that of its own ``to_from.xtce``, then reads packets from
standard input, using each packet's
size tag to find where it ends, and deserializes them. It prints each word
as it arrives, with a space before every word but the first, and a newline
when the input ends. It checks that every word arrives intact and in
order, and exits with status 1 if one doesn't.

The script ``examples/to-from/to-from`` takes two arguments, each ``c``,
``c++``, ``rust`` or ``python``: the language that reads (to), then the
language that writes (from). It prints them back on one line, then pipes
the writer's output to the reader:

::

   $ ./to-from python c
   to: python from: c
   XTCE digest: 5bc755ec84bd9cb07c2c2f4c54ab50fabbfff134f20379c1a2dfaaeea4a86b60, the same on both sides
   Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do ...

``make`` in the example's directory checks that the four writers write the
same bytes, and runs all 16 pairs of reader and writer.

See the `to-from README <../examples/to-from/index.html>`__ for more.

``variable-array``
------------------

``examples/variable-array/variable_array.xtce`` describes a container,
``Paragraph``, holding two dimensions that both vary: copies of a
repeated container, ``Line``, each an array of words. A count before each
gives its number of elements, so every line can have its own number of
words:

::

   LineCount               8 bits, 0 to 8
   Line, LineCount times
     WordCount             8 bits, 0 to 20
     Words[WordCount]      strings of up to 15 bytes, each after a 32-bit size tag

An array's dimension has one size for all its elements (see "Arrays"
under `Supported XTCE`_), so lines of different lengths can't be one
array, and an aggregate member can't be an array without
``--resolve-open aggregate-array:allow`` (see "Aggregates"), so
each line is a copy of a container,
``Line``, holding ``WordCount`` and the array ``Words``, which
``Paragraph`` repeats ``LineCount`` times:

.. code-block:: xml

   <SequenceContainer name="Line" abstract="true">
     <EntryList>
       <ParameterRefEntry parameterRef="WordCount"/>
       <ArrayParameterRefEntry parameterRef="Words"/>
     </EntryList>
   </SequenceContainer>
   <SequenceContainer name="Paragraph">
     <EntryList>
       <ParameterRefEntry parameterRef="LineCount"/>
       <ContainerRefEntry containerRef="Line">
         <RepeatEntry>
           <Count>
             <DynamicValue>
               <ParameterInstanceRef parameterRef="LineCount"/>
             </DynamicValue>
           </Count>
         </RepeatEntry>
       </ContainerRefEntry>
     </EntryList>
   </SequenceContainer>

``WordsType`` is sized by ``WordCount``. ``ValidRange``\ s
on the two counts bound the arrays, and so ``MAX_BYTES`` (3049) and the
size of the C structures.

Each program builds two ``Paragraph``\ s from the lorem ipsum paragraph
in five lines, one word per element: the first three lines, then the last
two. One thread opens a TCP connection on the loopback interface, writes
the digest of ``variable_array.xtce``, and, for each array, writes its
length, then the whole ``Paragraph`` in a single write. The length is a second container in the same XTCE file, ``Length``,
holding a 32-bit ``ByteCount``, so it too is encoded and decoded with the
generated code. Another thread checks the digest against that of its own
copy, then reads and decodes each 4-byte ``Length``,
then reads that many bytes, deserializes the ``Paragraph`` and checks
every line and word.
It then prints each line, with spaces between the words,
or exits with status 1 if anything differs. The lengths let the receiver
find where each packet ends, since a TCP stream doesn't keep writes apart:

::

   XTCE digest: d35ac544d5b55268e594e07cdfef58fe9c8efb901b8188b9570e475f77199f9a, the same on both sides
   Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut
   labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco
   laboris nisi ut aliquip ex ea commodo consequat. Duis aute irure dolor in reprehenderit in
   voluptate velit esse cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat
   cupidatat non proident, sunt in culpa qui officia deserunt mollit anim id est laborum.

See the `variable-array README <../examples/variable-array/index.html>`__
for more.

``enum-labels``
---------------

``examples/enum-labels/modes.xtce`` describes a probe's ``Status``, whose
``Mode`` is an enumeration (``SAFE``, ``IDLE``, ``SCIENCE``,
``DOWNLINK``, and ``TEST`` for the values 16 to 31). Everything that
depends on the mode names a label: ``Target`` is there only in
``SCIENCE`` mode and ``Station`` only in ``DOWNLINK`` mode, a
``SafeStatus`` is a ``Status`` in ``SAFE`` mode (so its structure has no
mode field), and the mode's alarm is a warning in ``SAFE`` mode and a
watch in ``TEST`` mode:

.. code-block:: xml

   <ParameterRefEntry parameterRef="Target">
     <IncludeCondition>
       <Comparison parameterRef="Mode" value="SCIENCE"/>
     </IncludeCondition>
   </ParameterRefEntry>

The programs name labels too, through the generated constants
(``ModeType::SCIENCE``, ``probe_ModeType_SCIENCE``,
``ModeType.SCIENCE``), so renumbering the modes changes the bytes on the
wire and nothing else. They print the labels of a few values, encode a
status in each mode, decode each as a ``StatusKind`` with its alarm, and
decode a value in ``TEST``'s range and one that no label names, which
decoding keeps:

::

   mode 20 is TEST
   mode 40 has no label
   ...
   decode 000901 -> SafeStatus{battery=9, target=none, station=none, reason=LOW_POWER} | alarms: mode=warning
   decode 2850 -> Status{mode=40, battery=80, target=none, station=none} | alarms: mode=normal

See the `enum-labels README <../examples/enum-labels/index.html>`__ for
more.

``split-mission``
-----------------

``examples/split-mission`` describes a rover's PUS telemetry in three
documents, as Yamcs's PUS example lays them out: ``dt.xtce`` holds data
types, ``pus.xtce`` the CCSDS primary header and PUS telemetry secondary
header, and ``rover.xtce`` the rover's housekeeping and event packets,
derived from ``/PUS/pus-tm`` and picked by ``/PUS/pus-service`` and
``/PUS/pus-subservice`` (see `Missions in several documents`_). Its types
derive from ``dt.xtce``'s with ``baseType``, adding units and a
``ValidRange``:

.. code-block:: xml

   <IntegerParameterType name="turns" baseType="/dt/uint16">
     <ValidRange minInclusive="0" maxInclusive="1000"/>
   </IntegerParameterType>

The parser reads the three together, the documents others build on
first, and names the mission ``Rover`` for the last. Each program checks
that the digest of the set doesn't depend on the order of the
documents, records three packets after it, and decodes them again as a
``CcsdsKind``; a wheel turned 1001 times can't be encoded:

::

   set digest: 4f466b56b6693f083844da00bfa94213524f25a73977fb7e10edfbe172551da0 (dt.xtce, pus.xtce, rover.xtce)
   set digest: the same for rover.xtce, dt.xtce, pus.xtce
   ...
   decode at 55: 14 bytes -> Event{ccsds_version=0, ccsds_apid=100, ccsds_seq_flags=3, ccsds_seq_count=2, pus_version=2, pus_time_ref=0, pus_counter=2, event=OVERHEAT, event_data=85}
   encode Hk{..., left_turns=1001, right_turns=0} -> error:OutOfRange (value of left-turns is outside its valid range, its encoding, its allowed number of characters or its restrictionPattern)

See the `split-mission README <../examples/split-mission/index.html>`__
for more.


Troubleshooting
===============

`Troubleshooting <troubleshooting.html>`__ is a page of its own: what
goes wrong most often, from installing to exchanging data with other
programs, each entry starting with the message you see, then what it
means and what to do.


Conformance to XTCE
===================

tcs-xtce implements XTCE, the XML Telemetric and Command Exchange standard. Its
sources, in order of precedence, are:

1. the OMG XTCE specification and its XML schema, version 1.3 (and 1.1 and 1.2,
   for documents of those versions);
2. the CCSDS documents about XTCE, notably its Element Description, CCSDS
   660.1-G-2, which explains the specification and gives examples.

Only adopted, published versions of these documents are used; drafts are not.
tcs-xtce never contradicts them. Where two of them disagree, the disagreement is
an issue in XTCE, listed as below, not a choice tcs-xtce makes silently.

**Where XTCE falls short.** Some points in these documents can't be implemented
as they stand. Each is one of four kinds: *undefined* (the documents don't
address it), *incomplete* (they address it but leave part unsaid), *ambiguous*
(they can be read more than one way) or *contradictory* (two of them, or two
parts of one, disagree). `Issues in the XTCE specifications
<xtce-issues.html>`__ lists each, with where the documents say what they say;
`Where XTCE is undefined, incomplete, ambiguous or contradictory`_ gives
tcs-xtce's reading of each.

**Choosing a reading.** By default tcs-xtce takes the most restrictive reading,
which is usually to refuse a document that relies on the point, with a message
naming the option that relaxes it. Where more than one reading is reasonable,
the user chooses with ``--resolve-open ISSUE:READING``. Where none is, or one
would cost too much, the reading says why.

**Other implementations.** Other XTCE implementations sometimes depart from the
documents. tcs-xtce copies such a departure only when asked, with
``--match-implementation DEPARTURE:IMPLEMENTATION``, as checked against that
implementation's source.

**Limits of this statement.** Best efforts have been made to find every point
where XTCE falls short, every place where other implementations depart from
XTCE, and to offer readings and options compatible with them. Developers should
still be aware that a document may meet a case where tcs-xtce's behaviour
doesn't match what XTCE specifies, or doesn't match an implementation's
behaviour that an option claims to copy. Such a case may be an issue in
tcs-xtce, which should be reported; it may also be that the implementation has
since changed its behaviour, since an option copies that implementation as it
behaved when the option was written.

**What isn't implemented.** The parts of XTCE tcs-xtce doesn't implement are
listed under `What tcs-xtce supports`_.


What tcs-xtce supports
======================

The limits on sizes and numbers, which parts of XTCE tcs-xtce
implements and how, what it doesn't implement, and other behaviour to
know about.


Limitations
-----------

These are the limits on sizes and numbers. The parts of XTCE that
tcs-xtce doesn't implement are listed under `Not implemented`_, and
other behaviour to know about under `Known limitations`_.

Message size
   tcs-xtce sets no limit of its own on a packet's size. Each generated
   packet type gives the most bytes it can take, ``MAX_BYTES`` (in C,
   the type's ``_MAX_BYTES``), worked out from its encodings, and a
   buffer of that size always holds it. What bounds a packet whose size
   varies is the maximum field size.

Gaps waiting to be checked
   Under ``--resolve-open unused-bits:must-be-zero`` a reader keeps up to
   eight gaps that locations skipped over, waiting to be checked once the
   packet is read, as a later entry may yet occupy them
   (`reading-undefined-6`_). A gap skipped over while eight wait is
   checked at once, so a packet with more such gaps, some filled only by
   entries placed later, may fail with ``Unused``.

Maximum field size
   A value whose size, count or location another value gives takes at
   most 64 KiB (65536 bytes) on the wire. A ``ValidRange`` on the size or
   count field bounds it more tightly: see `Generated packet types`_. A
   size or count past its bound fails with ``BadSize``.

32-bit targets
   A packet of more than 512 MiB (2\ :sup:`32` - 1 bits) builds on 64-bit
   targets, but its generated C and Rust refuse to compile on 32-bit
   ones.

Integers
   An integer encoding, and an integer type's ``sizeInBits``, are at most
   128 bits, signed or unsigned, BCD and packed BCD included; a wider one
   is refused as unsupported. XTCE sets no such limit: this is tcs-xtce's
   own. No format known to need more (the widest in use are timestamps
   such as IEEE 1588's 80 bits and extended CCSDS time codes), and at 128
   bits every integer fits two 64-bit words, so it is read, written and
   computed on with fixed-width code: Rust's ``u128`` and ``i128``, and
   in C and C++ the types under `Integers of more than 64 bits`_. The
   limit can be raised if a mission needs it.

   Integers of up to 128 bits are decoded, encoded and compared, but
   sizes, counts, locations, calibrators, algorithms and alarms compute
   with at most 64 bits. Enumeration values are ``xs:long``, as XTCE
   gives them, but an enumeration on a wider encoding holds any raw
   value.

CRCs
   A ``CRC`` is 1 to 64 bits wide; a wider one is refused as unsupported.
   XTCE sets no such limit. The CRCs in use are at most 64 bits wide
   (CRC-64 is the widest of the common ones), and a 64-bit register keeps
   the computation simple and fast. The limit can be raised if a mission
   needs it.

Patterns
   A ``StringAlarmList``'s ``matchPattern`` is compiled into an automaton
   of at most 20000 states, with a counted repeat (``{m,n}``) spanning at
   most 1000; a pattern that needs more is refused as unsupported, "too
   large to compile". The bounds keep reading a mission, and matching a
   string against it, quick and bounded in memory.

Floats
   Engineering values are 64-bit doubles. Decoding a format with more
   precision than a double (the 80-bit and 128-bit IEEE formats, IBM's
   64-bit and 128-bit ones and DEC's 64-bit D_floating) rounds to the
   nearest double, and encoding rounds to the nearest value of the
   format. A finite 80-bit or 128-bit IEEE value beyond a double's range
   (about 1.8E308), which a double would hold as an infinity, is refused
   with ``OutOfRange`` when it is decoded, in the run-time codec and the
   generated code; an infinity or a NaN in the packet is decoded as it
   is. A type whose written ``sizeInBits`` is 32 holds its values at
   single precision under ``--resolve-open float-type-size:type-size``
   (see `reading-ambiguous-25`_), still in a double.

Times
   A time written in a document, an ``xs:duration`` for a relative time
   or an ``xs:dateTime`` for an absolute one, is counted in seconds whose
   whole part is below 2\ :sup:`63` (about 292 billion years), from zero
   or from the time's epoch; a longer duration, or a date and time
   further from its epoch, is refused as unsupported, "too large", naming
   the limit. XTCE sets no such limit.

Strings and binary
   A string's size tag may be any size that fits in the string, but its
   value is at most 64 bits: in a larger tag, the bits above those 64
   are zero, and decoding fails with ``TooLong`` otherwise, as no string
   is that long. A size tag of more than a byte, least significant bit
   first, that isn't whole bytes (``--resolve-open partial-bit-order``), or
   that is read as one value (``bit-order-scope:whole-value``), is at
   most 128 bits, and so is one laid out least significant byte first
   (``size-tag-byte-order:as-declared``), which must also be whole bytes
   when it is most significant bit first, as XTCE gives no layout for
   such an integer either (`undefined 3`_). Binary data of a fixed size may be any number of bits
   (``--resolve-open binary-partial:right-aligned``); a size another
   value gives is in whole bytes. A string held as binary data must be
   whole bytes: one that isn't is refused as unsupported, as its text
   would start with part of a byte.

Initial values
   Fitting an ``initialValue`` to a size or count another value gives
   (`reading-incomplete-1`_, `reading-undefined-62`_,
   `reading-undefined-64`_, `reading-undefined-66`_) refuses, as
   unsupported:

   * A type's or a ``Member``'s own ``initialValue`` whose size or count
     comes from a value outside the aggregate it is in, which only a
     packet holds: give the ``initialValue`` to the parameter or
     argument instead, which each packet fits, or, for an array member
     of a command's aggregate, take the count from an earlier member of
     the aggregate under ``--match-implementation
     member-reference:yamcs``.
   * A size or count from an element of an array whose size varies in a
     dimension after the first, such as ``M[1][0]`` where ``M``'s second
     dimension varies: take the size from a value outside such an array,
     or leave the ``initialValue`` out.
   * A repeated entry that holds part of an array whose ``EndingIndex``
     another value gives, where the parameter or argument has an
     ``initialValue``: give the ``DimensionList`` a ``FixedValue``
     ``EndingIndex``, or leave the ``initialValue`` out.
   * An entry that holds part of an array whose type's size another
     value gives, where the parameter or argument has an
     ``initialValue``: give the array type ``FixedValue`` dimensions, or
     leave the ``initialValue`` out.

Stream algorithms' inputs
   A stream's ``InvertAlgorithm`` and ``DecodingAlgorithm`` run before
   any packet in it is decoded, so no parameter has a value yet when
   they do: only ``Constant`` inputs can ever reach them, once inputs
   are passed (see `Not implemented`_).

Numbers held as text
   An integer type held as text (``--resolve-open number-text:decimal-text``) is
   1 to 64 bits; a larger one is refused as unsupported. XTCE sets no
   such limit.

Sizes from checksum fields
   A size, count or location may not come from a checksum, CRC or XOR's
   field: encoding needs the size to lay out the data the check covers,
   and the data to compute the check the size would come from, a cycle.
   It is refused as unsupported, naming the field and the cycle; size the
   data from another value.

Criteria on checksum fields
   Under ``--resolve-open check-criteria:computed``, a criterion on a
   checksum field is refused as unsupported where it decides which
   entries the packet holds: an ``IncludeCondition``, or a derived
   container's ``RestrictionCriteria`` with entries after it. Where the
   check covers those entries, they and the check would each need the
   other first, a cycle; where it doesn't, tcs-xtce still computes and
   verifies a check only once the whole packet is read or written. Also
   refused: a criterion on a checksum field that may be absent or is
   wider than 64 bits, and one in a container included under a
   condition, repeated or transformed. XTCE sets no such limit.

Checksum fields in segments
   Under ``--resolve-open segmented-check:first-segment``, a check whose
   field is split into ``ParameterSegmentRefEntry`` segments is refused
   as unsupported when it has ``reference="end"`` or a
   ``bitsFromReference``; when a segment is under an
   ``IncludeCondition``, in an included container that is repeated,
   transformed or included under a condition; or when the check
   covers transformed data. tcs-xtce computes such a check over the
   bits before the first segment, from the container's start. Its other
   segments, and any bits between them, follow that first segment among
   the bits the check would cover, which ``--resolve-open
   check-span`` reads differently (`reading-undefined-25`_): so
   ``check-span:reject``, the default, refuses the check, naming the
   issue; ``check-span:exclude-field`` refuses it as unsupported, as
   below; and ``check-span:to-field`` takes it as above (see
   `reading-undefined-83`_). XTCE sets no such limit.

Checks that leave out their field
   Under ``--resolve-open check-span:exclude-field``, a check whose bits
   lie on both sides of its field is refused as unsupported when it is a
   custom checksum, whose function is given one range of bits; when its
   field is split into segments or is in transformed data, where the
   field's bits on the wire aren't the value's; and when its bits may
   hold another check's field after its own, as encoding computes the
   checks in the order of their fields. XTCE sets no such limit.

Checks computed in the order the document lists them
   Under ``--resolve-open check-order:document-order``, a container is
   refused as unsupported when a check it lists before another has bits
   that hold that other check's field: the first is computed before the
   field it covers is filled in, and tcs-xtce computes each check only
   once, over the data as it is sent. Under ``check-order:as-received``
   two checks whose bits hold each other's fields are refused, as no
   order computes each over the data as it is sent. XTCE sets no such
   limits.

Locations from the next entry
   An entry located from the next entry goes back from that entry's
   place when it is located from its container's start or end; tcs-xtce
   refuses as unsupported an entry whose size IncludeConditions or
   transformed data vary (it can't work it out before reading it); one
   located from the next entry when that entry gives its own
   ``previousEntry`` distance as well and values give one of the two
   (tcs-xtce can't tell they agree: give the distance in one entry
   only); one before an entry with an ``IncludeCondition`` located from
   the end of a packet whose size varies (where it ends when that entry
   is absent isn't known); and one before an
   ``IndirectParameterRefEntry`` located from its container's end, which
   places each parameter it may name in another place. XTCE sets no such
   limit.

Checks in raw bits least significant bit first
   Under ``--resolve-open check-field:raw-bits``, a checksum field whose bits
   are sent least significant bit first, or that is little-endian in part
   of a byte, is refused as unsupported: tcs-xtce writes a check into a
   field most significant bit first, in whole bytes when little-endian.
   XTCE sets no such limit.

Counts from aggregate members (``member-reference:yamcs``)
   ``--match-implementation member-reference:yamcs`` reads a count as
   Yamcs does, except in two places, where tcs-xtce also decodes and
   Yamcs only encodes. A count from a member after the array, or from the
   member holding it, is refused as unsupported: decoding can't know the
   count before it reads the array; put the member first. And a member
   is filled in from its array's length, when the application leaves it
   out, only where it is a plain integer (no calibrator, at most 64 bits)
   counting an array member of the same aggregate, from the first such
   array; one that counts only arrays further in, or isn't a plain
   integer, must be given, where Yamcs would fill it in.

Sizes from lookups on values that may be absent
   A size or count from a ``DiscreteLookupList`` whose criteria compare a
   value with an ``IncludeCondition`` is refused as unsupported under
   both readings of ``--resolve-open size-absent`` (`undefined 72`_):
   ``runtime-error`` covers a size taken from such a value, not one a
   lookup's criteria compare it for. Compare a value without an
   ``IncludeCondition``.

Arrays whose layout several values give
   An array whose ``StartingIndex`` another value gives, or more than one
   of whose dimensions' sizes other values give, is held as one list of
   its elements in the order they are encoded, the last index fastest. Its
   elements are numbered from 0 in that list, in the run-time codec's
   slots and in alarms, as their XTCE indexes depend on values known only
   at run time; and a criterion, lookup or size may not index into it.
   An aggregate member's array may take only one dimension's
   ``EndingIndex`` from another member.

Inputs of checksums and transforms
   An input of a ``Checksum``'s ``InputAlgorithm``, or of a
   ``FromBinaryTransformAlgorithm`` or ``ToBinaryTransformAlgorithm``,
   that the packet decodes after the algorithm runs is an issue
   (`undefined 85`_), and so is a checksum field, which encoding computes
   only once the packet is written (`undefined 88`_). One there is
   otherwise no value of when its hook runs, one the packet doesn't hold
   (a parameter in a command), is refused as unsupported. XTCE doesn't
   say what value such an input has (see Custom algorithms, under
   `Supported XTCE`_); give an input decoded before the algorithm runs,
   or a ``Constant``. Where tcs-xtce makes a check or a transform in a way
   that doesn't yet pass inputs, their ``InputSet`` is refused as well:
   a checksum checked where its container ends (a container with an
   ``IncludeCondition``, a repeated one, or one with transform
   algorithms), one whose field is split into segments or is in
   transformed data whose bits after it the check covers, and the
   transform algorithms of a repeated container, or of one in a repeated
   container. XTCE sets no such limit; remove the ``InputSet``, or move
   the check or transform where it is passed.

Batches
   A ``Batch`` holds at most 4294967295 bytes, as its length prefix is
   32 bits. A larger capacity is refused: Rust's ``Batch::with_capacity``
   panics, and Python's ``Batch`` raises ``ValueError``. A C batch is kept
   in a buffer the caller gives ``xtce_pk_batch_init``, which returns
   ``XTCE_PK_NO_SPACE`` for one too small to hold the length, and uses no
   more of a larger one than the length can count.


Supported XTCE
--------------

The parser supports the subset below. Anything else is reported as
unsupported, naming the construct and its location; `Not implemented`_
lists it all.

Parameter and argument types
   Integer, Float, Enumerated, Boolean, String, Binary, AbsoluteTime,
   RelativeTime, Array and Aggregate. A type with a ``baseType``
   inherits from its base type, which must be the same kind of type,
   possibly in another document, as the Element Description's Tables 4-1
   and 4-2 say: what it leaves out, or gives empty, is its base type's;
   what else it gives replaces its base type's, whole, but its
   enumerations, context alarms, context calibrators and ancillary data
   come before its base type's. It can't change its base type's data
   encoding, apart from its calibrators and transform algorithms, nor its
   ``sizeInBits``, ``signed``, ``characterWidth``, ``oneStringValue``,
   ``zeroStringValue`` or ``validRangeAppliesToCalibrated``: what it gives
   of them is replaced by its base type's, with a warning, and a data
   encoding where its base type has none is refused. A time type's
   ``Encoding`` is likewise its base type's. ``--resolve-open
   base-type-merge:replace-or-merge`` inherits as Yamcs does instead (see
   `Resolving open issues: --resolve-open`_). An integer or float argument
   type's ``ValidRangeSet``, where its base type has one too, replaces it, comes
   before it or is bounded by it as ``--resolve-open
   valid-range-inheritance`` says (see `reading-contradictory-81`_).

   An enumeration's labels may not share a value: XTCE says its
   "values cannot be duplicated", so two entries of one value, or whose
   ``value`` to ``maxValue`` ranges overlap, are unsupported. One label
   may have several entries of different values.

Ancillary data
   Ignored, as XTCE says, but for ``AncillaryData`` whose name starts
   ``tcs-xtce.``: those names are kept for tcs-xtce's own use, and it
   defines none, so a document that uses one was written for something
   tcs-xtce can't do. It refuses each as unsupported rather than ignore
   what the document meant, wherever it is: on any element that has an
   ``AncillaryDataSet``, such as an alarm, a calibrator, an entry, a
   verifier, an algorithm or a member, as well as on the items that
   hold them. Within a parameter, argument, type, container,
   meta-command, ``BlockMetaCommand``, stream or message,
   ``--skip-unsupported`` skips that item, and the message names the
   elements within it that hold the ``AncillaryData``; anywhere else in a
   ``SpaceSystem``, such as on the ``SpaceSystem`` itself, an algorithm
   of its ``AlgorithmSet``, a service or a ``MessageSet``, which could
   change every packet, it always fails the run.

Aggregates
   Members of any supported type except the aggregate itself and
   arrays. A member's size may come from another value: a reference, and
   a ``DiscreteLookupList``, is to the values of the packet decoded before
   the aggregate, as XTCE's reference names a parameter or argument,
   bound where the aggregate is used, as the demo's
   ``OuterSized`` has its ``Body`` sized by ``OuterLen`` and its ``Pick``
   by a lookup on ``OuterKind``. Each use of the aggregate holds such a
   member in the room its type gives it.
   Criteria, lookups and sizes can refer to a member with XTCE's dot
   syntax (``parameterRef="RouteHdr.Count"``, also nested, as in
   ``P.a.b``, and in ``argumentRef``), but not to a whole aggregate. A
   member's calibrator may use other values of the packet decoded before
   the aggregate: the demo's ``ScaledPair`` has a ``Value`` that
   ``ScaleMode`` chooses the calibrator of.

   A member may not be an array. The documentation of ``MemberType`` in
   the XTCE 1.2 and 1.3 schemas says "References to an array data type
   is currently not supported", though the schemas accept such a member
   and the Element Description allows one (`contradictory 77`_);
   tcs-xtce refuses one as unsupported by default, and ``--resolve-open
   aggregate-array:allow`` or ``--match-implementation
   aggregate-array:yamcs`` lays it out as Yamcs does, packed. With
   ``member-reference:yamcs`` too, a command's array may be counted by
   a member before it of its aggregate, or of an aggregate around that,
   as in Yamcs's test document ``array-in-array-arg.xml``; a counting
   member of the same aggregate may be left out, to be filled in from the
   array's length. Members of their own, as the demo's
   ``Probes`` has (``Gain0`` and ``Gain1``), or a repeated container, as
   the variable-array example's ``Line`` is, do instead.

Array elements
   Criteria, lookups and sizes can refer to an element with XTCE's
   bracket syntax, mixed with members (``Probes[1].Gain0``), with
   one index per dimension (``Matrix[1][2]``). Each index must be within
   its dimension, counting from its ``StartingIndex``; for a subset, the
   indexes are the full array's, and must fall inside the subset. When encoding, criteria are checked before any field is
   written, so arrays they index are first checked to have their count,
   and encoding fails with ``BadSize`` (naming the field) otherwise. In
   the demo, ``ProbeOne`` and ``ProbeOther`` are chosen by
   ``Probes[0].Id``, and ``ProbeData`` is sized by ``Probes[1].Gain0``.

   The array's count may come from another value in any one dimension.
   In a later one it moves every element after the first row, so where
   the element is, as well as whether it is there, is known only from the
   packet. Either way decoding and
   encoding fail with ``BadSize``, naming the array, when it isn't, at
   the point where the criterion or size that reads it is evaluated. In
   the demo, ``Tally``'s ``TallyData`` is sized by ``Tallies[0]`` and its
   ``TallyExtra`` is included when ``Tallies[1]`` is 7, so a ``Tally`` with
   one tally fails, and one with none fails sooner; ``TwoRowBlock`` has
   two rows of ``TwoRowCols`` bytes, and ``TwoRowNote`` is included when
   ``TwoRows[1][2]`` is 9.

Arrays
   Elements of any supported type, arrays among them (an array of
   arrays is a list of lists), and values whose size another field
   gives, which every element then has. Each dimension's ``StartingIndex``
   and ``EndingIndex`` is a ``FixedValue`` or a ``DynamicValue``, in any
   number of dimensions; the dimension's size is ``EndingIndex -
   StartingIndex + 1`` (under ``--resolve-open starting-index:offset``
   where an array type's ``StartingIndex`` isn't 0: see
   `reading-ambiguous-7`_), and one below 0 fails decoding
   and encoding with ``BadSize`` (see Arrays whose layout several values
   give under `Limitations`_). ``ArrayParameterRefEntry`` and
   ``ArrayArgumentRefEntry`` (or a plain ``ParameterRefEntry`` or
   ``ArgumentRefEntry``) use the whole array, or with a ``DimensionList``
   a subset, with as many dimensions as the type and within its bounds
   when they are fixed.

Repeated entries
   ``RepeatEntry`` on parameter and argument entries, with a ``Count``
   that is a positive ``FixedValue`` or a ``DynamicValue``, and an
   optional ``Offset`` of zero or more bits, a ``FixedValue`` or a
   ``DynamicValue``. A repeated array is an array of arrays, as the
   demo's ``Nested`` shows; so is a repeated value whose size another
   field gives. A command's ``FixedValueEntry`` may be repeated as an
   argument says: decoding reads past its repeats, and encoding writes
   its value that many times with zeros between, as the demo's
   ``Beacon`` sends its 76-bit ``Beat`` ``Beats`` times, 4 bits apart.
   The argument stays one the application sets. XTCE says the count
   "must be positive", so a count of 0 that another value gives fails
   decoding and encoding with
   ``BadSize``, as does encoding an empty list for a count computed from
   it. A ``Count`` is the number of entries, as XTCE 1.3 has it ("A
   Count of 1 indicates no repetition"); ``--resolve-open
   repeat-count:count-extra`` reads it as the Element Description does,
   the number of repeats after the first, so 1 is two entries and 0 is
   one (`contradictory 15`_), for segment entries as for the rest.

Sizes and counts from other fields
   ``DynamicValue`` with ``ParameterInstanceRef`` (instance 0) or, in
   argument types, ``ArgumentInstanceRef``, and an optional
   ``LinearAdjustment``, in array ``EndingIndex``, ``RepeatEntry``
   ``Count`` and ``Offset``, binary ``SizeInBits``, variable string sizes,
   container ``SizeInBits`` and locations. It must refer to an integer
   value decoded earlier in the packet, outside any ``IncludeCondition``;
   a float or an enumeration only with ``--resolve-open
   size-value:whole-number`` (`undefined 71`_), and a value with an
   ``IncludeCondition`` only with ``--resolve-open size-absent:runtime-error``
   (`undefined 72`_). Inside an aggregate type, it names a parameter or
   argument, as anywhere else; it names an earlier member of the aggregate, or
   of one around it, only in a command, for an array's count, with
   ``--match-implementation member-reference:yamcs``. ``DiscreteLookupList``
   works in the same places except aggregate members, with comparisons on values
   decoded earlier. See `Generated packet types`_ for the checks and bounds.

Integer encoding
   1 to 128 bits (see `Limitations`_); ``unsigned``, ``twosComplement``,
   ``signMagnitude``, ``onesComplement``, ``BCD`` and ``packedBCD``, in any
   bit and byte order (see "Bit and byte order" below). ``BCD`` and
   ``packedBCD`` are refused unless ``--resolve-open bcd-size:nibbles`` is
   given, as no document lays them out (see `reading-undefined-11`_).
   Under it, packed BCD has a decimal digit in every 4 bits; BCD has one
   in the low 4 bits of every byte, whose high 4 bits are zero. Both are
   unsigned, their size must be 4-bit groups, and decoding fails with
   ``InvalidValue`` for any other bits. A 1-bit signed integer is
   refused unless ``--resolve-open signed-one-bit:twos`` or
   ``arithmetic`` is given (see `reading-undefined-21`_).

   An integer of more than 64 bits, and at most 128 (see
   `Limitations`_), is a field of the type the field types table gives: a
   ``u128`` or ``i128`` in Rust, and in C and C++ an integer of `Integers
   of more than 64 bits`_. It is decoded, encoded (checking its
   ``ValidRange``), described and compared, with a value or with another
   integer of up to 128 bits, in every criterion.

   A float, a time or a calibrated integer may also have an integer
   encoding of more than 64 bits: its raw value is converted to a double,
   rounded to the nearest (ties to even), and encoding
   rounds the double back to an integer (see "Rounding to an integer"
   under `Supported XTCE`_), failing with
   ``OutOfRange`` if the encoding can't hold it. A double holds 53 bits
   exactly, so values past 2\ :sup:`53` lose their low bits: the demo's
   ``WideReal`` has a float, a calibrated integer, a time and a packed BCD
   float of 72 to 96 bits. A calibrated integer type of more than 64 bits
   is refused unless ``--resolve-open wide-calibration:double`` is given,
   which calibrates it in doubles too (see `reading-undefined-22`_).

   An integer of more than 64 bits may be an operand of a
   ``MathOperationCalibrator`` or an input of an algorithm, which take it
   as a double in the same way, and may have alarms: their ranges' bounds
   are whole numbers compared with it exactly, and change ranges take it
   as a double. The demo's ``WideOperand`` has ``WideRealInt``, 104 bits,
   which ``WideRealScaled``'s calibrator adds and ``WideHalf`` halves, and
   whose alarm warns past 10\ :sup:`30`.

   It may give a size, count or location, which goes through a double as
   other sizes do: one past the size's bound fails with ``BadSize``. Such a
   field is never computed when encoding; the application sets it, and
   encoding checks it against what it sizes. The demo's ``WideSized`` has
   a 72-bit ``WideLen``, whose ``ValidRange`` gives ``WideBlob`` its
   largest size. An enumeration or a boolean may have an integer
   encoding of more than 64 bits. The enumeration holds its value in the
   type a wide integer of that encoding has (see **Enumeration types**
   under `Generated packet types`_), so
   raw values that no label lists survive decoding and re-encoding even
   past 64 bits; on an unsigned encoding, a negative label is an error.
   The boolean is true for any raw value but 0, and encodes true as 1.
   The demo's ``WideChoice`` has both, and its ``WideLabels`` has
   enumerations of 72 and 128 bits with labels at the ends of
   ``xs:long``, an alarm, and a comparison that includes a field.

   A checksum field may have more than 64 bits: it holds its value with
   zeros above it. Decoding fails with ``BadChecksum`` if any of those
   bits is set. The demo's ``WideFramed`` includes ``WideBox``, whose
   72-bit ``WideBoxSum`` is its ``sum8``, and whose 72-bit
   ``WideBoxLen`` is an ordinary field. The demo's ``Wide`` packet has
   integers of 65 to 128 bits in every encoding and order, and
   ``SetWide`` command arguments of 96 and 128 bits.

Float encoding
   ``IEEE754_1985`` and ``IEEE754`` (16, 32, 64, 80 or 128 bits: binary16,
   binary32, binary64, the x87 80-bit extended format and binary128),
   ``MILSTD_1750A`` (32 or 48 bits), ``DEC`` (32 bits for VAX F_floating,
   64 for D_floating), ``IBM`` (hexadecimal, 32, 64 or 128 bits) and ``TI``
   (TMS320C3x, 16, 32 or 40 bits), in any bit and byte order. Engineering
   values are doubles: decoding rounds to the nearest double, and encoding
   to the nearest value of the format, ties to even. Encoding a finite
   value too large for an IEEE format fails with ``OutOfRange``, unless
   ``--resolve-open float-overflow:ieee-overflow`` lets it overflow to
   infinity (see `reading-undefined-98`_); the other formats have no
   infinity or NaN, so encoding a value too large for them, an infinity
   or NaN fails with ``OutOfRange``.
   MIL-STD-1750A and IBM values too small to normalize are encoded
   unnormalized at the smallest exponent; DEC and TI values too small for
   them become zero. Decoding a DEC reserved operand (sign set, exponent
   zero) fails with ``InvalidValue``. DEC formats are given as the value
   reads in VAX order; the order of their 16-bit halves in memory is a
   byte order list (``2,3,0,1`` for F_floating), as the demo's ``VaxF``
   shows.

Bit and byte order
   tcs-xtce follows XTCE and its CCSDS Element Description (CCSDS
   660.1-G-2) where they say how bits are laid out, then Yamcs where
   they are silent, and refuses what neither defines. A container's bit 0
   is the first bit sent, the most significant of its first octet (as in
   CCSDS 133.0-B-2, 1.6.3, and Yamcs), and a field takes the container
   bits its location gives. Its bits are taken in groups of 8 from its
   start, the last perhaps shorter. ``bitOrder`` says "whether the Most
   Significant Bit (MSB) or Least Significant Bit (LSB) is the first bit
   in the stream" of each group (CCSDS 660.1-G-2, 4.3.2.2.5.2): with
   ``mostSignificantBitFirst``, the default, a group's first bit is its
   most significant, and with ``leastSignificantBitFirst`` its least, so
   an 8-bit field holding 1 on an octet boundary is the octet ``80``.
   ``byteOrder`` orders the groups: ``mostSignificantByteFirst``, the
   default, makes the first the most significant,
   ``leastSignificantByteFirst`` the least, and a byte order list
   (``3,2,1,0`` style, whole bytes only) gives each byte's significance, 0
   being the least, the first in the list the first in the stream. As in
   the Element Description's own example, a 24-bit
   ``leastSignificantBitFirst`` value with the list ``2,1,0`` holding
   ``0x010203`` is ``80 40 C0``. That example can also be read as
   reversing the whole value's bits (`ambiguous 2`_), so by default
   tcs-xtce refuses a ``leastSignificantBitFirst`` value of more than a
   byte whose bytes aren't least significant first; ``--resolve-open
   bit-order-scope`` reads it, ``per-byte`` as above and ``whole-value``
   with its least significant bit first, as one string.

   Neither says how a value of more than a byte that isn't whole bytes is
   laid out in any other order than big endian and most significant bit
   first (`undefined 3`_), so by default tcs-xtce refuses one: a 12-bit
   ``leastSignificantByteFirst`` value, or a 13-bit
   ``leastSignificantBitFirst`` one, is unsupported. ``--resolve-open
   partial-bit-order`` reads a ``leastSignificantBitFirst`` one, in either byte
   order: ``whole-value`` sends the value's bits least significant first,
   as one string, and ``octet-groups`` splits the field into groups of 8 bits
   from its start, the last shorter, each sent least significant bit
   first, the first group being the most significant under
   ``mostSignificantByteFirst`` and the least under
   ``leastSignificantByteFirst``. Under ``leastSignificantByteFirst`` the
   two readings lay a value out alike: a 12-bit value holding ``0x123`` is
   ``C4 8`` either way, and ``48 C`` under ``octet-groups`` and
   ``mostSignificantByteFirst``. ``--resolve-open
   partial-byte-order:padded-bytes-reversed`` reads a
   ``leastSignificantByteFirst`` one as space_packet_parser does, and
   ``partial-byte-order:lsb-first-fill`` lays one out as C bit fields are on a
   little-endian machine, if its ``bitOrder`` is absent or
   ``leastSignificantBitFirst``: a 12-bit value holding ``0xABC`` is ``BC 0A``
   (see `reading-undefined-3`_). Yamcs's layout for every little-endian value
   is that one too, whatever ``bitOrder`` says, which moves such a value off
   the bits its location gives; ``--match-implementation
   partial-byte-order:yamcs`` copies it. A value of a
   byte or less is one group, so its byte order changes nothing; a 3-bit
   ``leastSignificantBitFirst`` field holding 6 is sent as ``011``. XTCE doesn't
   say whether fields of different bit order may share an octet (`undefined
   2`_), so by default tcs-xtce refuses a packet where they may; under
   ``--resolve-open mixed-bit-order:share-octet`` they may, as both number its
   bits the same way.

   Yamcs (5.14) and space_packet_parser (6.2) ignore ``bitOrder``, so they
   read ``leastSignificantBitFirst`` fields of more than one bit
   differently, and Yamcs reads a little-endian field that isn't whole
   bytes starting on a byte boundary differently too (see `Where XTCE
   is undefined, incomplete, ambiguous or contradictory`_). String and binary
   encodings are bytes, and XTCE describes ``bitOrder`` only for numbers
   (`undefined 4`_), so by default tcs-xtce refuses a
   ``leastSignificantBitFirst`` string or binary value. Under
   ``--resolve-open string-bit-order:per-byte`` it is a group of 8
   bits per byte, first bit least significant, wherever it starts, and a
   string's size tag is an integer in that bit order (more than a byte,
   it is read as ``--resolve-open bit-order-scope`` says, or, not whole
   bytes, ``partial-bit-order``, each refused by default). The demo's
   ``LsbBytes`` starts
   ``LsbName``, ``LsbBlob`` and the 4-bit size tag of ``LsbTagged`` 4 bits
   into a byte.

Calibrators
   ``PolynomialCalibrator``, ``SplineCalibrator`` and
   ``MathOperationCalibrator``, as the ``DefaultCalibrator`` of an integer
   or float encoding on a float type, or of an integer encoding on an
   integer type, and a ``ContextCalibratorList``. Encoding uses the
   inverse calibrator. This works for polynomials of degree 0 or 1 with a
   non-zero slope, and for linear splines whose calibrated values strictly
   increase or decrease. Other calibrators are decode-only: encoding them
   fails with ``NotInvertible``. Engineering values are rounded to a raw
   integer as "Rounding to an integer" below says.

   The calibrator of an argument type, or of a parameter type in a
   ``CommandMetaData``, is refused by default, as XTCE's documents
   disagree on which way it runs (`contradictory 57`_), unless
   it is its own inverse. Under ``--resolve-open
   command-calibrator:invert`` it runs from the raw value to the
   engineering value, as above; under ``command-calibrator:direct`` it
   runs from the engineering value to the raw value, so encoding
   evaluates it, whatever its kind, and decoding inverts it, which works
   for the calibrators above and fails with ``NotInvertible`` for others.
   The assigned demo's ``SetScaled`` is read so.

   A ``PolynomialCalibrator`` term's power is its ``exponent``, whatever
   its place: terms may be left out, as for a power whose coefficient is
   0, and given in any order (`reading-contradictory-86`_). Two or more
   terms of one exponent are refused by default; ``--resolve-open
   polynomial-terms:accumulate`` counts every one, so their coefficients
   add, and ``polynomial-terms:override`` lets a later term replace an
   earlier one.

   A spline whose points aren't given in increasing order of raw value
   is refused by default, as XTCE doesn't say how it is read
   (`reading-undefined-118`_); ``--resolve-open spline-point-order:sort``
   sorts its points, and ``spline-point-order:step`` reads two at one raw
   value as a step. A spline of order above 1, or whose points' orders
   differ, is refused
   by default, as XTCE doesn't say how such a curve is drawn
   (`ambiguous 6`_); under ``--resolve-open spline-order:per-segment``, a
   spline's ``order`` applies to every segment, and a ``SplinePoint``'s
   own ``order`` to the segment that starts at it. A segment of order 0 is
   flat at its first point; order 1 interpolates linearly; order *k*
   interpolates with the polynomial through *k* + 1 points, the segment's
   first point and those after it (or as many before it as the end of the
   points needs). Outside the points, a spline with ``extrapolate`` true
   is read as `reading-incomplete-8`_ says: by default it is refused
   unless the segment at each end is flat; under ``--resolve-open
   spline-extrapolate:end-segment`` the first or last segment
   extrapolates, and under ``spline-extrapolate:clamp`` the value is the
   nearer end point's. With ``extrapolate`` false, decoding fails with
   ``Calibration``. In the demo, ``Curve`` is quadratic and ``Steps``
   flat, then linear, then quadratic.

   A ``MathOperationCalibrator`` is its postfix expression, compiled into
   ordinary code in each language: ``ThisParameterOperand`` is the raw
   value, ``ValueOperand`` a constant, and ``ParameterInstanceRefOperand``
   another value of the packet decoded before this one (a number, an
   enumeration's value or a boolean as 1 or 0), as for a criterion; an
   absolute time only under ``--resolve-open time-operand:type-epoch``,
   and never a string, binary data, an array or an aggregate
   (`undefined 56`_). A ``ParameterInstanceRefOperand`` naming the
   parameter being calibrated, with ``useCalibratedValue="false"``, is
   its raw value, the value calibrated, as the schema says the raw value
   is named (``MathOperationCalibratorType``); naming its calibrated
   value, as ``useCalibratedValue`` does when it isn't given, is
   `ambiguous 23`_. An operand naming a value the packet decodes after
   the one calibrated has no value yet, and is refused (`undefined
   85`_). Every
   operator is supported, with the operands from the bottom of the stack
   first:

   * ``+ - * /``, ``%`` (the modulo, with the sign of the divisor under
     ``--resolve-open modulo-sign:floored`` and of the dividend under
     ``modulo-sign:truncated``; see `reading-contradictory-30`_),
     ``div`` (the Euclidean quotient of two operands: the schema's
     notation shows one, but a quotient needs two), ``^`` (``x1**x2``),
     ``y^x`` (``x2**x1``), ``abs``, ``int`` (the integer part), ``min`` and
     ``max`` (``min`` gives the second operand only when it is smaller, so
     a NaN first operand stays), ``1/x`` and ``x!`` (of a whole number;
     NaN otherwise, infinity above 170);
   * ``ln``, ``log`` (base 10), ``e^x``, ``sin``, ``cos``, ``tan``,
     ``asin``, ``acos``, ``atan``, ``atan2`` (``atan2(x2, x1)``, as the
     schema says), ``sinh``, ``cosh``, ``tanh``, ``asinh``, ``acosh`` and
     ``atanh``, from the C library, whose results the IEEE rules give
     outside their domains (NaN, or an infinity at a pole);
   * the comparisons ``> >= < <= == !=`` and the logical ``&& || !``,
     which give 1 or 0 (``!`` takes one operand);
   * the bitwise ``<< >> & | xor`` and ``~`` (which takes one operand) on
     64-bit two's complement integers: the operands are truncated to
     integers, the result is NaN when one has no 64-bit value or a shift
     is outside 0 to 63, ``>>`` is arithmetic, and ``<<`` wraps; ``~`` is
     read so under ``--resolve-open complement:bitwise``, and as ``!``
     under ``complement:logical`` (see `reading-contradictory-30`_);
   * ``swap``, ``drop``, ``dup`` and ``over``, which rearrange the stack.

   A ``ContextCalibratorList`` picks the calibrator of the first
   ``ContextCalibrator`` whose ``ContextMatch`` holds, on values decoded
   before this one, and the ``DefaultCalibrator`` (or none) when none
   does. Where several hold, the first is used, as the schema says of
   ``ContextCalibratorList``: "The first in the list to match takes
   precedence" (XTCE 1.3 schema, lines 4060 and 4153). XTCE leaves
   nothing open here, so it is not one of the issues ``--resolve-open``
   resolves. Encoding evaluates the same criteria on the packet's fields and
   inverts the calibrator they pick, failing with ``NotInvertible`` only
   if that one can't be inverted. In the demo, ``Calibrated`` picks by
   ``CalMode`` and ``CalFlag``, and ``Derived`` has math operations on
   other values, an enumeration and a boolean among them.

   Calibrators that use other values must be in the packet's own types or
   array elements, not inside an aggregate type, which would bind them to
   different values in different packets.

   On an integer type the calibrated value is rounded (see "Rounding to
   an integer" below) to an integer of the type's ``sizeInBits`` (default 32)
   and ``signed`` (default true); decoding fails with ``OutOfRange`` if it
   doesn't fit, in the run-time codec and the generated code alike, even
   where the field that holds it, of 8, 16, 32, 64 or 128 bits, would: a
   signed 4-bit type holds -8 to 7, and a calibrated value of 8 fails. An
   uncalibrated integer type holds what its ``IntegerDataEncoding``
   holds, whatever its own ``sizeInBits``. A value given for such a type that the type doesn't
   hold, such as a negative value of an unsigned type, is refused when it
   is set: the run-time codec's ``Store.set`` and ``encode`` refuse it
   with a ``Range`` error that says the value, the range and why, and the
   generated encoders with ``OutOfRange``, before the inverse calibrator
   could make it a raw value that decodes to another value. In the
   generated Rust, C and C++ the value's field, of the type's signedness
   and of 8 to 128 bits, holds no negative value of an unsigned type,
   and their encoders refuse one it holds that the type doesn't, such as
   8 for a signed 4-bit type. The run-time
   codec refuses in the same way, when it is set, an integer that an
   uncalibrated integer type's ``IntegerDataEncoding`` doesn't hold, such
   as 300 for an 8-bit ``unsigned`` encoding, rather than only when the
   packet is packed; so does ``Store.set_raw``, in Rust, C and Python,
   for any raw value its ``IntegerDataEncoding`` doesn't hold, and
   ``Store.set`` for an enumeration's value that no label lists, kept
   under ``--resolve-open unlisted-enum:accept``, that its encoding
   doesn't hold.

   A raw value set with ``Store.set_raw`` is checked against its type's
   ``ValidRange`` (an argument type's ``ValidRangeSet``) by default, as
   encoding an engineering value checks it, and refused with
   ``OutOfRange`` outside it: a range ``--resolve-open
   valid-range-domain:raw`` applies to the raw value, or the range of a
   type with no calibrator, whose raw value is its engineering value, is
   checked when the value is set; a range that applies to the calibrated
   value (``valid-range-domain:calibrated``) is checked when the packet
   is packed, against the value the calibrator gives the raw value,
   calibrated and rounded as decoding the same bits would, since a
   calibrator may read the packet's other values; a raw value the
   calibrator can't calibrate is refused there too. The ranges are those
   the inheritance readings (``valid-range-inheritance``) give the type,
   and ``valid-range:accept``, which only decoding reads, doesn't relax
   the check. To send a raw value outside its ranges, such as to test how
   the other end refuses one, turn the check off for the store: Rust's
   ``Store::skip_raw_range_check(true)``, C's
   ``xtce_dyn_store_skip_raw_range_check(s, true)``, and C++'s and
   Python's ``Store.skip_raw_range_check(True)``; it is the only way to.
   The check against the encoding, above, is made all the same.

   The run-time codec packs a raw value set with ``Store.set_raw`` as it
   is, but whatever reads that value while the packet is packed, such as
   a criterion, an ``IncludeCondition``, a size or a custom algorithm's
   input, reads the engineering value decoding the same bits would give,
   unless it reads the raw value (``useCalibratedValue="false"``). Where
   an algorithm's input reads it and no engineering value of its type
   gives it, such as a raw value of 100 that a calibrator multiplying by
   10 makes 1000, which an 8-bit unsigned type doesn't hold, packing
   fails rather than give the algorithm no value for the input, and the
   algorithm isn't called: Rust's ``RunError::RawInput``, C's
   ``XTCE_DYN_ERROR_RAW_INPUT`` and Python's ``PacketError`` name the
   value, its raw value and the input, and say what to set, or which
   ``--resolve-open`` reading takes the raw value where one does.

Rounding to an integer
   XTCE doesn't say how a calibrated value, or a float, becomes an
   integer (`undefined 14`_), so tcs-xtce does as Yamcs's source does. A
   value through a calibrator, decoded into an integer type or encoded
   through the inverse calibrator into an integer encoding, is rounded
   half up, towards +infinity (Java's ``Math.round``: 2.5 is 3, -2.5 is
   -2, -0.5 is 0); a time's units, ``scale`` and ``offset`` count as a
   calibrator here. tcs-xtce departs from Yamcs in one place: a value
   that rounds below 0 for an unsigned integer is refused with
   ``OutOfRange``, as under every other reading, and never made 0, since
   0 would be another value than the one decoded or given. Decoding a
   calibrated value into an unsigned integer type refuses one that rounds
   below 0: with an 8-bit raw value in tenths, raw -35 is -3.5, which
   rounds half up to -3, and is refused; raw -3 is -0.3, which rounds to
   0, and is decoded as 0. Encoding a raw value that the inverse
   calibrator gives in an unsigned integer encoding refuses one that
   rounds below 0 likewise: with a 16-bit unsigned encoding and a
   calibrator of volts = counts x 0.01, -0.3 V is raw -30, and is
   refused; -0.003 V is raw -0.3, which rounds half up to 0, and is
   written as 0; -0.006 V is raw -0.6, which rounds to -1, and is
   refused. So does the check of a raw value against its type's
   ``ValidRange`` under ``--resolve-open valid-range-domain:raw``.
   tcs-xtce 0.8.1 and earlier made such a value 0, decoded or encoded. A
   float, or a time in seconds, encoded in an integer encoding without a
   calibrator is truncated towards zero (2.7 is 2, -2.7 is -2), as
   Yamcs's ``ArgumentTypeProcessor`` does.
   ``--resolve-open calibrated-rounding:half-away`` rounds every one half away
   from zero instead (2.5 is 3, -2.5 is -3, -0.5 is -1), with a negative value
   for an unsigned integer out of range; ``calibrated-rounding:half-even``
   rounds every one half to even, IEEE 754's default (2.5 is 2, 3.5 is 4,
   -2.5 is -2); and ``calibrated-rounding:toward-zero`` truncates every one
   towards zero, as C converts a float to an integer (2.7 is 2, -2.7 is -2).
   Rounding means a value may not survive encoding: in the demo,
   ``RecordCount`` is ``-4 + raw / 2``, so 1 encodes as raw 10 but raw 9
   decodes as 1 too. The type's ``ValidRange`` (an argument type's
   ``ValidRangeSet``) applies to the calibrated value under
   ``--resolve-open valid-range-domain:calibrated``, which refuses, as
   unsupported, a calibrated type whose range or set has
   ``validRangeAppliesToCalibrated="false"``, since it would never check
   it (its ``tcsxtce-0`` pin ignores such a range, as tcs-xtce 0 did).
   A size or count taken from it is bounded through the calibrator.
   Under ``valid-range-domain:raw`` it applies to the raw
   value instead, whatever ``validRangeAppliesToCalibrated`` says:
   decoding checks the raw value read, and encoding the raw value the
   inverted calibrator gives, rounded as an integer encoding rounds it
   (see `reading-contradictory-35`_).

   Encoding an integer or a float outside its type's ``ValidRange``, or an
   argument outside every range of its ``ValidRangeSet``, fails with
   ``OutOfRange``, as a range check for commanding should. A size or count
   that encoding computes from what it sizes is checked through that
   instead: too many elements fail with ``BadSize``. Decoding refuses a
   value outside its range with ``OutOfRange`` too, a size or count among
   them; with ``--resolve-open valid-range:accept`` it takes any value the
   encoding holds, but a size or count above its range still fails, with
   ``BadSize`` (`contradictory 34`_).
   A comparison with ``useCalibratedValue="false"`` reads its raw value
   (see Criteria).

Strings
   Every character set of XTCE: ``UTF-8``, ``US-ASCII``, ``ISO-8859-1``,
   ``Windows-1252``, ``UTF-16``, ``UTF-16LE``, ``UTF-16BE``, ``UTF-32``,
   ``UTF-32LE`` and ``UTF-32BE``. Generated fields hold UTF-8, and
   decoding and encoding convert. XTCE's ``UTF-16`` and ``UTF-32``
   "must be prepended with a Byte Order Mark": they are written with one,
   big endian (or little endian, with ``leastSignificantByteFirst``), and
   read in the byte order it gives, and decoding fails with
   ``InvalidString`` without it. The mark counts in the string's size.
   ``UTF-16LE`` and the other named byte orders have no mark; a
   ``byteOrder`` that contradicts one draws a warning, as CCSDS 660.1-G-2
   asks, and the character set's order is used. Decoding fails with
   ``InvalidString`` for bytes that aren't valid in the character set (an
   unpaired surrogate, a byte Windows-1252 leaves undefined, a byte above
   127 in US-ASCII), and
   encoding for a character the character set can't hold. The supported
   layouts are:

   * a fixed size (``SizeInBits/Fixed``) with a ``TerminationChar``,
     ending at it or at the end of the field (an empty
     ``TerminationChar`` is ``00``, the schema's default);
   * a fixed size with neither a ``TerminationChar`` nor a
     ``LeadingSize``, which XTCE's documents read two ways
     (`reading-contradictory-73`_): under ``--resolve-open
     string-fixed-padding:keep-padding`` the string is the whole field,
     as the Green Book (4.3.2.2.5.5.4) says: decoding keeps every byte of
     the field, zeros too, and encoding fails with ``OutOfRange`` for a
     shorter string; under ``string-fixed-padding:strip-nul`` it ends at
     its first NUL character, and a shorter one is written followed by a
     NUL character and zeros. In UTF-16 and UTF-32 such a string is
     refused by default (`reading-ambiguous-108`_); under
     ``nul-width:whole-character`` its NUL is a zero code unit (two bytes
     in UTF-16, four in UTF-32). Under either, a longer one fails with
     ``TooLong``. A boolean's two strings must fill the field, since
     decoding must give one of them back;
   * a fixed size with a leading size tag;
   * a variable size (``Variable``) with a termination character;
   * a variable size with a leading size tag;
   * either of these within a size that another field gives
     (``Variable`` with a ``DynamicValue`` or ``DiscreteLookupList``); a
     terminator must lie within it under ``--resolve-open
     missing-terminator:runtime-error``, the default (see
     `reading-undefined-102`_). That size may be more than the characters
     and their terminator or size tag take, and XTCE doesn't say what
     fills the rest: encoding writes zeros, and decoding ignores the rest
     or checks that it is zero, as ``--resolve-open unused-bits`` says
     (`reading-undefined-6`_), whose default, ``reject``, refuses such a
     string.

   Sizes must be whole code units. A size tag counts bytes under
   ``--resolve-open size-tag-unit:bytes``, bits under
   ``size-tag-unit:bits`` and characters under
   ``size-tag-unit:characters``, and the tag and terminator count in the
   string's sizes under ``string-size-includes:counted-in``, or beyond
   them under ``string-size-includes:counted-apart`` (see
   `reading-undefined-12`_). The
   termination character may be several bytes (``0D0A``, say), found
   only where a code unit starts; it must be a whole number of code
   units, and ``00`` stands for a zero code unit, so it is ``0000`` in
   UTF-16. When encoding, fixed fields with a terminator are padded with
   it and then zeros.

   A string type may also have a ``BinaryDataEncoding`` (fixed, or with a
   size another field gives). The field then holds the string's UTF-8
   bytes and nothing else: values must fill it exactly, as binary values
   do, and decoding fails with ``InvalidString`` unless the bytes are
   UTF-8. In the demo, ``Reply`` has ``Code`` (3 bytes) and ``Note``
   (``NoteSize`` bytes).

   A ``SizeRangeInCharacters`` is taken under ``--resolve-open
   size-range:characters`` only, as the least and most characters a
   value may have (see `contradictory 8`_). A ``restrictionPattern`` is
   taken under ``--resolve-open restriction-pattern:whole`` or
   ``search`` only, as a regular expression the value must match (see
   `reading-undefined-18`_).

Booleans
   An ``IntegerDataEncoding`` (zero is false, anything else true), or a
   ``StringDataEncoding`` in any of the layouts above, which holds
   ``oneStringValue`` or ``zeroStringValue`` (``True`` and ``False`` by
   default, or ``true`` and ``false`` with ``--resolve-open
   boolean-strings:lowercase``: see `contradictory 39`_). Encoding writes the
   string for the value. Decoding fails with ``OutOfRange`` for any other
   string; a fixed field's content ends at its terminator, so bytes after it
   don't matter. The two strings must differ and fit the encoding. In the demo,
   ``Reply`` has ``Answer``, which is ``yes`` or ``no`` in 4 bytes. A comparison
   with ``useCalibratedValue="false"`` compares such a boolean's string (see
   Criteria).

Binary
   A fixed size in bits, or a size in bytes another field gives. Values
   must have exactly that length in bytes. A fixed size that isn't
   whole bytes is refused by default, as XTCE doesn't say how its bits
   map to bytes (`undefined 5`_); under ``--resolve-open
   binary-partial:right-aligned`` such a value is held right-aligned, as
   a number is: a 12-bit field whose bits are ``ABC`` in hexadecimal is
   the bytes ``0A BC``, and encoding fails with ``OutOfRange`` if a bit
   above the field's is set. A size of a packet length field's, as
   a ``DynamicValue`` with a ``LinearAdjustment`` gives it, sizes data
   that fills the rest of a packet: the demo's ``Tailed`` command sizes
   its ``TailData`` from ``PacketLength``, less the float after it.

   A ``SizeInBits`` of ``-1`` is refused as unsupported by default. The
   schema allows it, as a ``FixedValue`` is any ``xs:long``, but XTCE
   gives it no meaning (`undefined 52`_); Yamcs reads it as the rest of
   the packet, or as what a transform algorithm that decodes it takes
   (see `Extensions to XTCE in other implementations
   <xtce-extensions.html>`__), and ``--resolve-open
   negative-size:rest-of-packet`` reads it so too. Any other negative size is
   refused.

Times
   ``AbsoluteTime`` and ``RelativeTime`` types with an integer or float
   ``Encoding`` are seconds, as doubles: the encoding's raw value,
   calibrated if it has a calibrator, then ``scale * value + offset`` in
   the ``Encoding``'s ``units``, converted to seconds. Every unit is
   supported but months and years, whose length XTCE leaves to the
   system: ``--resolve-open calendar-units:mean`` takes the Gregorian
   calendar's mean month (2,629,746 seconds) and year (365.2425 days),
   and they are refused by default (see `reading-incomplete-4`_). Encoding inverts the whole chain, so it needs an
   invertible calibrator, as for other values. A time's value is a double,
   so an integer encoding of more than 53 bits, such as a 64-bit count of
   nanoseconds, loses its low bits.

   Such a time's raw value is the count its encoding holds, before any
   calibrator and before its ``units``, ``scale`` and ``offset``: an
   integer for an ``IntegerDataEncoding`` and a float for a
   ``FloatDataEncoding``, all 64 bits of a 64-bit count kept. In the
   run-time codec, ``Store.get_raw`` gives it once a packet is unpacked
   (Rust's ``Store::get_raw``, ``Mission::get_field`` with ``Form::Raw``,
   C's ``xtce_dyn_store_get_raw`` and Python's ``Store.get_raw``), as
   ``Datum::Int`` or ``Datum::Float`` rather than ``Datum::Time``, and
   ``Store.set_raw`` takes it, refusing seconds; ``Store.get`` gives the
   seconds. A value set with ``Store.set`` has no raw value until it is
   packed and unpacked, so ``get_raw`` gives its seconds, as it gives a
   calibrated value's engineering value. tcs-xtce 0.8.2 and earlier gave
   a time with no ``units``, ``scale``, ``offset`` or calibrator its
   seconds as its raw value. Generated code keeps no time's raw value,
   as it keeps no other's, beyond those that alarms and validity
   conditions compare (see Criteria, below).

   A time with a ``StringDataEncoding`` holds its text, and one with a
   ``BinaryDataEncoding`` its bytes, unconverted, unless that encoding
   has transform algorithms, which give the time in seconds (see
   Transform algorithms). Neither may have ``units``, ``scale`` or
   ``offset``.

   The ``ReferenceTime`` (an ``Epoch``: ``TAI``, ``J2000``, ``UNIX``,
   ``GPS``, a date or a date and time; or an ``OffsetFrom`` another
   parameter) is recorded in the generated documentation and not applied:
   a value is the seconds from its reference, and converting between time
   scales such as TAI and UTC needs leap-second tables, which are outside
   a codec. Only a date and time written in the document, such as a
   comparison's value, is converted, when the document is read (see
   Criteria, below). An epoch that is none of those forms is reported.
   The demo's ``Times`` packet has one time of each kind.

Containers
   ``SequenceContainer`` entry lists with ``ParameterRefEntry``,
   ``ArrayParameterRefEntry`` and ``ContainerRefEntry``. Included
   containers are flattened in, or with a ``RepeatEntry`` become a list.
   An included container with a ``BaseContainer`` is its bases' entries,
   then its own, and its ``RestrictionCriteria`` must hold: decoding and
   encoding fail with ``Mismatch`` otherwise; repeated, it is checked of
   each copy. ``BaseContainer`` inheritance uses
   ``RestrictionCriteria``. One with a ``NextContainer`` also depends on
   the container that follows it in a stream, which a packet codec can't
   see: decoding its base never picks it, so decode it directly.
   Including an abstract container that others derive from (dynamic
   container matching) is refused by default, as XTCE's documents
   disagree on what it includes; ``--resolve-open dynamic-match:first``
   includes the abstract container's entries and then those of the first
   concrete container derived from it whose ``RestrictionCriteria`` hold,
   or the abstract one's alone when none does, and
   ``dynamic-match:overlay`` those of every one whose criteria hold, laid
   over one another (see `reading-contradictory-22`_). A concrete
   container is included as itself.

   A ``BinaryEncoding`` with a ``SizeInBits`` makes a telemetry container,
   whether a packet (with its base containers' entries) or an included
   one, occupy that many bits: a ``FixedValue``, or a ``DynamicValue``
   another field gives. It is padded with zeros after its entries; when
   their size varies, decoding and encoding fail with ``BadSize`` if they
   go past it. The demo's ``Framed`` includes containers of both kinds.
   So is each copy of a repeated container, by its own entries, whose
   size may vary from copy to copy. Entries that overlap (see
   `reading-undefined-8`_) don't change where the size is measured
   from: the container's start, and the padding follows the furthest
   bit they reach, leaving the bits of an earlier entry that a later one
   didn't overwrite as they are.
   A container without a ``BinaryEncoding`` has its base container's, as
   the Element Description's Table 4-19 says ("otherwise, child gets
   parent's content if specified"), so a base's ``SizeInBits`` sizes the
   whole packet of each container derived from it, not the base's own
   entries. An abstract base container is never a packet itself; a
   concrete one with a ``SizeInBits`` that others derive from is
   refused by default, as its own packet would share the size with
   theirs (`reading-ambiguous-9`_). Under ``--resolve-open
   inherited-size:shared`` they share it: its own packet is padded to
   it when no derived container matches, and each derived packet's
   entries must fit it too.

Error detection
   The ``ErrorDetectCorrect`` of a container's ``BinaryEncoding`` (of a
   sequence container, whether a packet, a base container or an included
   one, or of a command container): every ``CRC``, ``Checksum``, ``XOR``
   and ``Parity`` whose ``parameterRef`` names the field that holds its
   value. One without a ``parameterRef`` is refused as unsupported by
   default, as no XTCE document says which field then holds its value
   (`reading-undefined-104`_); ``--resolve-open check-location:ignore``
   leaves it out, with a warning. A document converted from XTCE 1.1 or
   1.2, which had no ``parameterRef``, needs one added for the check to be
   made. The
   field is not a field of the generated struct: encoding computes it once
   the packet is written, and decoding computes it and fails with
   ``BadChecksum`` if the field differs. It must be an uncalibrated
   unsigned binary integer, big or little endian in whole bytes, or, with
   ``--resolve-open check-field:raw-bits``, any value on an
   ``IntegerDataEncoding`` most significant bit first, whose raw bits hold
   the check (`undefined 75`_); nothing may take a size from it, and
   only ``--resolve-open check-criteria:computed`` lets a criterion read it
   (`undefined 31`_). A value wider or narrower than its field (a 16-bit
   CRC in an 8-bit field, say) is refused, since XTCE doesn't say how it
   would fit, unless ``--resolve-open check-size:low-bits`` holds its low
   bits in the field (`undefined 26`_). A check digit
   (``luhn``, ``verhoeff``, ``damm``) needs 4 bits, a parity bit 1, and a
   ``custom`` checksum's size is the application's.
   For a check in a base container, the field may be in that container
   or a derived one.

   The bits a value covers, as ``--resolve-open check-span:to-field``
   reads them (by default refused where the readings differ; see
   `reading-undefined-25`_): with ``reference="start"`` (the default),
   from ``bitsFromReference`` bits after the start of the container to its
   field, or to the end of the container if the field comes before them;
   with ``reference="end"``, from the start of the container to
   ``bitsFromReference`` bits before its end, as for a checksum in the
   container's last bits. Under ``check-span:exclude-field`` they run
   instead to the end of the container, from ``bitsFromReference`` bits
   after its start with ``reference="start"`` and from its start with
   ``reference="end"``, leaving out the field's own bits. The container's
   start and end are those of the
   packet for a packet or base container (the packet ends with its last
   byte), and those of the included entries for an included container.
   A base container of a container included once covers that container
   as it would cover a packet extending it: from the included
   container's start, as ``SumBase``'s check covers ``SumKid`` in the
   assigned demo's ``HoldSum``.
   Values are computed in the order of their fields, so a value may cover
   the fields of those before it, as in the demo's ``Checked``. Where a
   container has several checks and one's bits hold another's field,
   the order is as ``--resolve-open check-order`` says (by default
   refused where the readings would differ; see
   `reading-undefined-140`_).

   A command's included containers are checked the same way (see
   Commands).

   A check in an included container that is there only when an
   ``IncludeCondition`` holds (its own or that of a container including
   it) is checked where the container ends, and computed there when
   encoding, if the container is present: its bits all lie inside it. The
   demo's ``Guarded`` includes ``Block`` that way, directly and inside
   ``BlockWrap``.

   A checksum field may have an ``IncludeCondition`` (its own, or that of
   a container holding it). As for any entry, when the condition doesn't
   hold the field isn't in the packet, so there is no value to check or
   to write: decoding checks nothing and encoding computes nothing for
   it, and the entries after it move up. When it holds, the check is as
   above. The
   demo's ``Gated`` has three: ``GatedSum`` and ``GatedCrc``, there when
   ``GuardOn`` is true, and ``GatedCheck``, in an included container
   that is there when ``GuardOn`` is true, and there itself only when
   ``GatedData`` isn't 0. Such a field may be in transformed data: when the check is
   computed before the transform (`reading-undefined-74`_), it is
   written into the data only when the field is there. The assigned
   demo's ``GatedSum`` and ``LateSum`` hold ``GaS`` and ``LaS`` so in
   ``GateBox`` and ``LateBox``, which the application's ``Flip``
   transforms.

   A checksum field split into ``ParameterSegmentRefEntry`` segments is
   refused by default, as XTCE doesn't say which of its places the
   covered bits run up to (`undefined 83`_). Under ``--resolve-open
   segmented-check:first-segment`` the check covers the bits up to its
   first segment, and encoding writes the value, assembled as for any
   segmented value (by ``segment-order``, and little-endian as its
   encoding says), into each segment (see `reading-undefined-83`_ and
   `Limitations`_). The assigned demo's ``SplitSum`` and ``SplitLe``
   split ``SpS`` and ``SlS`` around ``SpY``.

   A check in a repeated container -- the container's own, one of its
   base containers', or that of a container it includes -- is refused by
   default, as XTCE doesn't say what it covers (`reading-undefined-31`_).
   Under ``--resolve-open repeated-check:each-copy`` each copy is checked
   on its own: decoding checks it once the copy is read, and encoding
   computes it once the copy is written. The container's own and its
   bases' checks cover the copy, from its start to its end after any
   padding, and before its transform if it has one (see
   `reading-undefined-27`_); an included container's cover that
   container. The field is then a member of the copy, which encoding
   fills in and decoding checks. A checksum field with a ``RepeatEntry``
   is refused, with no other reading (`reading-undefined-31`_).

   The algorithms, all over the covered bits taken most significant bit
   first, with a last partial word padded with zero bits:

   * ``CRC``: the ``width``-bit CRC (1 to 64) of ``Polynomial`` (without
     its top bit, as XTCE writes it), starting from ``InitRemainder`` and
     ending XORed with ``FinalXOR``, each truncated to the width. With
     ``reflectData`` each byte is taken least significant bit first, and
     with ``reflectRemainder`` the remainder is reflected before the final
     XOR, as in the usual model of CRCs (so CRC-32 is width 32,
     ``04C11DB7``, ``FFFFFFFF`` both ways and both reflections), once
     ``--resolve-open remainder-reflect`` says so: see `ambiguous 109`_.
     ``direction="leastSignificantBitFirst"`` reflects the data too (both
     together cancel, unless ``--resolve-open crc-direction`` says
     otherwise: see `undefined 51`_).
   * ``Checksum``: ``sum8``, ``sum16``, ``sum24`` and ``sum32``, the sum of
     the bytes modulo 2 to that many bits; ``unix_sum``, the checksum of
     BSD and GNU ``sum``; ``fletcher4``, ``fletcher8``, ``fletcher16`` and
     ``fletcher32``, Fletcher's checksum of that many bits, on words of
     half as many bits; ``adler32``; and ``luhn``, ``verhoeff`` and
     ``damm``, the check digit of the decimal digits in every 4 bits (a
     digit above 9 fails with ``InvalidValue``). ``custom`` is the
     application's function (see Custom algorithms).
     ``hashSizeInBits`` changes nothing.
   * ``XOR``: the exclusive or of the words the size of the field.
   * ``Parity``: the bit that makes the number of one bits even
     (``Even``) or odd (``Odd``), with the field's bit.

   The names follow Jacksum's, whose ``sum8`` to ``sum32`` and
   ``unix_sum`` they match. The demo's ``Checked`` packet has one of most
   kinds, and an included ``Block`` with its own check; its ``Send``
   command has a Luhn check digit.

Criteria
   ``RestrictionCriteria``, ``IncludeCondition`` and ``DiscreteLookup``
   take a ``Comparison``, a ``ComparisonList`` (all must hold) or a
   ``BooleanExpression``: a ``Condition``, or ``ANDedConditions`` and
   ``ORedConditions`` nested to any depth. Comparisons use the operators
   ``== != < <= > >=`` on calibrated or raw values (only ``==`` and ``!=``
   for booleans, strings and binary, unless ``--resolve-open
   order-kinds:natural`` orders them, `undefined 78`_), on values that
   are not arrays or aggregates (``--resolve-open compare-whole:json-equal``
   takes ``==`` and ``!=`` on one, `undefined 77`_). A ``Condition`` may
   compare two values of the packet instead of a value and a constant:
   both of the same kind (integer, enumeration, float, boolean, string or
   binary data), as a comparison of different kinds is refused
   (`undefined 79`_); a signed integer may be compared with an unsigned
   one, by value. In the demo,
   ``Gate``'s ``GateSpan`` is included when ``GateLo < GateHi`` or both
   are zero, ``Open``'s ``Data`` is 2 bytes when its ``Lo < Hi``, and
   ``Compared``'s ``CmpBelow`` is included when the signed ``CmpNeg`` is
   below the unsigned ``CmpPos``.

   With ``useCalibratedValue="false"``, a comparison reads the raw value,
   as the Element Description says (3.4.3.2.6): "the value should be
   converted to the ParameterType's DataEncoding data type". The raw
   value of an integer encoding is its integer, after any BCD decoding;
   of a float encoding, its float; of a string encoding, its string; of
   a binary encoding, its bytes. Where the raw value differs from the
   value, as for a calibrated integer or float, an enumeration's label
   or a boolean, the generated code and the run-time codec keep it
   beside the value while they decode or encode, in a local that
   allocates nothing, and the comparison reads that. A constant is in
   the raw value's form: an integer encoding takes an integer, in the
   forms given below, that its bits hold (so an integer-encoded boolean
   compares its raw integer, and ``2`` is not ``1``), a float encoding an
   ``xs:double``, a string encoding a string, and a binary encoding an
   ``xs:hexBinary``.
   A boolean held as text compares its string, ``oneStringValue`` or
   ``zeroStringValue`` exactly, and only with ``==`` and ``!=``, unless
   ``order-kinds:natural`` orders it as a string; with ``==`` and ``!=``,
   any other string is refused as invalid. Two values compared raw must
   have raw values of the same kind; a boolean held as text may be
   compared with another one, or with a string. The demo's
   ``RawCompared`` includes ``RawCountBig`` when ``RawCount``'s raw value
   is at least 100, ``RawLess`` when the raw ``RawCount`` is below the
   raw ``RawLevel``, ``RawSame`` when ``RawOn`` and ``RawAlt`` hold the
   same string, and so on; ``RawChosen`` extends it when the raw
   ``RawCount`` is 7. A raw value of an integer encoding of more than
   64 bits is kept as a wide integer, as such a value is held: the
   demo's ``WideRaw`` includes ``WideRawHigh`` when the 96-bit raw value
   of ``WideRawCal`` is at least 2\ :sup:`64`, and ``WideRawLow`` when
   the signed 128-bit raw value of ``WideRawSigned`` is at most
   -2\ :sup:`100`. A raw value of an aggregate's member or an array's
   element is kept in the same way, each one a comparison reads in a
   local of its own (at most 64 for one value): the demo's ``RawParts``
   compares the raw values of ``RawPair.First``, ``RawPair.Second``,
   ``RawList[1]``, ``RawList[2]``, ``RawVarList[1]`` (of an array whose
   count another value gives, so that a packet without it is refused as
   one comparing its value would be) and ``RawNest[1].First``. The raw
   value of data a transform algorithm decodes, binary data or a time, is
   the bytes on the wire that its BinaryDataEncoding holds, before the
   transform, kept as decoding reads them and encoding writes them, and
   compared with an ``xs:hexBinary``: the demo's ``RawWire`` compares
   those of ``RawBlob``, ``XorVar`` and ``RawStamp``.

   A raw value exists while a packet is decoded or encoded, so a raw
   comparison never fixes a field's value, and encoding checks one in a
   ``RestrictionCriteria`` after it writes the packet's values. Alarms
   and validity conditions read the packet's record, which keeps the
   raw values they compare when it is decoded: a generated record has a
   field ``raw_values`` (with ``_`` after it while a field of the packet
   has that name), holding a ``<packet>Raws`` struct, or dataclass, of
   them in Rust and Python, and ``None`` when the application made the
   record; in C, a ``<packet>_raws`` struct with ``has_raw_values``,
   which decoding sets. Encoding neither reads nor changes them.
   Without them, an alarm whose conditions
   compare one has no level, and a validity condition that does no
   result, as when a value it reads is absent. The run-time codec
   evaluates alarms on what it decodes, which keeps them. The demo's
   ``RawAlarmed`` raises ``RawAlLevel`` to a warning when
   ``RawAlCount``'s raw value is over 100, and to critical then when
   ``RawAlBlob``'s bytes on the wire are ``01020304``; ``RawAlValid`` is
   valid when ``RawAlPair.First``'s raw value is 7.

   A label whose ``Enumeration`` has a ``maxValue`` stands for every
   raw value from ``value`` to ``maxValue``: ``==`` and ``!=`` against it
   compare by membership of the range, as the demo's ``RawModeError``
   shows (``RawMode`` is ``Error`` for any raw value from 16 to 31).
   Encoding such a label writes ``value``.

   A comparison's ``value``, like an ``ArgumentAssignment``'s
   ``argumentValue``, is in the form XTCE gives its kind: an integer is
   an ``xs:integer`` in base 10, or, under ``--resolve-open
   integer-prefix:prefixed`` and as the Element Description recommends
   (3.4.3.2.6), one of the forms of the schema's
   ``FixedIntegerValueType``: ``HexadecimalType`` (``0x1F``),
   ``OctalType`` (``0o17``) or ``BinaryType`` (``0b101``), with no sign
   (``-0x1F`` is refused), as an ``initialValue`` may be too (see
   `reading-contradictory-46`_); a float an ``xs:double`` in XML
   Schema 1.0's form (``1.5``, ``-.5E1``, ``7.``, ``INF``, ``-INF``,
   ``NaN``), with only XML's space, tab, carriage return and line feed
   around it, as for every number (``+INF``, which XML Schema 1.1
   added, and Python's ``inf``, ``nan`` and ``1_000`` are refused, and
   one too large for a double is read as `reading-undefined-99`_ says);
   an enumeration one of its labels, or, as the Green Book's examples have
   it, one of
   its values (any other number is refused); a boolean ``true``,
   ``false``, ``1`` or ``0``, or the type's ``oneStringValue`` or
   ``zeroStringValue``, the form XTCE's initial values take, where the
   two forms differ only under ``--resolve-open boolean-values:either``
   (see `reading-ambiguous-8`_); a relative
   time an ``xs:duration`` (``PT1M30.5S``; years and months only as
   ``--resolve-open calendar-units`` reads them, as for time units); and an absolute time an ``xs:dateTime``,
   counted from its ``Epoch``. From ``UNIX`` or an epoch given as a date,
   it is counted in the calendar, without leap seconds (one without a
   time zone is UTC). From ``TAI``, ``GPS`` or ``J2000`` it is a time of
   UTC, counted with the leap seconds between, as the demo's
   ``GpsCheck`` compares ``GpsTime`` with 2026-01-01T00:00:00Z, 1451260818
   seconds of GPS time; it must have a time zone, and be from 1972 on and
   before the leap-second table expires (see `XTCE extensions`_). An
   ``xs:dateTime`` is refused for a time with no ``Epoch`` or an
   ``OffsetFrom``. A plain number for a time, which is neither form, is
   refused as an issue. A value outside what
   its encoding holds, or outside its type's ``ValidRange`` (or every
   range of an argument type's ``ValidRangeSet``), is refused too: XTCE
   says the value "must be within the ValidRange specified for the
   type", though the same schema also says a comparison's value "is
   truncated to use the least significant bits", which would make
   ``300`` on an 8-bit value 44; tcs-xtce takes the first reading, which
   fails on invalid data.

   A comparison of a value that may be absent, with a constant or with
   another value of the packet, is refused unless ``--resolve-open
   absent-compare`` says how (`undefined 34`_). Under
   ``absent-compare:absent-lowest``, as with C++'s ``std::optional``, an
   absent value is below every value: it is ``!=``, ``<`` and ``<=`` any
   constant, and not ``==``, ``>`` or ``>=`` it; under
   ``absent-compare:false`` every comparison with it is false.
   ``Compared``'s ``CmpFive`` is included when ``CmpOpt`` is present and
   5, and ``CmpNotFive`` otherwise, as the demo reads it with
   ``absent-compare:absent-lowest``. Values that may be absent can't be used
   by a calibrator. Only a plain ``==``
   comparison with a constant fixes a field's value, so derived packets
   chosen by other criteria keep those fields, and encoding checks them.

Locations
   ``LocationInContainerInBits`` relative to ``previousEntry`` (the
   default), ``containerStart``, ``containerEnd`` or ``nextEntry``. As
   XTCE says, the first two place the start of the entry and the last two
   its end. An entry located from either end has a fixed size, or one that
   values decoded before it give, so that its start is known before it is
   read: an array of fixed-size elements whose count or ``RepeatEntry``
   ``Offset`` another value gives, or a string or binary value whose size
   one gives. An included container located from the next entry needs a
   size known before it is read: all its entries take, fixed or given by
   values decoded before it, or its ``SizeInBits`` when a value decoded
   before it gives that; one with an entry included under a condition,
   or with transformed data, has none (see `Limitations`_).

   A ``containerEnd`` location puts the end of the entry that many bits
   before the end of its container: a ``FixedValue``, or a
   ``DynamicValue`` or ``DiscreteLookupList`` that values decoded before
   it give. The entry may be a parameter or argument, a segment, a
   ``FixedValueEntry``, an included container of a fixed size (one whose
   entries take a fixed number of bits, or a repeated one whose copies
   do), or an ``IndirectParameterRefEntry``, each parameter it can
   select placed by its own size. In a container with a fixed
   ``SizeInBits`` that is a place from its start. In a packet whose size
   varies, it is the packet's end, which decoding knows as the end of the
   data; there it must be the packet's last entry: only checks may follow
   it, or the other choices of the same indirect entry. It may have an
   ``IncludeCondition``; when it is absent, the packet ends after the
   entries before it. Decoding moves there (failing with
   ``BadPosition`` if that is before the previous entry's end) and treats
   the bits after it as the packet's; encoding writes it after the
   previous entry, moved on by the fewest zero bits that end the packet
   on a byte boundary, then the offset's bits as zeros. Bits that the
   decoded packet had before it are left out, as gaps are. The demo's
   ``EndGap`` places ``GapMid`` and ``GapLast`` ``GapLen`` bytes before
   the ends of the 32-bit ``GapTray`` and of the packet, ``GapLast`` only
   when ``GapFirst`` isn't 255.

   In an included container whose ``SizeInBits`` another value gives, that
   value, decoded before the container, says where it ends, and an entry
   located from its end is that place from its start: decoding and
   encoding fail with ``BadPosition`` if it is before the previous entry's
   end, so a size too small for the entries before it is an error rather
   than a read of their bits again. The demo's ``BoxedEnd`` puts
   ``BoxLast`` in the last byte of ``SizedBox``, which is ``BoxLen``
   bytes. The end of an included container without a ``SizeInBits``,
   whose entries' sizes vary, would depend on where those entries are,
   so an entry there can't be located from it (`undefined 28`_), unless
   ``--resolve-open end-unsized-container:packet-end`` takes the packet's
   end for it; in a repeated container it is refused even so, as every
   copy would place the entry on the same bits. Likewise
   ``end-self-sized:after-previous`` reads an entry
   whose size only decoding it tells after the one before it, and
   ``end-not-last:fit`` lets entries follow one located from the end of
   a packet whose size varies.

   An entry whose size other values give, located from an end, ends
   there all the same: decoding and encoding work out its size from those
   values first, and fail with ``BadPosition`` if it would start before
   the previous entry's end, even in a container of fixed size. The
   demo's ``VaryEnd`` packet ends the 64-bit ``VaryBlock`` with
   ``VaryCount`` 4-bit segments of ``VarySeg``, 4 bits apart; ends the
   ``VaryBoxLen``-byte ``VaryBox`` with ``VaryBytes``, ``VaryBytesLen``
   bytes; and ends ``VaryText``, ``VaryTextLen`` bytes, a byte before the
   end of the packet.

   A ``nextEntry`` location puts the end of the entry that many bits
   before the start of the entry after it in the same entry list: a
   ``FixedValue``, or a ``DynamicValue`` or ``DiscreteLookupList`` that
   values decoded before it give. When that entry is located from its
   container's start or end, this one goes back from there by the
   distance and its size: a fixed one, or one that values decoded before
   it give (failing with ``BadPosition`` if that is before the previous
   entry's end). Before an entry located from the end of a packet whose
   size varies, encoding writes it after the entry before it, then the
   distance's bits as zeros. Several entries in a row located from the
   next entry go back, one after another, from the first entry after them
   located otherwise. Before an entry located from the entry before it,
   the distance is the gap between them, and the next entry's own
   ``previousEntry`` offset, if it gives one, must be the same; where
   values give either, tcs-xtce can't tell they are, and refuses it (see
   `Limitations`_). In ``tests/mission/next-entry.xtce``, ``NextBack``
   ends ``NbA`` ``NbN`` bits before ``NbB``, and ``NextPair`` ends
   ``NpBox``, of
   ``NpA`` and binary data that ``NpN`` sizes, a byte before ``NpB``,
   the packet's last byte. An entry whose size only decoding it tells, such as
   a terminated string, has no start to go back to (`undefined 55`_),
   and is refused, unless ``--resolve-open
   next-self-sized:after-previous`` reads it after the entry before it,
   where it must end the offset's bits before the next entry starts. As
   XTCE 1.2 and 1.3 propose ``nextEntry`` for deprecation and say it
   "should be avoided", a container that uses it draws a warning. The
   demo's ``Tail`` packet has ``TailSum`` a byte before the end of a
   packet whose size varies.

   ``containerStart`` is the start of the
   packet for inherited entries, and the inclusion point for entries of
   an included container. A ``FixedValue`` offset may be negative,
   but one from ``containerStart`` or ``containerEnd``, which places the
   entry outside its container, draws a warning, as XTCE says such
   locations "should be flagged as likely errors". A
   ``DynamicValue`` or ``DiscreteLookupList`` offset is computed like a
   size, in bits, so it must be a whole number from 0 up to its bound
   (at most the maximum field size), or decoding and encoding fail with
   ``BadSize``; in
   the demo, ``Frame``'s ``FrameEnd`` comes ``FrameGap`` bits after the
   body. Repeated and fixed-size containers need fixed offsets.

Include conditions
   ``IncludeCondition`` (see Criteria) on
   ``ParameterRefEntry`` and ``ContainerRefEntry``, on values decoded
   earlier, which may themselves be conditional. The affected fields
   become optional. They are decoded when the condition holds, and
   encoded when the condition holds on the struct's fields. Encoding
   fails with ``Missing`` if the condition holds but the value is
   absent.

Commands
   ``MetaCommand`` with ``ArgumentList``, ``BaseMetaCommand`` and
   ``ArgumentAssignmentList``, and a ``CommandContainer`` that extends
   the base meta-command's container through a ``BaseContainer`` naming
   it (or, if the base meta-command has no ``CommandContainer`` of its
   own, the one it extends). Without a ``BaseContainer``, as the Element
   Description says (4.4.5.2.3.4: "Its CommandContainer is only inherited
   if the BaseContainer is explicitly set"), the command's container is
   its own entries alone, though it keeps the base meta-command's
   arguments and assignments; ``--resolve-open command-container-base:extend``
   makes it extend the base meta-command's container anyway, as Yamcs reads
   it. A ``BaseMetaCommand`` with no ``ArgumentAssignmentList`` is
   taken only under ``--resolve-open base-assignments:optional``, as
   XTCE's schema and its annotation disagree on whether the list is
   required (see `contradictory 24`_). A meta-command with a
   ``BaseMetaCommand`` and no ``CommandContainer`` is its base's
   container. The container
   may hold ``ArgumentRefEntry``, ``ArrayArgumentRefEntry``,
   ``ParameterRefEntry``, ``ArrayParameterRefEntry`` and
   ``FixedValueEntry`` (of any size; as XTCE says, a value larger than
   its size has its most significant unnecessary bits dropped, so ``A5``
   in 4 bits is ``5``), with ``IncludeCondition`` as in telemetry. Argument assignments act like ``==`` restriction criteria:
   they fix the value when encoding and select the command when decoding.
   An assignment holds for the commands derived from the one that makes
   it, unless one of them assigns the same argument: as the Green Book's
   Table 4-20 says, the derived command's assignment then replaces it.
   An assignment applies wherever its argument is encoded, in a base
   meta-command's container, the command's own or a derived command's.
   Decoding checks it once the argument is read; one that a derived
   command replaces, or whose argument the command's own container
   encodes, is checked once no command derived from it matches, and
   decoding fails with ``NoMatch`` when it doesn't hold.
   The ``RestrictionCriteria`` of a ``CommandContainer``'s
   ``BaseContainer`` (which XTCE gives on parameters in the command) act
   the same way. The demo's ``Arm`` has an optional argument and a
   72-bit pattern sent twice.

   A command container may also hold ``ContainerRefEntry``, naming a
   container of a ``CommandContainerSet`` or of telemetry, whose entries
   (and its bases', each base's ``RestrictionCriteria`` after its
   entries) are included as in telemetry. A ``CommandContainer`` of a
   meta-command without a ``BaseMetaCommand`` may extend such a container
   through its ``BaseContainer``. A ``CommandContainerSet`` container
   that extends a meta-command's ``CommandContainer`` is read only under
   ``--resolve-open command-container-extend:own-arguments`` (see
   `reading-contradictory-23`_). A ``CommandContainerSet`` container is
   also a container of its own, as the Green Book calls the set
   "identical in construction to TelemetryMetaData/ContainerSet"
   (660.1-G-2, 4.4.1): the run-time codec and the generated code look it
   up, decode and encode it as a telemetry container, its references
   naming the containers of ``CommandContainerSet``\ s or of telemetry.
   Decoding a telemetry container never picks a ``CommandContainerSet``
   container that extends it. One that extends a meta-command's
   ``CommandContainer`` can't be decoded on its own, having no values
   for the meta-command's arguments: its lookup says so, and the
   commands that include it are unaffected. In commanding, as the Element
   Description says (4.4.5.2.4.8), "RestrictionCriteria are assertions.
   The system processes the expressions to determine which values will
   make the expressions true": the ``==`` comparisons that such a
   ``RestrictionCriteria``, or an included meta-command's
   ``BaseContainer``'s, ANDs fix their values, as argument assignments
   do, unless in an included container with an ``IncludeCondition``,
   where they are checked; other comparisons are checked, and encoding
   and decoding fail with ``Mismatch`` when they don't hold (only under
   ``--resolve-open command-criteria:checked``, as XTCE doesn't say what
   is sent for them; see `undefined 38`_). A ``SizeInBits`` pads a
   command, or an
   included container, as in telemetry. The demo's ``Stamp`` includes
   ``Trailer``, which extends ``TrailerBase`` with a ``TrailerKind`` of
   7, which encoding writes, and is padded to 16 bytes. A repeated container
   is an array of aggregates, as in telemetry: the demo's ``Pairs`` sends
   ``PairCount`` copies of ``Pair``.

   A ``ContainerRefEntry`` may also name the ``CommandContainer`` of
   another meta-command, often an abstract one that only defines a part of
   commands. Its entries are included with that meta-command's arguments,
   after those of the container it extends (its ``BaseMetaCommand``'s,
   included the same way, or a container of a ``CommandContainerSet``),
   and its ``BaseContainer``'s ``RestrictionCriteria`` are checked. Its
   argument assignments, and those of its base meta-commands that it
   doesn't replace, fix what they assign, as a command's own do,
   except in an included container with an ``IncludeCondition``, where
   they are checked instead: decoding and encoding fail with
   ``Mismatch`` when they don't hold. The demo's ``SetLimits`` includes
   ``Limits``' container, which extends ``LimitsBase``'s and assigns
   ``LimitKind`` 7, and a second copy when ``Both`` is true. A length
   field in the included container measures that container (see the
   generated packet types). Repeated, such a
   container is an array of aggregates of its arguments, as a repeated
   container is in telemetry, and its assignments are checked on each
   copy: the demo's ``SetManyLimits`` sends ``LimitsCount`` copies of
   ``Limits``' container, each with a ``LimitKind`` of 7.

   A ``CommandContainer`` of a meta-command without a ``BaseMetaCommand``
   may also extend another meta-command's, through its
   ``BaseContainer``; XTCE doesn't say whose arguments the extended
   container then holds, and it is refused unless ``--resolve-open
   foreign-command-container:own-arguments`` takes them as the
   extending meta-command's, by name (see `reading-undefined-73`_).
   A ``CommandContainer`` of a meta-command with a ``BaseMetaCommand``
   that extends a container other than its ``BaseMetaCommand``'s is
   refused unless ``--resolve-open command-base-other:named`` takes the
   container it names as its only base (see `reading-contradictory-80`_).
   Both readings, and ``command-container-base``'s, hold for an included
   meta-command's container as for a command's own.

   The ``ErrorDetectCorrect`` checks of a container a command includes,
   of a ``CommandContainerSet``, of telemetry or of another meta-command,
   cover that container, as in telemetry (see Error detection), and
   those of one it repeats are read as `reading-undefined-31`_ says. A
   check or transform algorithms in a base container of a container a
   command includes, repeats or extends are refused, as XTCE doesn't say
   what they cover (see `reading-undefined-81`_).

Verifiers and significance
   A meta-command's ``VerifierSet``, ``DefaultSignificance`` and
   ``ContextSignificanceList``, reported as data by the run-time codec:
   tcs-xtce resolves their names and checks their values, and evaluates
   none of them, which is the commanding system's work.
   ``Mission::verifiers`` gives each verifier's stage, name, condition
   (a comparison, a ``ComparisonList``, a ``BooleanExpression``, a
   ``ContainerRef``, a ``ParameterValueChange`` or a
   ``CustomAlgorithm``'s name and inputs), ``CheckWindow`` or
   ``CheckWindowAlgorithms`` (their ``StartCheck``'s and ``StopTime``'s
   names and inputs), ``ArgumentRestrictionList``, a complete or failed
   verifier's ``ReturnParmRef`` and an execution verifier's
   ``PercentComplete``, its bases' combined with its own (see
   `reading-contradictory-66`_). ``Mission::significance`` gives each
   significance along the chain of base meta-commands, its own first,
   with its context's condition, ``reasonForWarning``,
   ``consequenceLevel`` (see `reading-contradictory-63`_) and the
   SpaceSystem at risk (see `reading-undefined-54`_),
   ``Mission::default_significance`` the one that holds by default, and
   ``Mission::default_significances`` those that do as ``--resolve-open
   significance-inheritance`` reads inheritance (see
   `reading-contradictory-74`_). A comparison's value is given as
   written, after checking that it fits the parameter's type; a
   duration as described in Durations below. A parameter, container or
   SpaceSystem named that doesn't exist, a value that doesn't fit, a
   positive ``instance`` (a value yet to come), a negative one unless
   ``--resolve-open instance-past:from-latest`` or ``instance-zero:last``
   lets it be reported as written (`reading-undefined-90`_), or a
   percentage or change from a value that
   isn't a number, is refused. An algorithm's
   inputs, here and in a context's or a transmission constraint's
   condition, are those of its ``InputSet``, in order: a parameter it
   reads (an ``InputParameterInstanceRef``, named by its ``inputName``,
   else by the parameter's name) or a ``Constant`` (named by its
   ``constantName``, its value as written); two inputs of one name are
   refused (see `Issues in the documents`_). Such an algorithm's
   ``ExternalAlgorithmSet`` must agree with any other algorithm's of the
   same name, as an ``AlgorithmSet``'s must (see
   `reading-ambiguous-17`_). The C bridge (``xtce_dyn_verifier``,
   ``xtce_dyn_significance`` and ``xtce_dyn_default_significance_at``,
   with ``xtce_dyn_verifier_condition_input`` and
   ``xtce_dyn_verifier_window_input`` for the inputs) and the Python one
   (``verifiers``, ``significance`` and ``default_significances``) give
   the same.

Sending a command
   A meta-command's ``TransmissionConstraintList``, ``Interlock``,
   ``ParameterToSetList`` and ``ParametersToSuspendAlarmsOnSet``,
   reported as data by the run-time codec as verifiers are: resolved and
   checked, never acted on. ``Mission::constraints`` gives each
   transmission constraint's condition, ``ArgumentRestrictionList``,
   ``timeOut`` and ``suspendable``, its own first and then each base's;
   ``Mission::interlock`` the ``Interlock`` of the command or its
   nearest base, with the SpaceSystem it holds back (see
   `reading-undefined-58`_), the stage to wait for, the percentage and
   ``suspendable``; ``Mission::parameters_to_set`` each parameter to set,
   with its ``NewValue``, checked against the parameter's type, or its
   ``Derivation``'s postfix items, which must be numbers as a
   ``MathOperation``'s are (see `reading-undefined-56`_), and its stage
   (see `reading-contradictory-75`_); and
   ``Mission::alarm_suspensions`` each parameter whose alarms it
   suspends, with the ``suspenseTime`` and the stage that starts it (see
   `reading-undefined-57`_). A ``verificationProgressPercentage`` given
   with a stage other than ``queued`` or ``executing``, which the schema
   says it doesn't apply to, is reported as given, with a warning, under
   ``--resolve-open progress-stage:as-given`` (see `contradictory 67`_).
   The C
   and Python bridges give the same.

Durations
   A ``CheckWindow``'s ``timeToStartChecking`` and
   ``timeToStopChecking``, a transmission constraint's ``timeOut`` and an
   alarm suspension's ``suspenseTime`` are ``xs:duration`` values, read
   exactly into a ``Duration``: its text as written, its sign, and its
   years, months, days, hours, minutes, whole seconds and nanoseconds,
   each as written. ``Duration::fixed_nanoseconds`` gives its length,
   negative for a negative duration, where it has no years, months or
   days; where it has any, it gives none, as XTCE leaves their length to
   the system (see `reading-incomplete-4`_), and the parts are left for
   the application to reckon. A value not in ``xs:duration``'s form is
   refused, naming the attribute; so, as a limitation of tcs-xtce's own
   rather than XML Schema's, is one with a part of 2^64 or more, with
   seconds to more than nine decimal places (beyond a nanosecond) unless
   the rest are zeros, or whose hours, minutes and seconds come to 2^63
   seconds or more: such a duration is refused, never rounded. The C
   bridge gives a duration's parts and length as an
   ``xtce_dyn_duration`` (its length as ``fixed_seconds`` and
   ``fixed_nanoseconds``, signed alike, as protobuf's ``Duration`` has
   them) from ``xtce_dyn_verifier_duration``,
   ``xtce_dyn_constraint_time_out`` and
   ``xtce_dyn_alarm_suspension_time``, and its text as before; the C++
   interface as the ``start_duration``, ``stop_duration``,
   ``time_out_duration`` and ``time_duration`` members, and the Python
   one as the keys of those names, a ``dict`` of the parts with
   ``fixed_nanoseconds``.

Block commands and imported meta-commands
   A ``BlockMetaCommand``, reported as data by the run-time codec:
   ``Mission::block`` finds one by its path, ``Mission::block_steps``
   gives each step's meta-command and the argument values the step
   gives, in order, and ``Mission::block_step_command`` the step's
   meta-command's handle. Each step names a concrete meta-command, or,
   under ``--resolve-open block-nesting:expand``, a block whose steps
   take its place, and each of its arguments has a value, from the step,
   or, as ``--resolve-open block-step-values`` allows, an
   ``ArgumentAssignment`` or an ``initialValue`` (see
   `reading-undefined-60`_). Sending the steps is the application's;
   ``Mission::pack_block`` packs them, as one packet for each step or one
   joining them, as ``--resolve-open block-packets`` says (see
   `reading-ambiguous-110`_), and a block of more than one step is refused
   by default. A ``MetaCommandRef`` gives the meta-command it names a
   second name in its SpaceSystem, which references and
   ``Mission::meta_command`` follow to it, as ``--resolve-open
   meta-command-ref:alias`` reads it (see `reading-undefined-61`_). The C
   and Python bridges give the same: ``xtce_dyn_pack_block`` and
   ``Mission.pack_block`` pack a block.

Segments
   ``ParameterSegmentRefEntry``, ``ContainerSegmentRefEntry`` and
   ``StreamSegmentEntry``, in telemetry and command containers. When the
   segments of a parameter in one entry list make up its whole encoding,
   of at most 64 bits, the value is assembled: its encoding is the bits
   of its segments, in the order their ``order`` attributes give (all or
   none of them must have one) or else in the order they come, decoded as
   if it started at the beginning of a byte. The value becomes a field
   after its last segment, and later entries may use it. Encoding encodes
   the value and writes each segment's share of its bits.

   Segments of a parameter in one entry list with more bits than its
   encoding are refused as an issue, as is a ``ContainerSegmentRefEntry``
   with more bits than its container, as the Green Book asks
   (4.3.4.8.4, p. 4-142; 4.3.4.8.6, pp. 4-143 and 4-144: "If the
   referenced container's size underflows the specified segment, an
   error or warning should be produced"). A parameter's are not checked
   when the size of its encoding is known only when it is decoded, nor
   for an encoding of more than 64 bits or segments with an
   ``IncludeCondition``.

   When the ``ContainerSegmentRefEntry`` segments of a container in one
   entry list add up to exactly its size, the container is put back
   together. Its segments hold its bits in the order their ``order``
   attributes give (all or none of them must have one), or else in the
   order they come, the first from the container's start, as the
   schema's annotation of ``ContainerSegmentRefEntryType`` assumes the
   first part of a container comes first. Each of the container's
   parameters is then a field of the packet, decoded and encoded where
   the segment holding it is; one split between two segments is
   assembled as a parameter's own segments are, and becomes a field
   after the last of them, from which later entries may use it. The
   ``RestrictionCriteria`` of the containers it extends are checked once
   all of it is read. The bits of an ``Offset`` between the repeats of a
   segment entry aren't the container's: decoding skips them and
   encoding writes zeros. The demo's ``Reassembled`` packet holds the
   32-bit container ``Halves`` as a 12-bit segment with ``order`` 2,
   another value, and a 20-bit segment with ``order`` 1, the first part
   of ``Halves``; ``HalfW`` is split between the two.

   A container is put together so only when its size is fixed and it
   holds parameters of fixed size that are always there,
   ``FixedValueEntry`` entries and padding, one after another, with any
   ``FixedValueEntry`` within one segment and any parameter split
   between segments at most 64 bits. Other segments that make up the
   whole container are refused as unsupported, saying why: those of a
   container with other entries, those with an ``IncludeCondition`` or
   repeated as many times as a value says, and those adding up to two
   copies of the container or more. So are the segments of a container
   whose size is known only when it is decoded, as which of its bits
   each segment holds can't be told. Segments that add up to more than
   their container, but less than two copies of it, are refused by
   default (``--resolve-open container-segment-bits:reject``), as XTCE
   doesn't say which of them is left short; ``first-bits`` leaves the
   last short and ``last-bits`` the first, and the short segment takes
   only the bits of the container it holds (see `reading-ambiguous-20`_).

   XTCE's segments may also be spread over several packets, which a
   packet codec can't put together. So a segment of a parameter that the
   entry list doesn't complete (or that varies in size, or has more than
   64 bits, or has an ``IncludeCondition``), a segment of a container
   that the entry list holds only part of, and every stream segment, is
   a field of its own that holds the segment's bits as they are: an
   unsigned integer of up to 64 bits, or else binary data,
   right-aligned when it isn't whole bytes (see Binary), and at most the
   maximum field size, as any field is. It is
   named for what it is part of and its ``order``, or its place among
   that thing's segments in the entry list: ``SegPartSegment0``. The demo's
   ``Segmented`` packet splits a 16-bit word around another value and
   sends a float's halves low half first; ``Split`` sends a command
   parameter's bytes the same way. ``WideSegs`` sends 100 bits of binary
   data as a 70-bit segment and a 30-bit one around another value.

   A segment entry repeated a fixed number of times, one right after
   another, is that many segments, so they can still make up a value.
   One whose ``RepeatEntry`` count another value gives, or with an
   ``Offset`` between the repeats, is a list of raw segments, like an
   array, unless they are segments of a container that the entry list
   holds the whole of. A repeated segment located from the end of its
   container takes
   its repeats' bits and the gaps between them, which may be fixed or
   given by values decoded before it. XTCE doesn't say which parts of a
   value the repeats of an entry with an ``order`` are; by default such
   an entry is refused, and under ``--resolve-open
   segment-repeat-order:count-up`` an ``order`` of N numbers its first
   repeat, and the rest are N + 1 and on, so no other entry of the value
   may have those orders (see `reading-undefined-87`_). The demo's
   ``Repeated`` packet assembles ``RepWord`` from four repeated 8-bit
   segments, sends ``RepCount`` 4-bit segments of ``RepTail``, and puts
   the 16-bit container ``Section`` back together from two 8-bit
   segments 4 bits apart. In ``EndSegs``, two 4-bit
   segments of ``EndPair``, 4 bits apart, end the 16-bit
   ``EndSegBlock``, and ``EndWord``'s two 8-bit segments end a byte
   before the end of the packet. In ``Ordered``, ``OrdWord``'s two 4-bit
   segments with ``order`` 3 are its parts 3 and 4, its low byte, and
   the 8-bit one with ``order`` 1 after them its high byte.

Indirect entries
   ``IndirectParameterRefEntry``, which dwell telemetry uses: the entry
   is the parameter that the value of its ``ParameterInstance`` names.
   That value may be an enumeration whose labels are parameter names.
   With an ``aliasNameSpace``, it may instead be an enumeration whose
   labels, or an integer or string whose values, are aliases in that name
   space, as Yamcs reads it. Each parameter the value can name gives an
   optional field, present when the value names it. An enumeration
   label that names no parameter is an issue, since the value must name
   one (Element Description 4.3.4.8.8), and so is a selector that is a
   float, binary data, a time, an array or an aggregate, which can't be a
   name. A boolean selector is refused, unless ``--resolve-open
   indirect-boolean:string`` takes its ``oneStringValue`` or
   ``zeroStringValue`` as the name, as an enumeration's label
   (`undefined 33`_). An entry may not choose a checksum field
   (`undefined 76`_), nor be chosen by a value decoded after it
   (`contradictory 79`_). A
   value that is none of the enumeration's labels, or (for an integer or
   string) names no parameter, fails with ``Mismatch``, when decoding
   and when encoding, before anything after it. In the demo's ``Dwell`` packet, ``DwellSel`` chooses
   ``DwellTemp`` or ``DwellVolt``, and ``DwellAliasSel`` chooses them
   again by their ``dwell`` aliases, as ``dwell_temp2`` and
   ``dwell_volt2``. With a ``RepeatEntry``, the parameter it names is
   repeated: its field is an array of the copies, as for any repeated
   entry.

   Without an ``aliasNameSpace``, a string selector holds a parameter's
   name: any parameter in the mission, by its own name (when that finds
   it from the entry's ``SpaceSystem``, as a reference would) or its full
   path, such as ``DwellTemp`` or ``/Demo/DwellTemp``. Names too long
   for the string are left out. The packet then has an optional field
   for every other parameter, so its generated code grows with the
   mission; an enumeration or an alias name space keeps it to the
   parameters meant. A value naming a parameter that can't be read
   there (one whose size comes from a value the packet doesn't have)
   fails with ``Mismatch``. An
   integer selector likewise holds a name, so it can only name
   parameters whose names are numbers. When there are none, it can never
   select anything, and every packet would fail, so the generator refuses
   the document, saying how to fix it: an ``aliasNameSpace`` whose
   aliases are numbers, or a selector that is an enumeration of parameter
   names or a string. The demo's ``DwellByName`` packet has ``DwellName``.

   The packet's own fields keep their names; a parameter the selector
   can choose that has the same name as one of them gets a number
   after it (``dwell_end2``). Only one of the choices is ever there, so
   ``MAX_BYTES`` counts the largest of them.

Alarms
   A parameter type's ``DefaultAlarm`` and ``ContextAlarmList``. The
   ``ContextAlarm`` elements whose ``ContextMatch`` holds pick a
   definition, as ``--resolve-open context-alarms`` reads them (the
   first, by default refused where the readings differ; see
   `contradictory 82`_), else the ``DefaultAlarm`` applies; the level a
   definition gives is the most severe of
   what the definition says (a definition with ranges of more than one
   kind, or with ranges, labels or patterns and also ``AlarmConditions``
   or a ``CustomAlarm``, only under ``--resolve-open
   alarm-kinds:most-severe``, as XTCE doesn't say how kinds of alarm
   combine; see `undefined 41`_):

   * ``StaticAlarmRanges`` of integers, floats and relative times (with
     ``timeUnits``): with ``rangeForm="outside"`` (the default) a value
     outside a level's range raises that level, so the ranges nest, watch
     innermost; with ``"inside"``, a value inside it does. Outside, an
     inclusive bound is in alarm and an exclusive one isn't, as the
     Element Description's example (4.3.2.3.7.2.1) has it: a
     ``WarningRange`` with ``minInclusive="-5" maxInclusive="5"`` leaves
     -5 < x < 5 normal (``--resolve-open alarm-bounds:bound-normal`` makes
     -5 <= x <= 5 normal, as Yamcs does). Inside, the bounds are the alarm
     range's. A missing bound is infinite, and a NaN is outside every
     range. A range, here or in
     a ``ValidRange``, with both ``minInclusive`` and ``minExclusive``
     (or both maximums) is an error in the documents, as XTCE says two
     would "not make sense": the run fails, even with
     ``--skip-unsupported``, and the message names the type and the
     range.
   * ``AlarmMultiRanges``: each ``Range`` raises its own ``level``, by its
     own ``rangeForm``. A value in no range is at watch, as the schema
     says such values are "non-normal" without saying at which level
     (`undefined 43`_); ``--resolve-open multi-range-outside`` chooses
     another. A range at ``normal`` covers its values, so they are
     normal. Whether the values between the bounds of an outside range
     are normal or in no range is read as ``--resolve-open
     multi-range-inside`` says (`ambiguous 26`_).
   * ``EnumerationAlarmList``: the level of the value's label, else
     ``defaultAlarmLevel``. An ``enumerationLabel`` that is none of the
     type's labels is an error in the documents, as XTCE asks for that
     check (see below).
   * ``StringAlarmList``: the level of the first ``matchPattern`` that the
     whole string matches (``--resolve-open alarm-match:whole``), or a
     part of it (``alarm-match:search``), else ``defaultAlarmLevel`` (see
     `reading-undefined-40`_). Patterns use
     Python's syntax (as Java's mostly does), without backreferences or
     lookarounds; ``\d``, ``\w`` and ``\s`` are ASCII. The generator
     compiles each to an automaton, so no runtime needs a regular
     expression library.
   * ``AlarmConditions``: each level whose criteria hold, for any type.
   * ``disabled="true"``: no alarm.

   ``alarms()`` lists each value with an alarm and its level, from
   ``normal`` up to ``severe``, or none for a value that is absent or
   whose parameter's ``ValidityCondition`` doesn't hold (see Validity
   conditions). The values are fields, and the members and elements of
   aggregates and arrays, however deep, whose types have alarms (XTCE
   gives aggregate and array types none of their own):

   * A value in no array, a field or a member such as ``attitude.roll``,
     always has one entry, with no level when it is absent.
   * A value in an array has one entry for each element decoded, such as
     ``grid[2][5]`` or ``recs[3].temp``, and none when the array is
     absent; an array whose count varies gives as many as it holds.
   * A parameter whose ``ValidityCondition`` doesn't hold gives its
     members and elements no level, as it gives itself none.

   Each entry is named by a fixed pattern, the value's names with ``[]``
   where each index goes, and its indices, one for each dimension of the
   arrays it is in, at most 8 (``XTCE_PK_MAX_RANK``); the name is made
   into text only when it is shown, into a buffer the caller supplies.
   Generated code names values as its fields are named
   (``attitude.roll``, ``grid[2][5]``); the run-time codec names them by
   their XTCE names, as its slots are (``Attitude.Roll``, ``Grid[2][5]``,
   ``Recs[3].Temp``). The indices are XTCE's: each dimension's from its
   ``StartingIndex``, listed in the document's order, in generated code
   as in the codec, though a generated array's elements are a flat list
   from 0, in the order the packet holds them: the last dimension's
   changing fastest, or the first's under ``--resolve-open
   array-order:column-major``.

   .. table:: An alarm entry in each language

      ====================  ==============================================
      Language              An entry
      ====================  ==============================================
      Rust                  ``pk::Alarm``: ``pattern``, ``index`` and
                            ``rank`` (``indices()``), ``level``;
                            ``name()`` formats as the name
      C/C++                 ``xtce_pk_alarm``: ``pattern``,
                            ``index[XTCE_PK_MAX_RANK]``, ``rank``,
                            ``level``; ``xtce_pk_alarm_text(a, buf, cap)``
                            writes the name like ``snprintf``
      Python                ``(name, level)``, the name written out
      ====================  ==============================================

   The caller owns the list, made once at setup: in Rust
   ``pk::Alarms<N>`` with ``N`` at least the packet's ``ALARMS``, which
   compiling checks, passed to ``alarms(&mut out)``; in C an array of
   ``T_ALARMS``. ``ALARMS`` is the most entries the packet gives: one for
   each value in no array, and for each value in arrays the product of
   their largest counts. Every array in a packet has a largest count, so
   the list never grows; an array whose count another value gives is as
   large as that value's range allows, so give such counts a
   ``ValidRange`` to keep the list small.

   Criteria may compare any field of the packet, before or after the
   value. Integers are compared with the ranges exactly, in every
   language. Criteria that read a parameter some packet holds without
   the alarm's own value are read as `reading-incomplete-17`_ says.

   Some alarms depend on earlier samples of the parameter, which a packet
   doesn't hold: ``alarms()`` judges them by this sample alone, and
   ``monitor(m, t)`` counts the earlier samples, whose state the
   mission's ``AlarmMonitor`` ``m`` keeps (in C ``P_AlarmMonitor``, set up
   with ``P_AlarmMonitor_init``), at time ``t`` in seconds. It keeps one
   state per parameter, whatever packets hold it, and one for each
   member, and for each element of a value in an array, all made at
   setup: each counts its own ``minViolations`` and ``minConformance``
   and keeps its own earlier values. An element that isn't decoded,
   past the count of an array whose count varies, leaves its state as
   it was.

   * ``minViolations``: an alarm is raised only once that many samples in
     a row are in alarm; ``minConformance``: it is cleared only once that
     many in a row are not. In between, the last level raised stands.
     Once raised, each sample in alarm sets its level at once, higher or
     lower; an alarm with ``minViolations`` or ``minConformance`` above 1
     that can raise more than one level is refused by default, as XTCE
     doesn't say whether the count applies again at each change of
     level, up or down (`undefined 44`_), and read so under
     ``--resolve-open alarm-level-change:immediate``.
   * ``ChangeAlarmRanges``: the ranges apply to how much the value
     changed since the sample ``spanOfInterestInSamples`` before it, or
     for a span above 1 as ``--resolve-open change-sample-span`` says
     (`contradictory 88`_), per sample or (``changePerSecond``, the
     default) per second between the two samples' times, and with
     ``changeBasis="percentageChange"`` as a percentage of the earlier
     sample's size: a change from Q to the later R is (R - Q) / Q, so
     that a rise from 10 to 15 is 50% and a fall is negative. A
     percentage of an earlier sample of 0 can't be judged: the alarm
     monitor fails, naming the value, with the error ``PercentOfZero``
     (``XTCE_PK_PERCENT_OF_ZERO`` in C), from the generated code's
     ``monitor``, ``Mission::monitor_alarms`` and their C and Python
     forms; that sample isn't recorded, and the values after it in the
     packet aren't evaluated. Before, tcs-xtce let a change from 0 raise
     nothing, which hid the sample's alarm. Until there is an earlier
     sample, the value's level is as ``--resolve-open change-too-few``
     says (`incomplete 18`_): the change raises nothing, or the value has
     no level; between the samples judged under
     ``change-sample-span:decimate``, as ``--resolve-open
     change-unjudged`` says (`incomplete 19`_); when the times are equal,
     the change raises nothing. A range that isn't symmetric about
     zero is refused by default, as the schema compares the change's
     absolute value with it and the Element Description's examples the
     signed change
     (`contradictory 27`_): ``--resolve-open change-sign:signed`` compares
     the signed change, ``change-sign:absolute`` its absolute value.
   * ``ChangePerSecondAlarmRanges`` of relative times: the same, per
     second, in ``timeUnits``.

   The demo's ``Alarmed`` packet has one of each kind that a packet can
   judge alone, ``Trend`` the others, and ``MemberAlarmed`` alarms of
   members and elements: contexts on another parameter and on a sibling
   member, a change alarm
   on a member, a grid numbered from 1, records as many as ``MaCount``
   says, each in alarm only after two samples, and arrays in aggregates
   in an array. The test tools keep one monitor for all the vectors, each
   at the time of its index, and print the levels after the packet (and
   the monitor's, when they differ): ``... | alarms: al_mode=normal,
   al_temp=warning, ...``, ``... | alarms: ..., ma_grid[2][1]=warning,
   ...``.

   A packet can't evaluate some alarms. Each of these is unsupported:
   without ``--skip-unsupported`` the run fails, naming the packet, the
   field and why. With ``--skip-unsupported`` the run goes on, dropping
   only what the list says; the field is still decoded and encoded, and
   each drop is reported, as a warning (``skipped ...``) and in the
   packet's generated documentation.

   * A ``ContextMatch`` that reads a value the packet doesn't hold, or one
     the packet computes from its data (a size field): only that context
     is dropped. The alarm keeps its other contexts and its
     ``DefaultAlarm``. A checksum field is read as received, kept with
     the packet's raw values (see Criteria): it equals the value the
     check computes, or decoding fails with ``BadChecksum``. A packet the
     application makes has no value received, and such an alarm or
     validity condition has no result. The assigned demo's ``SwA`` and
     ``SwB`` read ``SwS`` so, and so does ``SwX``'s
     ``ValidityCondition``.
   * ``AlarmConditions`` or ``CustomAlarm`` inputs, in the
     ``DefaultAlarm`` or a ``ContextAlarm``, that read such a value: only
     that field's alarm is dropped, its ``DefaultAlarm`` and contexts
     alike.
   * ``ChangeAlarmRanges`` or ``ChangePerSecondAlarmRanges`` on an
     array's elements, or on members of an array's elements: only that
     alarm is dropped. A member of an aggregate in no array may have
     them.
   * An alarm of a value in arrays of more than 8 dimensions in all, or
     in an array whose indices go past 32 bits: only that alarm is
     dropped.
   * The ``ContextMatch``, ``AlarmConditions`` or ``CustomAlarm`` input
     of a value in an array that reads an element of that array by index
     (``Recs[1].Id`` for ``Recs[].Temp``): XTCE says nothing of whether
     it means that element or the value's own (``--resolve-open
     alarm-own-array:reject``, see `reading-undefined-82`_). A context is
     dropped, the others drop the alarm. A path that names one value, through no
     array the value is in, is evaluated as for a field: another
     parameter, a member of one (``P.x``), or a sibling in the value's
     own parameter (``Attitude.Rate`` for ``Attitude.Roll``).
   * ``ChangeAlarmRanges`` with a ``spanOfInterestInSeconds``, which
     needs times the packets don't give: only that field's alarm is
     dropped, its ``DefaultAlarm`` and contexts alike.
   * A ``CustomAlarm`` with an input it can't take: another parameter
     that may be absent, a value or ``Constant`` that isn't a number, or
     more inputs than a hook takes: only that field's alarm is dropped.
     An alarm may read its own value, which may be absent, since it is
     there whenever the alarm is evaluated: the demo's ``DwellByName``
     may hold ``HkA``, whose ``Bands`` reads ``HkA``.
   * Another alarm of a type that tcs-xtce can't evaluate: a
     ``ChangePerSecondAlarmRanges`` on a time held as text, which has no
     seconds (`undefined 19`_), or as bytes without transform algorithms
     to give its seconds (one with them is taken as any time is), or a
     ``StringAlarmList`` pattern that uses what isn't supported (a
     backreference, look-around or flags other than a leading ``(?i)``)
     or is too large: only that field's alarm is dropped.

   ``--skip-unsupported`` skips only what tcs-xtce can't do, never an
   issue in the documents. Issues in an alarm always fail the run,
   with or without it, as a loop does:

   * an ``enumerationLabel`` that is none of the type's labels;
   * ranges or ``ChangeAlarmRanges`` on a value that isn't a number;
   * a range with two minimums or two maximums;
   * a ``matchPattern`` whose syntax is invalid;
   * a ``ContextMatch``, ``AlarmConditions`` or ``CustomAlarm`` input
     that names a parameter that doesn't exist, or compares a value with
     what it can't be (such as an integer with ``high``).

   A ``CustomAlarm`` is its hook's (see Custom algorithms).

Validity conditions
   A parameter's ``ParameterProperties/ValidityCondition``, the same
   ``MatchCriteriaType`` in XTCE 1.1, 1.2 and 1.3: a ``Comparison``, a
   ``ComparisonList``, a ``BooleanExpression`` or a ``CustomAlgorithm``
   (a criterion hook, see Custom algorithms), on any values of the
   packet, before or after the field, compared as restriction criteria
   compare them. ``validity()`` lists each field whose parameter has
   one and whether it holds: ``valid``, ``invalid``, or none when the
   field or a value the condition reads is absent (in C ``1``, ``0`` or
   ``XTCE_PK_ABSENT``). The value decodes and encodes all the same; the
   condition says only whether it means anything.

   What a condition that doesn't hold does to the field's alarm, and to
   what else reads the field, XTCE doesn't say
   (`reading-undefined-119`_): by default a condition on a parameter
   that feeds its own alarm, an algorithm, another parameter's alarm
   context or validity condition, or a context calibrator's match is
   refused as unsupported. Under ``--resolve-open
   validity-effect:no-alarm`` a field whose condition doesn't hold has
   no alarm level, in ``alarms()`` and ``monitor()`` alike, and the
   monitor neither counts nor records that sample: it doesn't raise or
   clear an alarm that needs ``minViolations`` or ``minConformance``
   samples in a row, and a change range looks back past it; under
   ``validity-effect:mark-only`` its alarm is evaluated and counted as
   usual. Under both, the rest of the packet uses the value as usual: an
   algorithm with an invalid input is computed, and an alarm context or
   another validity condition that reads an invalid value compares it as
   usual. Under ``validity-effect:withhold`` the value has no alarm level
   either, and is absent to the algorithms, alarm contexts and other
   validity conditions that read it: a context that reads it doesn't
   match, and another field's condition that reads it can't be told
   (none). What an algorithm given it does ``--resolve-open
   withheld-input`` says: by default such an algorithm is refused;
   under ``withheld-input:absent`` it runs without the value, as when the
   packet doesn't hold it, and under ``withheld-input:skip`` it doesn't
   run, and its output has no value. ``validity-effect:withhold-calibration``
   withholds the value from context calibrators' matches too, so a value
   calibrated in its context takes the next calibrator, or its default.
   No reading withholds it from what shapes decoding, such as an
   ``IncludeCondition``. When the condition can't be told, for an absent
   value it reads, the value is used as usual.

   The demo's ``AlTemp`` is valid only when ``AlOpt``, which may be
   absent, is over 6, and ``TrSticky`` only when ``TrPct`` is over 1; the
   test tools print ``... | validity: al_temp=invalid`` after the alarms.

   These conditions are unsupported, as an alarm context that a packet
   can't evaluate is:

   * one that reads a value the packet doesn't hold or computes from its
     data (a checksum field is read as received, as for alarms);
   * one on a parameter that the packet only fixes, by the
     ``RestrictionCriteria`` of a container it derives from;
   * one on a parameter inside an aggregate or array of the packet, such
     as an entry of a repeated container, which ``validity()`` doesn't
     list.

   With ``--skip-unsupported`` the condition alone is dropped, with a
   warning, and the value has no validity; the packet keeps the rest,
   and its generated documentation says why. An issue in a condition,
   one that names a parameter that doesn't exist or compares a value
   with what it can't be, always fails the run, as it does in an alarm.

Algorithms
   An ``AlgorithmSet``'s ``MathAlgorithm``, a postfix expression like a
   ``MathOperationCalibrator``'s (see Calibrators) that computes its
   ``outputParameterRef``. A packet evaluates it when it triggers it,
   by holding a value of a parameter of an ``OnParameterUpdateTrigger``
   or being, or deriving from, the container of an
   ``OnContainerUpdateTrigger``, and holds every input. What counts as an
   update, and whether a derived container triggers it, are read as
   `reading-ambiguous-104`_ and `reading-ambiguous-105`_ say; a
   ``CustomAlgorithm`` without a ``TriggerSet`` as
   `reading-undefined-127`_ says; and algorithms whose outputs trigger
   each other as `reading-undefined-130`_ says.
   ``algorithms()`` lists each output, by the output parameter's name, as
   a double, or none when an input is absent. An output of other than a
   float type is refused unless ``--resolve-open algorithm-output`` says
   what it is (see `reading-undefined-48`_); under
   ``algorithm-output:typed`` an integer, enumerated or boolean output is
   a value of its type, and one its type doesn't hold fails alone, as
   ``OutOfRange`` or ``InvalidValue``: in Rust a ``pk::Derived``; in C an
   ``xtce_pk_output`` whose ``form`` says which of ``value``,
   ``integer`` and ``label`` holds it, and whose ``error`` says why it
   failed; in Python an ``int``, a label, a ``bool``, or the
   ``PacketError``, returned, not raised. An output whose parameter's raw
   and engineering values differ, as a calibrated one's do, is refused
   unless ``--resolve-open algorithm-output-value`` says which the double
   is (see `reading-undefined-100`_); under
   ``algorithm-output-value:raw`` its type's calibrator makes it the
   output's value, and one the calibrator gives none for fails alone, as
   ``Calibration``. The demo's ``Derive``
   packet triggers ``SpeedToKph`` by ``DrSpeed`` and ``Ratio`` by its
   container (``Ratio``'s ``DrB`` may be absent), and the test tools
   print the outputs: ``... | derived: dr_speed_kph=36.0, dr_ratio=1.5``,
   or, where ``DrB`` is 0, ``dr_ratio=error(Undefined)`` (see
   `reading-undefined-47`_).

   A trigger or output that names no parameter or container is an
   issue, as XTCE allows "no dangling name references", and so are a
   ``ValueOperand`` that isn't a number, an operator without enough
   operands, a ``MathOperation`` that leaves no value, and an algorithm
   with no outputs: each always fails the run (one that leaves more than
   one value is read as `reading-undefined-131`_ says; see
   `Issues in the documents`_). Its inputs are taken as a
   ``MathOperationCalibrator``'s operands are (see Calibrators).

   An algorithm a packet triggers but can't evaluate is unsupported: one
   whose inputs the packet doesn't hold, or computes, or that uses
   ``ThisParameterOperand``, the output's own earlier value. With
   ``--skip-unsupported`` that packet leaves it out, with a warning,
   and its generated documentation says why. Evaluating algorithms
   across packets, on a ``OnPeriodicRateTrigger``, or at a
   ``triggerRate``, is a processor's work, not a codec's. A
   ``CustomAlgorithm`` is evaluated the same way, by its hook (see
   Custom algorithms).

Transform algorithms
   A ``FromBinaryTransformAlgorithm`` and ``ToBinaryTransformAlgorithm``
   change bits on the wire into others, as compression or encryption
   does, by the application's functions (transform hooks, below):
   decoding gives the bytes on the wire to the first and reads what it
   makes of them, and encoding gives what it writes to the second. A
   document may give only one; the other way then fails with
   ``NotInvertible``, as Yamcs's PUS documents' time types, which only
   decode in telemetry and only encode in commands, do.

   On a binary type's ``BinaryDataEncoding``, the value is what the
   transform makes of its bytes, of any size up to the maximum field
   size. On an absolute or relative time type's, it is the time the
   transform makes of them, in seconds, as a double like any other
   time. Its ``SizeInBits`` is its size on the wire, and the decoding
   transform must take all of those bytes; a ``SizeInBits`` of ``-1`` is
   refused, as for other binary data, unless ``--resolve-open
   negative-size:rest-of-packet`` offers the transform the rest of the packet,
   of which it takes what it says it takes. The size may come from another
   value, as the demo's ``XorVar``'s comes from ``XorLen``: that value
   stays a field the application sets when encoding, since the length
   of the data before the transform says nothing of its length on the
   wire. Transformed values may be optional, repeated, array elements
   or aggregate members.

   On a container's ``BinaryEncoding``, its own entries (not a base
   container's) are read from what the transform makes of its bytes,
   and its ``SizeInBits`` is their size on the wire, in whole bytes; an
   included container needs one, while a packet's own container without
   one takes the rest of the packet. A size that isn't whole bytes, and
   an included container without one, are refused, as XTCE doesn't say
   how a transform takes such data (`reading-undefined-30`_). An included container's may come from
   a value read before it, as the demo's ``ZipWire`` gives the bytes on
   the wire of its ``ZipVarBox``; as for binary data, that value is a
   field the application sets, and a size that isn't whole bytes fails
   with ``BadSize``. ``ZipVarBox`` is marked ``abstract="true"``, as it
   is only ever included: a container is otherwise also compiled as a
   packet of its own, whose size can't come from another value. A
   transformed container may have an
   ``IncludeCondition``, as the demo's ``OptZip`` does, and may be
   repeated, as in its ``ZipRepeat``: each copy is then transformed on
   its own, and is its ``SizeInBits`` on the wire. That size may come
   from a value read before the copies, which gives every copy the same
   size, as the demo's ``ZipBits`` gives the bits of each ``ZipBitBox``
   in ``ZipBitRepeat``; as for a container included once, that value
   is a field the application sets, and a size that isn't whole bytes
   fails with ``BadSize``. A size from a value of the copy itself, such
   as a base container's entry before its transformed entries, is
   refused as unsupported: XTCE doesn't say which copy's value sizes
   which copy's bytes on the wire, nor how a value inside a container
   gives that container's own size. Its ``ErrorDetectCorrect`` checks
   then cover each copy's entries
   before the transform, under ``--resolve-open repeated-check:each-copy``
   (see Error detection). A base container of a repeated one may have
   transform algorithms too: as in a packet, they transform the base's
   own entries, in each copy, and so in a container included once, as
   ``FlipBase``'s do in the assigned demo's ``HoldFlip``. It may also be included
   in a repeated container, as ``ZipCopy`` is in each copy of the demo's
   ``ZipLabeled``: the copy's field for it (``zip_copy``) holds its
   entries, and it is transformed in each copy. There it may have an
   ``IncludeCondition`` too, as ``ZipCopy`` has in each copy of the
   demo's ``ZipGated``: the copy's field for it is then absent (Rust's
   ``None``, Python's ``None``, C's ``has_zip_copy`` false) in a copy
   where the condition doesn't hold, and encoding fails with
   ``Missing`` if it is absent where the condition holds.

   A transformed container's entries are its bytes before the transform,
   and what refers to the container refers to those. Its own
   ``ErrorDetectCorrect`` checks, and those of the containers it
   includes, cover them: decoding checks them once its entries are read,
   and encoding computes them before the transform, as in the demo's
   ``ZipSummed``. An entry located from its end is located from their
   end, which decoding knows from what the transform gives, as for an
   entry at the end of a packet; it must be the container's last, as in
   ``ZipTailed``. Length fields in it, such as ``ZipLen`` in the demo's
   ``ZipLengthed`` and ``ZipBoxLen`` in ``ZipLenBox``, are ordinary
   fields, which the application sets. A check from outside the container whose
   field is inside it may cover bytes before the container on the wire,
   which encoding checks before the transform: a check that runs up to
   its field runs up to the container, as ``ZipGuardSum``'s does in the
   demo's ``ZipGuarded``, and one located from the end must leave out at
   least the container, which must be last and of a fixed size, as in
   ``ZipTrailed``. Those bytes can't hold another check's field, which
   encoding fills in later. Or it may cover bytes
   after the container, when its ``bitsFromReference`` passes what comes
   before the container, which must be of a fixed size, and the
   container, which must have a fixed size on the wire and be the only
   transformed data the field is in, as in ``ZipAfter``. Encoding keeps
   the container's bytes before the transform, and once the packet is
   written, puts the check's value in them and transforms them again in
   place, before the packet's other checks; the bytes the check covers
   can't hold another check's field, and no check computed before it may
   cover the container. A check whose bits may run into the container is
   refused, as XTCE doesn't say whether it covers the container's bytes
   before or after the transform (`reading-undefined-74`_), and so is
   one whose bits may start after a container whose size on the wire
   varies (`reading-undefined-32`_).

   Either way the transformed data must start on a byte boundary, or it
   is refused (`reading-undefined-30`_), and a
   transform that makes more than fits fails with ``TooLong``, one that
   can't (a function giving nothing) with ``InvalidValue``, and one that
   takes or makes other than the size on the wire with ``BadSize``.

   A Rust or C transform puts what it makes in the room it is given and
   returns its size; when that doesn't fit, it writes nothing and returns
   the size it needs, and when it can't, it returns ``None`` or
   ``XTCE_PK_NO_TRANSFORM``. A decoding transform also says how many of
   the bytes it was given it took. Encoding transforms in the output
   buffer, after what it writes, so ``MAX_BYTES`` counts that room: for
   a packet's own transformed container that takes the rest of the
   packet, the maximum field size. The demo's ``ZipBlock`` doubles every
   byte of its entries on the wire, its ``XorBlock`` has a ``XorBlob``
   masked by XOR, and its ``StuffBlock`` has four bytes framing up to
   three by their length, a time in milliseconds and a delay in a
   two-byte varint, with entries after each.

Custom algorithms
   A ``CustomAlgorithm`` names code that the document doesn't hold, so
   the application supplies each one as a function, a *hook*, named in
   snake case from the algorithm's name (``IsEven`` gives ``is_even``):

   * a criterion (a ``CustomAlgorithm`` in a ``RestrictionCriteria``,
     ``IncludeCondition``, ``ContextMatch`` or other match criteria):
     whether it holds for its inputs;
   * a ``CustomAlgorithm`` of an ``AlgorithmSet``: its outputs, which
     ``algorithms()`` gives as it gives a ``MathAlgorithm``'s;
   * a ``CustomAlarm``: the alarm level, 0 (normal) to 5 (severe),
     raised to at least that;
   * a ``Checksum`` named ``custom``, by its ``InputAlgorithm``: the
     value of the bits it covers;
   * a ``FromBinaryTransformAlgorithm``: how many of the bytes given it
     takes and the bytes, or for a time type the seconds, it makes of
     them; a ``ToBinaryTransformAlgorithm``: the bytes it makes of the
     bytes, or the seconds, given (see Transform algorithms).

   Algorithms of one name are one algorithm, with one hook, however many
   places define them (see `ambiguous 15`_, `ambiguous 16`_ and
   `ambiguous 17`_ under `Where XTCE is undefined, incomplete, ambiguous or
   contradictory`_).

   A criterion's, a ``CustomAlgorithm``'s and a ``CustomAlarm``'s hook is
   given its inputs as the packet holds them, each named in snake case
   from its ``inputName`` (or its parameter's name; two inputs of one
   name are refused, see `Issues in the documents`_): an integer, a
   float, an enumeration's value, a boolean, a string, binary data, an
   array's elements or an aggregate, the raw value where the input asks
   for it, and each ``Constant`` as its text. An input that may be
   absent (one with an ``IncludeCondition``, or a ``CustomAlarm``'s own
   value, see Alarms) says so. There is no limit on how many inputs an
   algorithm has. The generated code has a place for each hook:

   .. list-table:: The algorithm hooks
      :header-rows: 1
      :widths: auto

      * - Hook
        - Rust (``hooks::IS_EVEN.set(f)``)
        - C/C++ (``P_hook_is_even = f``)
        - Python (``HOOKS["is_even"] = f``)
      * - criterion
        - ``fn(&IsEvenInputs) -> bool``
        - ``bool f(const P_is_even_inputs*)``
        - ``f(**inputs) -> bool``
      * - algorithm
        - ``fn(&IsEvenInputs, &mut [f64]) -> bool``
        - ``bool f(const P_is_even_inputs*, double* out)``
        - ``f(**inputs) -> outputs or None``
      * - alarm
        - ``fn(&IsEvenInputs) -> u8``
        - ``int f(const P_is_even_inputs*)``
        - ``f(**inputs) -> int``
      * - checksum
        - ``fn(&[u8], usize, usize) -> u64``
        - ``uint64_t f(const uint8_t*, size_t, size_t)``
        - ``f(data, start, end) -> int``
      * - from binary
        - ``fn(&[u8], &mut [u8]) -> Option<(usize, usize)>``, how many
          it took and made
        - ``size_t f(const uint8_t* in, size_t n, size_t* consumed,
          uint8_t* out, size_t cap)``
        - ``f(data) -> (taken, bytes) or None``
      * - to binary
        - ``fn(&[u8], &mut [u8]) -> Option<usize>``
        - ``size_t f(const uint8_t* in, size_t n, uint8_t* out, size_t
          cap)``
        - ``f(data) -> bytes or None``
      * - time from binary
        - ``fn(&[u8]) -> Option<(usize, f64)>``, how many it took and
          the seconds
        - ``bool f(const uint8_t* in, size_t n, size_t* consumed,
          double* s)``
        - ``f(data) -> (taken, seconds) or None``
      * - time to binary
        - ``fn(f64, &mut [u8]) -> Option<usize>``
        - ``size_t f(double s, uint8_t* out, size_t cap)``
        - ``f(seconds) -> bytes or None``

   A checksum hook gets the packet's bytes and the range of bits, from
   ``start`` to ``end``; an algorithm hook returns false (or None) when it
   has no outputs. Each algorithm's inputs have a type of their own
   (``IsEvenInputs`` in Rust, ``P_is_even_inputs`` in C), with a field
   for each input: in Rust an ``Option`` for one that may be absent, and
   a borrowed ``&str``, ``&[u8]``, slice or aggregate for text, binary
   data, an array or an aggregate; in C a ``has_x`` beside an ``x`` that
   may be absent, and a pointer with ``x_len`` for text, binary data or
   an array. In Python each input is a keyword argument, ``None`` when
   absent. In C the hooks are variables that one file defines: define
   ``P_HOOKS`` (``DEMO_HOOKS`` for a prefix ``demo_``) before it includes
   the generated header. Decoding or encoding a packet whose criteria or
   checksums need a hook that isn't set fails with ``NoAlgorithm``;
   ``alarms()`` and ``algorithms()`` count a missing hook as raising
   nothing and giving no outputs. The demo's ``Hooked`` packet uses one
   of each, and the test tools supply them. The algorithms' text and
   ``ExternalAlgorithmSet`` only document them.

   A checksum's or transform's hook whose algorithm's ``InputSet`` has
   inputs is given them too, as a criterion's is, before what the table
   gives it; one whose algorithm has none keeps the signature the table
   gives. In Rust the inputs struct comes first, ``fn(&KeySumInputs,
   &[u8], usize, usize) -> u64``, and in C the inputs struct's pointer,
   ``uint64_t f(const P_key_sum_inputs*, const uint8_t*, size_t,
   size_t)``, the hook's type being ``P_key_sum_fn``; in Python the
   inputs are keyword arguments after the others, ``f(data, start, end,
   key=..., bias=...)``. An input is the value decoded, or when
   encoding the value given, by the time the hook runs:

   * a type's transform runs as its value is decoded or encoded, so its
     inputs are values decoded before that value, or arguments sent
     before that argument;
   * a container's transform runs as its bytes are, so its inputs are
     values decoded before the container;
   * a checksum's hook runs once the packet is decoded, or when encoding
     once it is written, so its inputs may be any of the packet's values;
     a checksum field, which encoding computes only after, is an issue
     (`undefined 88`_).

   Each ``Constant`` is its text. An input decoded after the hook runs is
   refused (`undefined 85`_), and so is one there is otherwise no value
   of when the hook runs, as are the other cases that Inputs of
   checksums and transforms, under `Limitations`_, lists: XTCE
   (6.1.2.6.3, XTCE 1.3 p. 11) says only that an ``InputAlgorithm``'s
   inputs are "named Parameter Instances or constants", and neither it
   nor the Green Book (3.4.3.5, pp. 3-13 to 3-15; 4.3.2.2.5.8.2, p. 4-37;
   4.3.2.4.5.3.3, p. 4-90) says when they are read. In the assigned demo
   (``tests/mission/demo-assigned.xtce``), ``Keyed``'s ``Unkey`` and
   ``Key`` XOR ``KeyB`` and the container ``KeyBox`` with the key
   ``KeyK``, ``Unclock`` and ``Clock`` are a time's, given ``KeyK`` and
   a ``Constant``, and ``KeySum`` is its checksum's; ``SetSealed``'s
   ``Unseal`` and ``Seal`` are given its argument ``SealKey``.

Streams
   A ``StreamSet``'s ``FixedFrameStream`` and ``VariableFrameStream``
   become stream types (``DownlinkStream`` for a stream ``Downlink``)
   that find frames in a stream of bytes: ``push`` takes the next bytes,
   in pieces of any size, and gives each frame they complete, as bytes
   (padded with zeros to whole bytes), to decode as the stream's
   ``ContainerRef`` (``CONTAINER``), or as one of the containers of its
   ``ServiceRef``'s service (``CONTAINER`` then names the service). In
   Rust ``push(&data, |frame| ...)``; in C ``P_DownlinkStream_init(&s)``
   then ``P_DownlinkStream_push(&s, data, len, fn, ctx)``; in Python
   ``s.push(data)`` returns the frames. Neither allocates.

   Both read the bits most significant first, invert them when
   ``inverted`` says to, and decode the ``pcmType``: ``NRZL`` (the
   level is the bit), ``NRZM`` (a one is a change of level), ``NRZS``
   (a zero is), or a bi-phase code, in which each bit is two half bits:
   ``BiPhaseL`` (Manchester: a one is high then low, a zero low then
   high), ``BiPhaseM`` (every bit starts with a change of level, and a
   one has another in mid bit) or ``BiPhaseS`` (a zero has). A bi-phase
   stream must start on the first half of a bit.

   A fixed stream finds its frames by the ``SyncPattern``
   (``patternLengthInBits`` of ``pattern``, and of ``mask`` when given,
   both truncated from the left; bits of the pattern that a shorter mask
   doesn't reach are compared), at ``bitLocationFromStartOfContainer``
   in each ``frameLengthInBits`` frame, with up to
   ``maxBitErrorsInSyncPattern`` bits wrong. The pattern may have any
   length. It works as the schema
   says: in Search it looks for the pattern at every bit; in Verify it
   needs ``verifyToLockGoodFrames`` frames in a row whose patterns are
   one frame apart, give or take ``syncApertureInBits`` (the nearest
   first, and always after the frame before), and then locks;
   in Lock it gives each frame whose pattern it found, and a missed
   pattern sends it to Check, where ``checkToLockGoodFrames`` good
   patterns in a row lock it again (the missed frame isn't given) and a
   missed one sends it back to Search. That is read so only under
   ``--resolve-open sync-check:consecutive``, which also counts the
   pattern Search found toward Verify's frames, and sends a miss in
   Verify back to Search, for a ``checkToLockGoodFrames`` above 1 or a
   ``verifyToLockGoodFrames`` above 0 (see `reading-ambiguous-10`_).
   With ``AutoInvert``, under ``--resolve-open
   auto-invert-count:bits-searched`` searching ``badFramesToAutoInvert``
   frames' worth of bits in vain inverts the bits, and under
   ``auto-invert-count:failed-verify`` that many failed attempts to verify
   a pattern found do, counted since the stream last locked or was
   inverted; under ``auto-invert-lock-loss:revert`` losing the lock then
   undoes the inversion, and under ``keep`` it doesn't (see
   `reading-ambiguous-114`_). The demo's ``Downlink`` has 128-bit
   frames led by the CCSDS sync marker; ``Deep`` has Bi-phase-L frames led by an 80-bit pattern
   with a byte masked out, and ``Beacon`` inverted Bi-phase-S frames led
   by a 72-bit one, which may slip up to 100 bits. A frame is given once
   the bits that could hold the next pattern have come.

   Between pushes, a fixed stream's synchronizer tells where it stands:
   its state (Search, Verify, Lock or Check, as the schema's
   ``SyncStrategyType`` names them), how many good patterns in a row
   Verify or Check has found so far, whether ``AutoInvert`` has
   inverted the stream, and how many times it has entered each state
   since it was made (starting in Search isn't counted), so that an
   application that looks only now and then can tell what changed
   between looks, such as a lock lost and found again. In Rust
   ``status()`` gives a ``SyncStatus``; in C
   ``xtce_pk_frame_sync_status(&s.sync)`` gives an
   ``xtce_pk_sync_status``, whose ``state`` is ``XTCE_PK_SEARCH`` to
   ``XTCE_PK_CHECK`` and whose ``entered`` they index; in Python
   ``s.status()`` gives a ``SyncStatus`` whose ``state`` is the state's
   name and whose ``entered`` counts Search, Verify, Lock and Check in
   that order. A stream holds the stream its input comes from:
   ``feeder()`` in Rust, ``feeder`` in Python and the ``feeder`` member
   in C. The run-time codec's streams tell the same:
   ``Deframer::sync_status(depth)`` in Rust, ``xtce_dyn_deframer_status``
   in C, ``Deframer::status`` in C++ and ``Deframer.status(depth)`` in
   Python, where ``depth`` 0 is the stream itself, 1 the stream its input
   comes from, and so on. None of them allocates, but for the object
   Python returns. A variable stream or a ``CustomStream`` has no sync
   states, and tells none.

   A variable stream's frames lie between flags of ``flagSizeInBits``
   ones (or zeros), with a bit of the other kind on either side, as
   HDLC's are with six ones: the bit of the other kind stuffed after
   ``flagSizeInBits - 1`` in a row in a frame is removed, and more in a
   row abort the frame, as does a frame larger than the container's
   largest packet; frames are found again from the next flag. A
   variable stream has no sync states, so its ``SyncStrategy``'s other
   settings don't apply. The demo's ``Uplink`` carries CCSDS packets
   between flags, NRZ-M coded, and ``Relay`` Bi-phase-M coded. A flag of
   fewer than 2 bits is refused (`reading-undefined-29`_).

   A ``CustomStream`` is processing XTCE leaves to the application, such
   as descrambling or decompression: its type gives the bytes that the
   application's function for its ``DecodingAlgorithm`` decodes from its
   input. They feed the stream its ``decodedStreamRef`` names, and its
   input is what its ``encodedStreamRef`` stream gives, unless that is
   the custom stream itself. A frame stream's ``StreamRef`` names the
   stream whose output is its input: another stream's frames, or a custom
   stream's decoded bytes. Each stream type takes the raw stream's bytes,
   and holds the types of the streams that feed it, so the application
   pushes bytes into the last stream of a chain. Streams only find
   frames, so an ``EncodingAlgorithm`` is not used. Streams that feed
   one another in a loop, a custom stream that decodes into a stream
   that feeds it among them, are an error that names each stream of the
   loop in order, such as ``/Sat/C <- /Sat/T <- /Sat/C``; a stream that
   a custom stream decodes into and another stream feeds is refused as
   unsupported, in whatever order they are written (see `Known
   limitations`_, which says how to work around it).

   An ``InvertAlgorithm`` under ``AutoInvert`` replaces the complement of
   each bit once the stream is inverted: the application's function gives
   each bit instead.

   A stream type whose chain needs functions takes them when it is made,
   named for their streams (``scrambled_decode``, ``clear_invert``):

   .. list-table:: A stream type's functions
      :header-rows: 1
      :widths: auto

      * - Language
        - Decoding function
        - Inverting function
      * - Rust
        - ``fn(&[u8], &mut dyn FnMut(&[u8]))``: gives the decoded bytes
          to the second argument, in pieces of any size
        - ``fn(u8) -> u8``
      * - C/C++
        - ``xtce_pk_stream_decode_fn``, and a context it is called with:
          ``void f(void* ctx, const uint8_t* data, size_t len, void
          (*out)(void* out_ctx, const uint8_t* bytes, size_t n), void*
          out_ctx)``
        - ``uint8_t (*)(uint8_t bit)``
      * - Python
        - a function from ``bytes`` to the decoded ``bytes``
        - a function from a bit to a bit

   A ``DecodingAlgorithm`` or ``InvertAlgorithm`` whose ``InputSet`` has
   ``Constant`` inputs is given them, each as its text, before its
   other arguments: in Rust ``fn(&VeiledDecodeInputs, &[u8], &mut dyn
   FnMut(&[u8]))`` and ``fn(&UnveiledInvertInputs, u8) -> u8``, the
   stream type's ``DECODE_INPUTS`` and ``INVERT_INPUTS`` holding them;
   in C ``P_veiled_decode_fn``, ``void f(const P_veiled_decode_inputs*,
   void* ctx, ...)``, and ``P_unveiled_invert_fn``, ``uint8_t f(const
   P_unveiled_invert_inputs*, uint8_t bit)``; in Python as keyword
   arguments after the others. A stream's algorithm given a parameter's
   value is refused, as it has none yet when the algorithm runs
   (`undefined 85`_).

   The demo's ``Scrambled`` stream XORs each byte with 0x55; its
   ``Descramble`` gives the ``Clear`` stream, whose frames carry the
   ``Nested`` stream's HDLC frames. ``Veiled`` XORs each byte with its
   ``Unveil``'s ``Constant`` mask, 0x0F, giving ``Unveiled``, whose
   ``Turn`` inverts a bit by its ``Constant`` ones.

   ``tests/stream_check.sh`` checks that every runtime finds the same
   frames, in ``tests/mission/streams.txt`` and in random streams with
   slips, bit errors, inversions and aborts.

Messages
   A ``MessageSet``'s ``Message`` picks out its container by its
   ``MatchCriteria``. It is generated as a packet derived from that
   container with no entries of its own, so decoding the container's kind
   gives the message when its criteria hold, and ``==`` comparisons fix
   their values when encoding. The demo's ``PulseStart`` and
   ``PulseStop`` are ``Pulse`` packets of two kinds. A message whose
   container has a ``BaseContainer`` is refused by default where its
   base lays out values or has criteria (see `reading-contradictory-60`_).

Instances
   A ``ParameterInstanceRef`` (in a criterion, a size, a location or a
   calibrator) names the value of a parameter decoded last before it, its
   ``instance`` 0. A negative ``instance`` looks further back, in the same
   packet: -1 is the value decoded before the latest under
   ``--resolve-open instance-past:from-latest``, or the value before
   instance 0 under ``from-instance-zero``; by default a negative
   ``instance`` is refused where the two differ (`undefined 90`_). An
   ``instance`` further back than the packet's layout holds the value
   before the reference, or a positive ``instance`` (a value yet to
   come), is not supported, since that value would come from another
   packet; the document is refused as it is read, as its entries set
   the most values a packet can hold before the reference. Instance 0 is the last
   value decoded, as the Element Description says (3.4.4: "An instance of
   zero means the last decommutated value"); ``--resolve-open
   instance-zero:first-in-packet`` makes it the first in the packet, as the
   schema says ("the first value in a container"; `contradictory 28`_). The
   demo's ``History``
   holds ``HistVal`` twice, and the first decides whether ``HistPrev`` is
   there and gives ``HistData``'s size.

Initial values
   An ``initialValue`` is the value a field starts with: the default of
   the generated struct's or class's field in Rust, C (its ``_init``),
   C++ and Python, and the value a run-time codec ``Store`` starts with, so
   ``get`` gives it before anything is set or unpacked and ``pack``
   sends it for a value never set. As XTCE says, a parameter's,
   argument's or aggregate member's own ``initialValue`` takes
   precedence over its type's. It is read in the forms of comparison
   values (see Criteria), and refused, as they are, when it isn't a
   valid value of its type. A string's may have C's simple escapes
   (``\n``, ``\t``, ``\"``, ``\\`` and the others of one letter, and
   ``\0``), as XTCE says; other escapes are unsupported, unless
   ``--resolve-open string-escapes:full-escapes`` reads them (see `undefined
   23`_), and the string must fit its field. Binary data is fitted to its fixed
   size: as the binary types' annotation says, "extra bits are truncated
   from the MSB (leftmost)". A value shorter than its field is refused,
   as XTCE doesn't say what fills it out, unless ``--resolve-open
   initial-binary-short:pad`` pads it with zeros at the front
   (`incomplete 2`_).

   A value the application sets replaces the ``initialValue``. What a
   packet gives a parameter with one that it leaves out, and which a
   derived meta-command sends where its ``ArgumentAssignment`` gives
   another value than its base's argument's ``initialValue``, are open in
   XTCE, and refused by default (``--resolve-open absent-initial`` and
   ``assignment-initial``, see `reading-undefined-37`_).

   An array's or an aggregate's ``initialValue`` is JSON, as XTCE 1.3
   gives it, such as ``[1, 2, 3]`` or ``{"First": 1, "Second": 7}``,
   read strictly as RFC 8259 defines it (see `undefined 53`_): a number
   for an integer, which may have no fraction or exponent, or a float;
   ``true`` or ``false`` for a boolean; and a string for a string (with
   JSON's escapes, not C's), for an enumeration's label, for binary
   data's hexadecimal digits and for a time in XTCE's form. An array's
   gives each of its elements; one of several dimensions is refused
   unless ``--resolve-open json-dimensions:nested`` reads it as arrays
   inside arrays (`ambiguous 18`_). Forms Yamcs reads besides, such as a
   boolean written ``"True"``, are refused unless ``--match-implementation
   json-initial:yamcs`` reads them (see `reading-undefined-53`_). An aggregate's may leave members out,
   which then start with their own; a name the aggregate hasn't, or one
   given twice, is refused. A ``Member``'s own ``initialValue`` takes
   precedence over its aggregate type's JSON, and a parameter's or
   argument's own over both, for the members it gives. An array type's
   ``initialValue`` makes its element type's ignored; without one, each
   element of a run-time codec ``Store``'s array starts with its element
   type's, and an element whose type has none starts unset, which
   ``pack`` refuses with ``Unset``. A generated struct's or class's array of a fixed
   size likewise starts with every element its element type's, where
   its elements have starting values (their type's ``initialValue``, or
   a member's of an aggregate); where they have none, it starts empty,
   so that encoding it before the program fills it fails with
   ``BadSize`` rather than sending zeros. An array whose size varies
   starts empty unless it has an ``initialValue``.

   An ``initialValue`` of binary data whose size another value gives,
   or of an array whose count another value gives, is refused by
   default, as XTCE doesn't say what size to fit it to (`incomplete 1`_,
   `undefined 62`_). ``--resolve-open initial-binary-size:current`` and
   ``initial-array-count:current`` fit it to the value that other value
   has when the initial values are set, its own ``initialValue``:
   binary data keeps its last bytes, and an array its first elements or
   is filled out with its element type's ``initialValue``. Where
   encoding computes that other value from the data's length, the
   ``initialValue`` is kept whole instead (see `reading-incomplete-1`_
   and `reading-undefined-62`_).

   An entry with a ``RepeatEntry`` whose parameter or argument has an
   ``initialValue`` is refused by default, as XTCE doesn't say what the
   copies start with (`undefined 64`_), as is a repeated
   ``ContainerRefEntry`` whose container holds one; ``--resolve-open
   repeat-initial:each`` starts every copy with it (see
   `reading-undefined-64`_). One whose ``DimensionList`` gives part of
   the array is refused by default, as XTCE doesn't say which elements
   the part starts with (`undefined 66`_); ``--resolve-open
   subset-initial:indices`` starts it with the elements at its indices
   (see `reading-undefined-66`_).

   A field that an ``IncludeCondition`` makes optional still starts
   absent. The demo's ``Preset`` command has an argument of each kind
   with one.

Name references
   Absolute (``/Root/Sub/name``), relative (``Sub/name``, ``../name``),
   and unqualified names. An unqualified name is looked up from the
   current SpaceSystem, then from each enclosing one (``--resolve-open
   name-scope:local`` looks in the current one alone; see `contradictory
   29`_); a relative path names what it points to from the current
   SpaceSystem (``--resolve-open path-scope:upward`` looks for it from
   each enclosing one too; see `undefined 91`_). References may cross
   documents (see `Missions in several documents`_).

   Names must be unique where XTCE 1.3's ``xs:key`` constraints say: two
   parameter types, parameters, algorithms or streams of one name in a
   SpaceSystem, its ``TelemetryMetaData`` and ``CommandMetaData``
   together; two argument types, meta-commands or block meta-commands;
   two services or messages; two containers of its ``ContainerSet`` and
   ``CommandContainerSet`` together, and, as the Element Description
   (3.3.2) adds, any of them and a meta-command's ``CommandContainer``
   (`ambiguous 12`_); or two arguments in one meta-command's
   ``ArgumentList``, are issues (see `Issues in the documents`_), and
   the message names them. The keys leave other pairs apart, so a
   parameter type and an argument type, or a container and a
   meta-command, may share a name. A name must also be one the schema's
   ``NameType`` allows, with no ``.``, ``[``, ``]``, ``:``, ``/`` or white
   space (`contradictory 32`_).

Not supported
   See `Not implemented`_, which lists every construct the parser
   refuses as unsupported and every one it ignores.


Not implemented
---------------

This is every part of XTCE that tcs-xtce doesn't implement. The points
XTCE itself leaves undefined, incomplete, ambiguous or contradictory, and the
reading tcs-xtce gives each, aren't here (see `Where XTCE is undefined,
incomplete, ambiguous or contradictory`_ and `Resolving open issues:
--resolve-open`_); what is here is what tcs-xtce refuses because it has
no reading of it yet. Nor are documents that break XTCE's rules, such as
a duplicated enumeration value or a dangling reference, which are
refused as invalid rather than as unsupported (see `Issues in the
documents`_).

Unless an item says otherwise, the parser refuses a document that uses
one: it reports it as unsupported, naming the construct and where it is,
and writes nothing. With ``--skip-unsupported`` it leaves out the
containers and meta-commands that use it, with a warning, and writes the
rest. The run-time codec (``tcsxtce-parse``, and its C and Python
bridges) reads a mission the same way. Generated Rust, C and Python are
made from one model, so each implements the same parts; the bridges add
no limits of their own.

The items are in two lists: what XTCE defines well, which can be built
as XTCE states it, and what lies where XTCE is undefined, incomplete or
contradictory, which needs a reading first. Each list is ranked by
priority, from three things:

* evidence: whether the 60 public XTCE documents that tcs-xtce is tested
  against (``tests/external``) use the construct where tcs-xtce refuses
  it. A use in a document that loads counts fully; one only in documents
  refused as schema-invalid counts as weak evidence;
* whether it is core: needed to lay out, decode or encode a packet's
  bits (encodings, sizes, locations, containers, calibration, criteria),
  rather than to describe or manage the data;
* cost: small (a day or two), medium (up to a week) or large (a week or
  more, or a change to the algorithm hooks in every language).

High priority is core and either has evidence or is small; medium is
core without evidence, or has evidence without being core; low is the
rest. On the second list, a reading that another implementation already
gives, and documents rely on, raises an item. The ranking says what to
build first; it is not a promise to build anything. What isn't a
codec's work is listed last, not ranked.

Features XTCE defines
~~~~~~~~~~~~~~~~~~~~~

High priority
   None left.

Medium priority
   None left.

Low priority
   None left.

   Integers of more than 128 bits, CRCs of more than 64 and patterns too
   large to compile are refused too; they are limits tcs-xtce sets, not
   parts of XTCE it lacks, and are under `Limitations`_.

Features where XTCE is undefined, incomplete or contradictory
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

High priority
   * .. _planned-undefined-92:

     ``--resolve-open trailing-data``, for `undefined 92`_, a packet
     longer than its container: ``runtime-error`` would make decoding
     fail where the packet goes on after the container ends, and
     ``ignore-trailing`` would ignore the octets after it. It would have
     no ``reject``, as any document can meet a longer packet. Once it is
     built, ``runtime-error`` will be the default, replacing today's
     leniency, and ``ignore-trailing`` selectable: until then, decoding
     ignores those octets, as ``ignore-trailing`` would (see `Known
     limitations`_). Evidence: none; core; cost: small.
   * .. _planned-undefined-93:

     ``--resolve-open check-encode``, for `undefined 93`_, who fills in
     an error check's field when encoding: ``reject`` would refuse to
     encode a container with an error check that names its field,
     ``compute`` would compute the check and write it into the field,
     refusing a value given for it that differs, and ``caller-value``
     would write the value the program gives. Until then, encoding
     computes it, as ``compute`` would (see "Error
     detection" under `Supported XTCE`_): the generated code has no field
     for it, and the run-time codec refuses a value the program sets that
     differs from the one it computes. Evidence: none; core; cost: small.
   * .. _planned-incomplete-7:

     ``--resolve-open restriction-encode``, for `incomplete 7`_,
     encoding a container whose ``RestrictionCriteria``, its own or a
     base's, fixes values: ``reject`` would refuse to encode it,
     ``fill-missing`` would set each fixed value the program doesn't give
     and refuse one given that differs, and ``must-give`` would need every
     fixed value given and refuse one that differs. Until then, encoding
     does as ``fill-missing`` would: the generated code has no field for
     a value a criterion fixes, and writes it as a constant, and the
     run-time codec starts each such value at the one fixed and refuses
     one the program sets that differs. Evidence: none; core; cost:
     small.
   * .. _planned-undefined-138:

     ``--resolve-open rate-in-stream-basis``, for `undefined 138`_, what
     a ``perContainerUpdate`` rate in a container's
     ``DefaultRateInStream`` or ``RateInStreamSet`` counts the
     container's appearances against: ``reject`` would refuse such a
     rate, ``stream-frame`` would count them per update of the stream's
     frame container, ``any-in-stream`` per container of any kind in the
     stream and ``parent`` per update of the container's parent; a
     missing ``minimumValue`` or ``maximumValue`` would be no bound. It
     waits for a processor that watches containers' rates, which
     tcs-xtce doesn't have: until then a rate in stream is read and
     ignored, of either basis. Evidence: none; core; cost: large, as it
     needs the processor.
   * .. _planned-ambiguous-21:

     ``--resolve-open crc-init``, for `ambiguous 21`_, when a CRC's
     ``InitRemainder`` is applied: ``reject`` would refuse a CRC whose
     ``InitRemainder`` isn't zero, ``direct-register`` would combine each
     data bit with the bit shifted out of the top of the register, and
     ``augmented-register`` would shift the data through the register,
     followed by ``width`` zero bits. Until then, every CRC is computed as
     ``direct-register`` would. Evidence: none; core; cost: small.
   * ``--resolve-open signed-encoding``, for `contradictory 54`_:
     ``reject`` would refuse an integer type where the readings give it
     different values: where its ``signed`` disagrees with its raw
     encoding under the Element Description's rule, such as
     ``signed="false"`` with ``twosComplement``, and a raw value with its
     top bit set can occur, as only there do ``keep-raw`` and ``wrap``
     differ; ``keep-raw`` would take
     ``signed`` as only a hint and the value as the encoding's, so that an
     8-bit ``twosComplement`` ``FF`` is -1; and ``wrap`` would let the
     type's sign govern, reading the raw bits as unsigned for an unsigned
     type and as two's complement for a signed one, so that ``FF`` is 255
     for ``signed="false"``, and an ``unsigned`` encoding's ``FF`` is -1
     for ``signed="true"``. Its default would be ``keep-raw``, with
     ``reject`` and ``wrap`` selectable: an exception, approved by the
     user, to the rule that the most restrictive reading is the default,
     as ``keep-raw`` is the schema's reading and what tcs-xtce does now.
     Until then, an uncalibrated value is the encoding's, as under
     ``keep-raw``, and ``signed`` gives the range of a calibrated one (see
     `reading-contradictory-54`_). Evidence: none; core; cost: small.
   * ``--resolve-open derived-encoding``, beside ``base-type-merge`` for
     `contradictory 9`_, for a data encoding under
     ``base-type-merge:table-rules``: ``reject`` would refuse a derived
     type whose data encoding differs from its base type's, apart from
     its calibrators and transform algorithms, or that gives one where
     its base type has none; and ``keep-base`` would ignore the derived
     type's data encoding but for those, using its base type's, and none
     where its base type has none. Until then, a differing data encoding
     is replaced by the base type's, with a warning, and one where the
     base type has none is refused (see Parameter and argument types under
     `Supported XTCE`_). Evidence: none; core; cost: small.

Medium priority
   * Under ``--resolve-open dynamic-match:first`` and
     ``dynamic-match:overlay``, a repeated ``ContainerRefEntry`` to an
     abstract container that others derive from, and a container
     derived from it with a ``BinaryEncoding`` (its size, checks or
     transform algorithms), are refused as unsupported. Evidence: none;
     core; cost: small.
   * ``--resolve-open forward-condition:history``, a reading of
     `contradictory 79`_ for an ``IncludeCondition`` on a value the packet
     decodes after it: the condition is tested against the parameter's
     value from the last packet that held it, as the Green Book reads an
     instance of zero, "the last decommutated value of the named Parameter
     (Last Recorded Value)" (660.1-G-2, 3.4.4, p. 3-18), and a reference
     no entry of the container answers, which "refers to a conceptual
     received telemetry table" (5.8.3, p. 5-29). It needs a store of each
     parameter's last value across packets, the store a history reading
     of ``instance-past`` would need too. Until then, such an
     ``IncludeCondition`` is refused under every resolution of
     ``forward-condition``. ``history`` would also read a derived
     container's ``RestrictionCriteria`` on its own entries, coming after
     ``decode-then-test`` among their resolutions: the criteria would be
     tested before the derived container's entries are decoded, against
     the value each names from the last packet that held it, as Yamcs
     tests them (see `Issues with other XTCE implementations
     <xtce-implementation-issues.html#yamcs>`__). Evidence: none; core;
     cost: medium.
   * ``--resolve-open inherited-size:own-packet``, a reading of
     `ambiguous 9`_: a concrete base container's ``SizeInBits`` gives its
     own packet alone, padded to it when no derived container matches,
     and each derived container's packet takes the size of its entries.
     It sits uneasily with the Element Description's Table 4-19 (p.
     4-153), under which a derived container without a ``BinaryEncoding``
     "gets parent's content if specified", the base's size; under
     ``own-packet`` it would not. Until then, ``inherited-size:reject``
     refuses such a container and ``shared`` shares the size. Evidence:
     none; core; cost: small.
   * Readings of what a ``NumberFormat`` shows where tcs-xtce has none
     yet (see `Showing values as text: NumberFormat`_): a fraction,
     thousands grouping, or scientific or engineering notation in a
     base other than 10; scientific notation with a
     ``minimumIntegerDigits`` of 0; and engineering notation with a
     ``minimumIntegerDigits`` other than 1, or with a
     ``maximumFractionDigits``, which Java's ``DecimalFormat`` counts
     among the significant digits rather than the fraction's. Until
     each has one, a type whose values reach it is refused as
     unsupported, and a value that reaches it with ``Unformattable``.
     Evidence: one Yamcs test document, ``to-string.xml``, has a
     ``scientific`` notation, a ``Hexadecimal`` base and a fraction;
     not core; cost: small for each.

Low priority
   * ``--resolve-open constraint-sense``, for `contradictory 64`_, which
     way a transmission constraint works: ``reject`` would refuse a
     meta-command that has a ``TransmissionConstraint``,
     ``block-when-true`` would report that the command is held while the
     condition is true, as the specification and the schema say, and
     ``send-when-true`` that it is held until the condition is true, as
     the Element Description says and Yamcs does (see `Issues with other
     XTCE implementations <xtce-implementation-issues.html#yamcs>`__).
     tcs-xtce never acts on a constraint; the name would let it report
     which reading an application should apply. Until then, it reports
     the condition alone
     (see `reading-contradictory-64`_). Evidence: weak (one Yamcs test
     document, refused as schema-invalid, has a constraint); not core;
     cost: small.
   * ``--resolve-open alarm-context-count:count-per-context``, a reading
     of `contradictory 83`_ in which each alarm definition counts only
     the samples it judges, as the Green Book's 4.3.2.3.4 (p. 4-53) gives
     each context alarm a state of its own. With it comes ``--resolve-open
     context-run:reject|pause|reset``, default ``reject``, for whether a
     context's run pauses or starts again while another context applies
     (`undefined 89`_). Until then, ``alarm-context-count:reject`` refuses
     an alarm the readings differ on and ``one-count`` keeps one count per
     parameter. Evidence: none; not core; cost: small.
   * ``--resolve-open instance-past:history``, a reading of
     `undefined 90`_ in which a negative ``instance`` is a value of the
     parameter received before, in an earlier packet. It needs each such
     parameter's recent values kept, as many as its most negative
     ``instance`` asks, in room sized when the mission is read. Until
     then, ``instance-past``'s readings, ``from-latest`` and
     ``from-instance-zero``, read it within the packet, and ``reject``
     refuses it where those two differ. Evidence: none; not core; cost:
     medium.
   * ``--resolve-open idle-pattern:fill-gaps``, the schema's reading of
     `contradictory 21`_, in which a container's ``idlePattern`` is
     written into the bits no entry occupies when encoding, and checked
     when decoding under ``unused-bits:must-be-zero``. XTCE doesn't say
     how wide one repeat of the pattern is, which bit of it comes first,
     whether a derived container's bits take its base's pattern, nor where
     the repeats start: at the container's start, or at each gap's. Until
     those are read, ``idle-pattern:reject`` refuses a non-zero pattern
     where there are such bits, and ``whole-container`` leaves them zero.
     Evidence: none; core; cost: small.
   * A ``MetaCommandRef`` that names a ``BlockMetaCommand``, which XTCE
     neither allows nor forbids (`undefined 61`_): refused as
     unsupported, or, with ``--skip-unsupported``, left out with a
     warning. Evidence: none; not core; cost: small.
   * ``--resolve-open check-span:zero-field``, a reading of `undefined
     25`_ in which an error check covers the bits to the container's end
     with its field's own counted as zeros, as the IPv4, UDP and TCP
     checksums do (RFC 791, RFC 768, RFC 793). No XTCE document mentions
     it. Until then, ``check-span:reject`` refuses a check the readings
     differ on, and ``to-field`` and ``exclude-field`` read it as they
     say. Evidence: none; core; cost: small.
   * Under ``--resolve-open xinclude:xml``, the parts of XInclude other
     than ``parse="xml"`` of a whole local file (`incomplete 5`_):
     ``parse="text"``, ``xpointer``, ``xi:fallback``, ``accept`` and
     ``accept-language``, URLs of other than local files, an
     ``xml:base`` in force at an ``xi:include``, and an include in a
     document given as bytes. Each is refused, naming the
     ``xi:include``. Evidence: none (two documents declare the XInclude
     namespace without using it); not core; cost: small to medium.

Not planned
~~~~~~~~~~~

These are parts of XTCE that tcs-xtce doesn't implement, and doesn't
plan to: not gaps in XTCE, but the work of the system that runs the data
or sends the commands -- a processor, a commanding system or a link --
rather than a codec's, and constructs tcs-xtce once read and dropped.
Unless an item says otherwise, a document that uses one is refused as
unsupported, as under `Not implemented`_:

Not a codec's work
   * Algorithms are evaluated within one packet, when it triggers them.
     Evaluating them across packets, on an ``OnPeriodicRateTrigger``,
     or at a ``triggerRate``, is a processor's work, and isn't done.
   * .. _planned-undefined-128:

     A firing beyond a ``triggerRate`` (`undefined 128`_): a codec has
     no clock, and runs a packet's algorithms each time the application
     decodes the packet, whatever its ``triggerRate``. For a processor,
     ``--resolve-open trigger-rate-limit`` would be the choice:
     ``reject`` refusing a ``triggerRate`` other than 0 on a trigger
     that could fire faster, ``drop`` dropping such a firing, and
     ``defer`` running the algorithm once when the interval ends, with
     the inputs as they are then.
   * Readings of open points that need a processor, which
     ``--resolve-open`` refuses as not implemented:
     ``trigger-update:changed-value`` (`reading-ambiguous-104`_),
     ``alarm-reevaluation:any-named`` (`reading-incomplete-17`_), and
     every reading but ``reject`` of the ``no-value-yet`` contexts
     (`reading-undefined-129`_).
   * An algorithm a packet triggers whose inputs it doesn't hold or
     computes itself, or that uses ``ThisParameterOperand``, the
     output's own earlier value; with ``--skip-unsupported`` only that
     packet's algorithm is left out.
   * An algorithm's ``AlgorithmText`` is never run: the application
     supplies the function (see Custom algorithms).
   * An ``InputOutputTriggerAlgorithm``'s ``priority``, and an
     ``InputOutputAlgorithm``'s ``thread`` (on an ``AlgorithmSet``'s
     ``CustomAlgorithm`` and a ``CustomStream``'s
     ``DecodingAlgorithm``), are read and not acted on: in what order
     and on which thread algorithms run is the work of the system
     running them. A ``triggerContainer`` is refused (see
     `reading-ambiguous-106`_).
   * Instances of values in other packets, but for the reading of a
     negative ``instance`` listed under `Not implemented`_, and a size,
     count or calibrator from a ``ParameterInstanceRef`` to a value yet
     to come (a positive ``instance``), or to an instance the packet
     doesn't hold before it.
   * ``ChangeAlarmRanges`` with a ``spanOfInterestInSeconds``.
   * A ``CustomStream``'s ``EncodingAlgorithm`` is not used: streams
     only find frames.
   * A ``CustomStream``'s ``DecodingAlgorithm`` with an ``OutputSet``
     is refused as unsupported: XTCE says its outputs "may be used to set
     decoding quality parameters", which is the work of the system
     processing the data. Leave the ``OutputSet`` out.
   * A sequence entry's ``TimeAssociation`` (on a ``ParameterRefEntry``,
     ``ParameterSegmentRefEntry``, ``ContainerRefEntry``,
     ``ContainerSegmentRefEntry``, ``StreamSegmentEntry``,
     ``IndirectParameterRefEntry`` or ``ArrayParameterRefEntry``) is
     ignored, without a warning: it says which time to tag the entry's
     values with, and time-tagging values is the work of the system
     processing the data. It moves no bits.
   * A ``NextContainer`` in a ``CommandContainer``'s
     ``RestrictionCriteria``, which names the container that must follow
     the command in what is sent (`contradictory 18`_): the order of the
     packets sent is a commanding system's work.
   * The run-time codec doesn't run a packet that uses a context
     calibrator whose context isn't in the packet; decoding or encoding
     one fails with ``Unsupported``, and the mission's
     ``unsupported()`` lists each such packet in advance.

Dropped extensions
   ``AncillaryData`` whose name starts ``tcs-xtce.`` (see Ancillary
   data), a string size from ``_yamcs_ignore`` where no parameter has
   that name, and a parameter reference such as ``Hdr/Version`` that
   names an aggregate's member after a ``/``: Yamcs extensions (see
   `Extensions to XTCE in other implementations
   <xtce-extensions.html>`__). Evidence: two Yamcs test documents use
   ``_yamcs_ignore``.

Ignored, without a warning
   What describes data rather than lays it out, which a codec has no
   use for: ``ParameterProperties`` (``dataSource``, ``readOnly``,
   ``persistence``, ``SystemName``, ``PhysicalAddressSet``,
   ``TimeAssociation``; its ``ValidityCondition`` is supported, see
   Validity conditions),
   ``DefaultRateInStream``,
   ``LongDescription`` and ``shortDescription``, a ``Header``, an
   integer or float encoding's ``changeThreshold`` (see
   `reading-contradictory-53`_), and
   ``AncillaryData`` other than tcs-xtce's own (see Ancillary data). A
   container's ``idlePattern`` is ignored too under ``--resolve-open
   idle-pattern:whole-container``, as unallocated bits are zero (see
   `contradictory 21`_); so are an ``OutputParameterRef``'s
   ``outputName``, as an algorithm's outputs are named by their
   parameters, and a ``PCMStream``'s ``bitRateInBPS``, as streams only
   find frames. A string type's ``characterWidth`` is ignored too: the
   schema calls it a hint about the size of the value to use internally,
   and the encoding gives the sizes in the packet. A float type's
   ``sizeInBits``, which the schema calls a hint too, is read as
   `reading-ambiguous-25`_ says: by default a written one narrower than
   what the type may have to hold is refused, and otherwise it changes
   nothing unless ``--resolve-open float-type-size:type-size`` is given
   (see Floats under Limitations: engineering values are 64-bit
   doubles).

   So is what names, groups or describes items without changing a bit
   of a packet:

   * a container's ``RateInStreamSet``, as its ``DefaultRateInStream``
     is;
   * a type's ``UnitSet`` and its ``Unit`` elements, which describe the
     units of the value. They are not a time encoding's ``units``, which
     are used;
   * a ``MetaCommand``'s ``SystemName``;
   * a ``SpaceSystem``'s ``systemType``, ``assetType``,
     ``operationalStatus`` and ``xml:base`` (which matters only to a
     relative address, such as an ``AncillaryData``'s ``href``, which is
     ignored too);
   * a ``SpaceSystem``'s ``AliasSet``, but for a reference path that
     uses one of its aliases as a step, which is refused (see
     `undefined 70`_);
   * the optional ``name`` of the elements that nothing refers to by
     name: ``DefaultAlarm`` and ``ContextAlarm`` (of every kind of
     type), ``CustomAlarm``, ``StaticAlarmRanges``,
     ``ChangeAlarmRanges``, ``ChangePerSecondAlarmRanges``,
     ``AlarmMultiRanges``, ``DefaultCalibrator`` and ``Calibrator``,
     ``PolynomialCalibrator``, ``SplineCalibrator``,
     ``MathOperationCalibrator``, a ``TriggerSet``, a
     ``MathAlgorithm``'s ``MathOperation``, a command container's
     ``FixedValueEntry`` and a ``MessageSet``. By type, these are the 25
     types ``AlarmMultiRangesType``, ``AlarmRangesType``,
     ``ArgumentFixedValueEntryType``, ``BinaryAlarmType``,
     ``BinaryContextAlarmType``, ``BooleanAlarmType``,
     ``BooleanContextAlarmType``, ``CalibratorType``,
     ``ChangeAlarmRangesType``, ``CustomAlarmType``,
     ``EnumerationAlarmType``, ``EnumerationContextAlarmType``,
     ``MathOperationCalibratorType``, ``MessageSetType``,
     ``NumericAlarmType``, ``NumericContextAlarmType``,
     ``PolynomialCalibratorType``, ``SplineCalibratorType``,
     ``StringAlarmType``, ``StringContextAlarmType``,
     ``TimeAlarmRangesType``, ``TimeAlarmType``,
     ``TimeContextAlarmType``, ``TriggerSetType`` and
     ``TriggeredMathOperationType``;
   * the ``AliasSet`` of the elements that no reference reaches by an
     alias: each of the 8 verifiers (``TransferredToRangeVerifier``,
     ``SentFromRangeVerifier``, ``ReceivedVerifier``,
     ``AcceptedVerifier``, ``QueuedVerifier``, ``ExecutionVerifier``,
     ``CompleteVerifier`` and ``FailedVerifier``), a command's
     ``Argument``, an aggregate's ``Member``, a ``MessageSet``, and an
     algorithm written in place, whether an ``InputAlgorithm``, an
     ``ArgumentInputAlgorithm`` or an ``InputOutputAlgorithm``. The
     aliases of parameters, containers, types, meta-commands and streams
     are used;
   * the attributes with a namespace prefix that XML and XML Schema
     allow on any element: namespace declarations (``xmlns`` and
     ``xmlns:``\ *prefix*), ``xsi:schemaLocation`` and
     ``xsi:noNamespaceSchemaLocation``; and ``xml:base`` on a
     ``SpaceSystem``, which the schema declares there. Any other
     attribute with a prefix, such as ``xml:lang``, ``xsi:type``,
     ``xsi:nil`` or one in a namespace of another vocabulary, is refused
     as invalid, as the XTCE schema doesn't allow it.

Known limitations
-----------------

* A packet length field is an ordinary field: the application sets it
  before encoding, and decoding neither uses nor checks it (see Packet
  length fields under `Generated packet types`_). Where a standard
  construct sizes an entry from it, encoding works it out from that
  entry.
* Decoding ignores bytes after the packet (`undefined 92`_; a reading
  is planned, see `Not implemented`_). Spare bits and gaps are written
  as zeros, so re-encoding a decoded packet can change them.
* Binary fields default to empty and must be set to their exact size
  before encoding. Arrays default to empty, and must have the number of
  elements their type gives, even when it is fixed.
* A field that gives a size or count is computed when encoding only in
  the cases described under `Generated packet types`_; otherwise set the
  field and the data to agree.
* The run-time codec packs no abstract container, as no packet is one,
  unless ``--resolve-open abstract-packet:pack`` makes it one (see
  `reading-contradictory-61`_).
  It can't decode or encode alone a type whose size or count another
  value gives, as that value isn't there; generated code has no such
  codec either. A parameter whose array's size another value gives,
  which no packet holds as a field of its own, has no slots, as no
  packet gives the array a largest size; one held only in a repeated
  container's copies, as ``BatchValues`` is in ``Batches``, is reached
  through the copies' slots (``Batch[0].BatchValues[1]``).
* Under ``--resolve-open command-container-extend:own-arguments``, a
  ``CommandContainerSet`` container that extends a meta-command's
  ``CommandContainer`` is refused as unsupported where a command repeats
  it: tcs-xtce doesn't yet place that container's arguments in each
  copy.
* Under ``--resolve-open command-calibrator:direct``, a command's time
  type, an argument type or a ``CommandMetaData``'s parameter type, with
  a calibrator is refused as unsupported: its units, ``scale``
  and ``offset`` follow the calibrator, and tcs-xtce can't yet combine
  them with a calibrator read from the engineering value to the raw
  value. A calibrator that is its own inverse is read either way.
* Some readings are read by the run-time codec but not yet held by the
  generated code, and generating code for a mission that relies on one
  is refused: ``--resolve-open boolean-value:string`` for any boolean
  (`reading-ambiguous-22`_), and ``--resolve-open unlisted-enum:accept``
  for a boolean held in more than one bit (`reading-undefined-13`_).
  Each such refusal keeps its plain explanation and holds, as a stable
  phrase that tools, such as a conformance suite marking a case
  untestable in generated code, may match::

      --resolve-open P:R isn't supported in generated code

  where ``P:R`` is the issue's tag and the reading. A refusal of a
  feature, rather than a reading, that only the run-time codec reads
  would name the feature before ``isn't supported in generated code``;
  there is none yet. The library's error gives the setting in its own
  terms, such as ``Resolutions::parse(["P:R"]) isn't supported in
  generated code``, and ``tcs-xtce`` gives the form above.


XTCE extensions
---------------

Where tcs-xtce goes beyond what the XTCE documents state -- requiring
what they leave optional, or giving a meaning they don't give -- it is
listed here. Each is also the reading of an open point in `Where XTCE
is undefined, incomplete, ambiguous or contradictory`_, where the
sources are cited.

A time zone on a date and time counted from ``TAI``, ``GPS`` or ``J2000``
   XTCE only recommends a time zone on an ``xs:dateTime`` (Element
   Description, 3.4.3.2.6: "Specifying the time zone is recommended").
   tcs-xtce requires one where its type's ``Epoch`` is ``TAI``, ``GPS``
   or ``J2000``, as the leap seconds between it and the epoch depend on
   the zone, and refuses the value without one (`undefined 17`_), unless
   ``--resolve-open time-zone:utc``, which takes it as UTC. One without a
   zone for a ``UNIX`` epoch, or an epoch given as a date, is still taken
   as UTC.

The instants and time scales of the ``GPS`` and ``J2000`` epochs
   XTCE gives only ``TAI``'s instant, 1 January 1958, and no epoch's time
   scale (`undefined 15`_). tcs-xtce takes ``TAI`` as
   1958-01-01T00:00:00 TAI, counting seconds of TAI; ``GPS`` as
   1980-01-06T00:00:00 UTC, counting seconds of GPS time (TAI less 19
   seconds); and ``J2000`` as 2000-01-01T12:00:00 TT, counting seconds
   of TT (TAI plus 32.184 seconds).

Leap seconds (``--leap-seconds FILE``)
   Turning a date and time of UTC into seconds of one of those epochs
   takes a table of leap seconds, which XTCE doesn't provide for.
   tcs-xtce uses the table of the IERS's ``leap-seconds.list`` as of its
   release, or one a ``leap-seconds.list`` gives with ``--leap-seconds``
   (``leap_seconds`` in Python, ``xtce_dyn_mission_read_leap`` in C). A
   list whose ``#h`` hash doesn't match its data is refused; a date and
   time before 1972-01-01, when UTC took its present form, or from the
   table's expiry is refused; and converting one with a table past its
   expiry gives a warning, as a leap second announced since may be
   missing.

Where a packet whose size varies ends, with an entry located from its end
   XTCE puts a ``containerEnd`` entry's end a distance before its
   container's end, but doesn't say where a packet whose size varies ends
   (`undefined 28`_). tcs-xtce takes it as the end of the data when
   decoding; when encoding, it writes the entry after the one before it,
   moved on by the fewest zero bits that end the packet on a byte
   boundary, then the distance's bits as zeros. Such an entry must be the
   packet's last; when it is absent under its ``IncludeCondition``, the
   packet ends after the entries before it.

Readings of locations from an end, chosen with ``--resolve-open``
   Where XTCE gives a ``containerEnd`` location no meaning
   (`undefined 28`_), tcs-xtce refuses it by default, and offers readings
   of its own: ``end-self-sized:after-previous`` reads an entry whose size
   only decoding it tells after the entry before it, requiring it to end
   by its location; ``end-unsized-container:packet-end`` takes the end of
   an included container without a size of its own as the packet's; and
   ``end-not-last:fit`` lets entries follow one located from the end of a
   packet whose size varies, inside its distance from the end (see
   `Resolving open issues: --resolve-open`_).


.. _where-xtce-is-undefined-ambiguous-or-contradictory:

Where XTCE is undefined, incomplete, ambiguous or contradictory
===============================================================

XTCE's documents fall short in places in four ways:

* **undefined**: XTCE says nothing, so a tool must choose;
* **incomplete**: XTCE addresses the point but leaves part of it unsaid,
  such as a rule given for some cases and not for others;
* **ambiguous**: XTCE says something that can be read more than one way,
  and the readings give different bits or values;
* **contradictory**: two statements, or the schema and the text, say
  different things.

Together these are the **issues in XTCE**, of four kinds: undefined,
incomplete, ambiguous and contradictory.

`Issues in the XTCE specifications <xtce-issues.html>`__ lists each of
these points, numbered through each kind (as in "undefined 33" or
"contradictory 14", which this manual uses to refer to them), with what
the documents say and every place in the OMG specifications, their
schemas and the CCSDS documents where the point appears. This section
says what tcs-xtce does about each. Where another implementation of XTCE
departs from these documents, `Issues with other XTCE implementations
<xtce-implementation-issues.html>`__ says how.

The tools that read XTCE differ on these points. Which documents
tcs-xtce follows, and how it chooses a reading where they fall short,
are set out in `Conformance to XTCE`_.

Where XTCE's documents are silent but every implementation and CCSDS's own
conventions agree (bit 0 is the first bit sent, unused bits are zero),
tcs-xtce follows them. The lists below give, for each point, a link to
it and tcs-xtce's reading, grouped by area as the points are: how bits
are laid out; types and encodings; containers and streams; commands; and
alarms, algorithms and names. `Resolving open issues: --resolve-open`_
says which readings can be changed, and the section after it how to
read documents written for other implementations.

Undefined
---------

Conformance
~~~~~~~~~~~

59. .. _reading-undefined-59:

    **What it is to interpret an element** (`undefined 59`_). tcs-xtce
    interprets an element by reading it, checking it and either using it
    to lay out, encode and decode packets or reporting it as data. An
    element that tells a ground system what to do, such as a verifier, a
    transmission constraint or an interlock, is reported as data, and
    acting on it is the commanding system's work.

    Why no option: nothing tcs-xtce encodes, decodes or refuses depends on what
    interpreting means, as it acts on no element that tells a ground system what
    to do; an option would select nothing it does.

Bit layout
~~~~~~~~~~

1. .. _reading-undefined-1:

   **Where bit 0 is** (`undefined 1`_). tcs-xtce: the first bit sent, the
   most significant bit of the first octet, as CCSDS and Yamcs have it.

   Why no option: the Element Description numbers a container's bits in the
   order they are sent, defining ``bitOrder`` by which bit comes first in the
   stream (4.3.2.2.5.2, p. 4-24), counting parity offsets from the first bit
   sent (4.3.2.2.5.3, p. 4-25) and placing entries one after another with no gap
   (4.3.4.8.10.2.2, pp. 4-147 and 4-148), so bit 0 can only be the first bit
   sent.
2. .. _reading-undefined-2:

   **Fields of different bit order in one octet** (`undefined 2`_). By
   default tcs-xtce refuses a packet in which fields of different
   ``bitOrder`` may share an octet as unsupported (``--resolve-open
   mixed-bit-order:reject``): fields next to each other, across a gap a
   location leaves or a constant, or across an entry that may be absent.
   ``mixed-bit-order:share-octet`` lets them share one, and numbers every
   octet's bits one way, from its most significant, the first sent
   (`reading-undefined-1`_), whatever bit order its fields have, so a
   4-bit ``mostSignificantBitFirst`` field holding 5 then a 4-bit
   ``leastSignificantBitFirst`` one holding 3 are the octet ``5C``;
   ``mixed-bit-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. It is
   tcs-xtce's own reading: the Element Description says what ``bitOrder``
   means for one value (4.3.2.2.5.2, p. 4-24), and nothing says how an
   octet that holds two is numbered. Bits that belong to no field,
   or to a ``FixedValueEntry``, which has no ``bitOrder``, share an octet
   with a field of either order.
3. .. _reading-undefined-3:

   ``byteOrder`` **for sizes that aren't whole bytes** (`undefined 3`_).
   tcs-xtce: a value of a byte or less has no byte order; a larger one
   that isn't whole bytes is laid out big endian and most significant bit
   first, and in any other order is refused by default, as nothing places
   its shorter group. ``--resolve-open partial-bit-order`` reads a least
   significant bit first one, a string's size tag included, in either
   byte order: ``whole-value`` as one string of bits, least significant
   first, and ``octet-groups`` as groups of 8 from the field's start, the last
   shorter, each least significant bit first, ordered as ``byteOrder``
   says (see Bit order under `Supported XTCE`_).
   ``--resolve-open partial-byte-order:padded-bytes-reversed`` reads a most
   significant bit first, little-endian one as space_packet_parser does, of up
   to 128 bits; a least significant bit first one only with
   ``--match-implementation bit-order:spp`` too, as space_packet_parser
   ignores ``bitOrder``. ``--resolve-open partial-byte-order:lsb-first-fill``
   reads a little-endian one by tcs-xtce's own reading, the layout of C bit
   fields on a little-endian machine: each octet's bits are numbered from
   its least significant end, and the value's bits fill them from its least
   significant bit up, on into the next octet, so a 12-bit value holding
   ``0xABC`` at the start of an octet is ``BC 0A``, the next such value
   starting at bit 4 of the second octet, counted from its least
   significant end. It
   is the layout ``--match-implementation partial-byte-order:yamcs``
   copies, but the departure ignores ``bitOrder`` entirely, and the reading
   doesn't. The reading numbers bits within each octet, which is the other
   reading of what ``bitOrder`` means (`ambiguous 1`_), not the one
   tcs-xtce takes elsewhere (`reading-ambiguous-1`_), where ``bitOrder``
   gives the order bits are sent in, and it sits uneasily with
   ``bitOrder``'s default, ``mostSignificantBitFirst``. So it reads only a
   value whose ``bitOrder`` is absent, taken as agreeing with it rather than
   as the schema's default, or ``leastSignificantBitFirst``; one with an
   explicit ``mostSignificantBitFirst`` is refused as unsupported, as that
   contradicts it, unless ``--match-implementation bit-order``, which
   ignores ``bitOrder``, is given too. A ``leastSignificantBitFirst`` one is read by
   ``partial-bit-order`` too, which lays it out otherwise (its least
   significant bit is sent first, at the most significant end of its octet),
   so under ``lsb-first-fill`` it is refused as unsupported unless
   ``partial-bit-order`` is ``reject``, naming both. Values of up to 64
   bits, as for the departure; a longer one is refused as unsupported.
   Such values may share octets with each other, as C bit fields do, but
   not with anything else: another field, padding or a fixed value is
   placed from an octet's most significant bit, and the two could
   overwrite each other's bits, so a packet where they may share one is
   refused as unsupported; a run of such values starts and ends on an
   octet boundary. Under ``unused-bits:must-be-zero``, a packet with such
   a value and bits no entry occupies is refused too, as those bits are
   checked where the stream places them, where the value's may be.
   Binary data of more than a byte that isn't whole bytes, least
   significant bit first, is refused as unsupported
   (``--resolve-open partial-bit-order-binary:reject``, its only resolution),
   whatever ``partial-bit-order`` says: no reasonable reading exists, as both
   of ``partial-bit-order``'s readings are of integers, and binary data has no
   most significant bit to order by.
4. .. _reading-undefined-4:

   **Bit and byte order on strings and binary** (`undefined 4`_).
   XTCE describes ``bitOrder`` only for numbers, so by default tcs-xtce
   refuses a string or binary encoding with ``leastSignificantBitFirst``
   as unsupported (``--resolve-open string-bit-order:reject``).
   ``string-bit-order:per-byte`` makes each byte least significant bit
   first, so ``AC``, ``41 43``, is sent as ``82 C2``, and reads a string's
   size tag as an integer in that bit order, laid out as
   ``bit-order-scope`` (`reading-ambiguous-2`_) or, for a tag that isn't
   whole bytes, ``partial-bit-order`` (`reading-undefined-3`_) says;
   ``string-bit-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. It is
   tcs-xtce's own reading: it applies the Element Description's
   ``bitOrder``, "whether the Most Significant Bit (MSB) or Least
   Significant Bit (LSB) is the first bit in the stream" (4.3.2.2.5.2,
   p. 4-24), to each byte, as a number of 8 bits, and the schema's "SizeTag
   must be an unsigned Integer" to the tag (``LeadingSizeType``), but no
   document says a string's or binary data's bytes are numbers.
   ``leastSignificantByteFirst`` makes ``UTF-16`` and ``UTF-32`` little
   endian after their byte order mark.

   Nor does XTCE say whether a string's ``byteOrder`` lays out its size
   tag. By default tcs-xtce refuses a string with ``byteOrder``
   ``leastSignificantByteFirst`` whose size tag is more than a byte as
   unsupported (``--resolve-open size-tag-byte-order:reject``), the only
   case where the readings differ.
   ``size-tag-byte-order:most-significant-first`` lays the tag out most
   significant byte first whatever ``byteOrder`` says, as tcs-xtce 0
   did; ``size-tag-byte-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it
   too. ``size-tag-byte-order:as-declared`` lays it out as ``byteOrder``
   says, as an unsigned integer of the encoding's ``bitOrder`` and
   ``byteOrder``: a 16-bit tag of 1 before ``A`` is sent ``01 00 41``,
   rather than ``00 01 41``. Least significant bit first too, the tag's
   bits are then one string, least significant first, whatever
   ``bit-order-scope`` says and whichever reading ``partial-bit-order`` gives,
   as each of their readings lays out such a value so. A tag that isn't whole bytes, most
   significant bit first, is refused as unsupported under
   ``as-declared``, as XTCE gives no layout for such an integer either
   (`undefined 3`_; see `Limitations`_). The generated code of every
   language and the run-time codec read the tag alike.
5. .. _reading-undefined-5:

   **Binary values that aren't whole bytes** (`undefined 5`_). By
   default tcs-xtce refuses binary data of a fixed size that isn't whole
   bytes as unsupported (``--resolve-open binary-partial:reject``), a
   string held as such data included. ``binary-partial:right-aligned``
   holds such a value right-aligned, as a number is: the first byte has
   zeros above the bits that don't make a whole byte, so a 12-bit value
   whose bits are ``ABC`` is ``0A BC``; ``binary-partial:tcsxtce-0`` and
   ``all:tcsxtce-0`` give it too. It is tcs-xtce's own reading, chosen to
   agree with the schema's rule for a binary ``initialValue``, whose
   "Extra bits are truncated from the MSB (leftmost)" (XTCE 1.3 schema,
   ``BinaryDataType``, lines 3363 and 3365), and an ``initialValue`` is
   cut to the field's bits so. Least significant bit first, binary data
   of more than a byte must be whole bytes (`undefined 3`_); transformed
   binary data must be whole bytes (`undefined 30`_). Under
   ``right-aligned`` a string held as binary data must still be whole
   bytes, as its text would start with part of a byte: that is a
   limitation of tcs-xtce's own (see `Limitations`_), refused as
   unsupported.
6. .. _reading-undefined-6:

   **The value of bits no entry occupies** (`undefined 6`_): gaps,
   padding to a container's ``SizeInBits``, the bits that round a
   packet up to whole octets, and the space left after a string within
   the size another value gives it (``Variable`` with a ``DynamicValue``
   or ``DiscreteLookupList``), beyond its characters and the
   ``TerminationChar`` or ``LeadingSize`` that ends them. tcs-xtce writes
   zeros, as CCSDS requires and Yamcs does, and doesn't check them when
   decoding; ``--resolve-open unused-bits:must-be-zero`` checks that they
   are zero. A bit is unused only if no entry of the packet occupies it,
   whatever the order and locations of the entries: a location may skip
   bits that a later entry, placed back over them, occupies, and
   ``unused-bits:reject`` doesn't refuse a packet whose entries, at
   locations that don't depend on the data, occupy every bit. A string
   whose size can never be more than its terminator or size tag leaves
   no such space, and is not refused. Decoding checks the bits skipped
   over once the packet is read; it keeps up to eight such gaps waiting
   without allocating, and checks one skipped over while eight wait at
   once (see `Limitations`_).

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open unused-bits:reject``); the reading above is
   ``unused-bits:unchecked``, which ``unused-bits:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
7. .. _reading-undefined-7:

   **Containers that don't end on an octet boundary** (`undefined 7`_).
   tcs-xtce pads at the end with zeros, as CCSDS's whole octets need.
   Decoding checks them as ``--resolve-open unused-bits`` says.
8. .. _reading-undefined-8:

   **Overlapping entries** (`undefined 8`_). tcs-xtce writes entries in
   order, so a later one overwrites; ``--resolve-open overlap:runtime-error``
   refuses them.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open overlap:reject``); the reading above is
   ``overlap:overwrite``, which ``overlap:tcsxtce-0`` and ``all:tcsxtce-0`` give
   too.
9. .. _reading-undefined-9:

   **A value outside any container** (`undefined 9`_). No reading of
   XTCE, but tcs-xtce's own API convention: the run-time codec encodes
   such a value as a container holding only it, from bit 0, padded with
   zeros to whole octets.

   Why no option: how a value is encoded alone is tcs-xtce's API contract, not a
   reading of XTCE, which has no notion of encoding a value on its own, so no
   document can rely on it.
10. .. _reading-undefined-10:

    **How a** ``FixedValueEntry`` **is ordered, and whether it is
    checked** (`undefined 10`_). tcs-xtce writes it big endian, most
    significant bit first, as the schema's "The value provided should be
    in network byte order for encoding" says (XTCE 1.3 schema,
    ``ArgumentFixedValueEntryType``, line 346).

    Nothing says whether decoding checks that a packet's bits hold the
    value. Under ``--resolve-open fixed-value-check:ignore``, tcs-xtce
    0's reading, tcs-xtce's own, decoding reads the bits and ignores
    them. Under ``fixed-value-check:check``, tcs-xtce's own, decoding
    refuses a packet whose bits differ from the value, each repeat's of a
    repeated entry, with ``InvalidValue``, in generated code and the
    run-time codec alike. The bits between repeats are checked only as
    ``--resolve-open unused-bits`` says.

    By default tcs-xtce refuses a ``FixedValueEntry`` as unsupported
    (``--resolve-open fixed-value-check:reject``), as the readings differ
    on every packet that holds one; the reading of tcs-xtce 0 is
    ``fixed-value-check:ignore``, which ``fixed-value-check:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

Types and encodings
~~~~~~~~~~~~~~~~~~~

11. .. _reading-undefined-11:

    **BCD** (`undefined 11`_). By default tcs-xtce refuses every
    ``BCD`` and ``packedBCD`` encoding as unsupported, whole bytes too
    (``--resolve-open bcd-size:reject``): no document says how either
    lays out its digits, and 8 bits hold two packed digits, but one
    ``BCD`` digit. ``bcd-size:nibbles`` takes a size of 4\ *n* bits:
    ``packedBCD`` holds *n* digits, two to a byte, and ``BCD`` a digit in
    the low 4 bits of each byte, whose high 4 bits are zero, after a digit
    in its first 4 bits where the size isn't whole bytes. Both are
    unsigned, and decoding fails with ``InvalidValue`` for any other bits.
    tcs-xtce 0 read whole bytes as ``nibbles`` does and refused other
    sizes, which ``bcd-size:tcsxtce-0`` and ``all:tcsxtce-0`` still do. A
    size that isn't a multiple of 4 bits leaves bits that hold no digit,
    and is refused as unsupported under either (``--resolve-open
    bcd-bits:reject``, its only resolution, tcs-xtce's own, as no
    document gives such a size a layout). A reading would cost too
    much: the spare bits could come first or last, and be zero or
    anything, and each choice is a layout of its own in every language's
    codec, for a size no known document uses.
12. .. _reading-undefined-12:

    **What a string's size tag counts, and what its sizes include**
    (`undefined 12`_). The schema's ``LeadingSize`` gives "the size of the
    string contents" without a unit, and its ``Fixed`` size and
    ``maxSizeInBits`` don't say whether they count the size tag or the
    terminator (XTCE 1.3 schema, ``SizeInBitsType``, lines 4232 and 4245;
    ``VariableStringType``, line 4330); nor does the Element Description
    (660.1-G-2, 4.3.2.2.5.5.4 and 4.3.2.2.5.5.6, pp. 4-28 and 4-29).

    *What a size tag counts.* Under ``--resolve-open size-tag-unit:bytes``,
    tcs-xtce 0's reading, tcs-xtce's own, the tag counts the bytes of the
    string, a byte order mark's among them; under ``size-tag-unit:bits``
    it counts the string's bits, a byte order mark's among them, and
    decoding fails with ``InvalidValue`` where they aren't whole bytes.
    The two differ in every character set, ``US-ASCII``'s too: ``SAFE``
    has a tag of 4 under one and 32 under the other. Under
    ``size-tag-unit:characters`` it counts the string's characters, a
    byte order mark not among them, as it is no character of the text: a
    UTF-8 ``café`` has a tag of 4 and five bytes, and a UTF-16 character
    beyond U+FFFF, two code units, counts once. Decoding reads one
    character at a time, failing with ``InvalidString`` at a byte that
    starts no UTF-8 character, and with ``TooLong`` where the characters
    pass the string's size. By default tcs-xtce refuses a string
    with a ``LeadingSize``, in any character set, as unsupported
    (``--resolve-open size-tag-unit:reject``); ``size-tag-unit:tcsxtce-0``
    and ``all:tcsxtce-0`` give ``bytes``.

    *What a string's sizes include.* Under ``--resolve-open
    string-size-includes:counted-in``, tcs-xtce 0's reading, tcs-xtce's own,
    the size tag and the terminator are inside the fixed size, inside
    ``maxSizeInBits`` and inside a size that a ``DynamicValue`` or
    ``DiscreteLookupList`` gives. By default tcs-xtce refuses a string
    with a ``LeadingSize`` or a ``TerminationChar`` as unsupported
    (``--resolve-open string-size-includes:reject``), as every such string
    has a fixed size or a ``maxSizeInBits`` that may or may not count it;
    a fixed string with neither fills its size, whichever the reading.
    ``string-size-includes:tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``counted-in``. Under ``string-size-includes:counted-apart``, those
    sizes count the characters alone, and the size tag and the terminator
    take bits of their own beyond them: the tag just before the
    characters, the terminator just after them. A ``US-ASCII`` string
    with ``maxSizeInBits="32"`` and a 16-bit tag then holds four
    characters in 48 bits, where under ``counted-in`` it holds two in 32.
    A fixed-size string's terminator follows it even where it fills its
    size, and decoding fails with ``Unterminated`` where the field
    holds none.

    A size that a ``DynamicValue`` or ``DiscreteLookupList`` gives a
    ``Variable`` string is not a count of its characters but the entry's
    whole allocation in bits, as the XTCE 1.3 schema's
    ``VariableStringType`` says ("the container entry list allocation in
    bits"), and the tag or terminator lies within it. ``counted-apart``
    puts them outside the size, so the two conflict: under
    ``counted-apart`` such a string, with a ``LeadingSize`` or a
    ``TerminationChar``, is refused as unsupported, whatever else is
    chosen, and the message names ``counted-in``, the reading that agrees
    with an allocation. This is a refusal only, because no reasonable
    reading fits both settings. ``counted-apart`` keeps its meaning where
    a size isn't an allocation: a fixed size and ``maxSizeInBits``.
13. .. _reading-undefined-13:

    **Values that a boolean or enumeration doesn't list**
    (`undefined 13`_). Under ``--resolve-open unlisted-enum:runtime-error``
    decoding and encoding refuse a raw value that no label of an
    enumeration lists with ``InvalidValue``, and decoding refuses a
    boolean's raw value other than 0 and 1 in the same way: 0 is false and
    1 true. ``unlisted-enum:accept`` keeps an enumeration's unlisted
    value. In the run-time codec it keeps a boolean's other raw value too:
    the slot holds that integer, as decoded, and encoding writes it back
    unchanged; a program may set such an integer as well, if the encoding
    holds it, and 0 and 1 set false and true. A criterion finds such a
    value neither true nor false: comparing it with either by ``==``
    doesn't hold, and by ``!=`` does; its raw value compares as the
    integer it is. The generated
    code holds a boolean as true or false only, and so generating code
    for a boolean held in more than one bit is refused under ``accept``,
    naming ``unlisted-enum:runtime-error`` and the run-time codec as the
    ways on. A string boolean must be
    one of its two strings exactly, and decoding fails with
    ``OutOfRange`` otherwise, under every reading: none of them settles
    it. A range's label encodes as its first value, and a label given
    twice as its first.

    By default tcs-xtce refuses as unsupported an enumerated type whose
    integer encoding can hold a value that no label lists, and a boolean
    type held in an integer of more than one bit, which can hold a raw
    value other than 0 and 1 (``--resolve-open unlisted-enum:reject``).
    The reading of tcs-xtce 0 is ``unlisted-enum:runtime-error``, which
    ``unlisted-enum:tcsxtce-0`` and ``all:tcsxtce-0`` give too; tcs-xtce
    0 read a boolean's raw value other than 0 as true, and
    ``unlisted-enum:tcsxtce-0`` now refuses one other than 0 and 1.

94. .. _reading-undefined-94:

    **No context and no default calibrator** (`undefined 94`_). An
    encoding's ``DefaultCalibrator`` applies "when no Context Calibrators
    are provided or evaluate to true" (XTCE 1.3 schema,
    ``IntegerDataEncodingType``, line 4148), but it is optional, and
    nothing says what the engineering value is where there is none and
    no context matches. Under ``--resolve-open context-no-match:raw``,
    tcs-xtce 0's reading, it is the raw value, as for a type with no
    calibrator (a time's units, scale and offset still apply). Under
    ``context-no-match:runtime-error`` decoding and encoding refuse the
    value with ``Calibration``.

    By default tcs-xtce refuses as unsupported an encoding with context
    calibrators and no ``DefaultCalibrator`` (``--resolve-open
    context-no-match:reject``), unless its contexts always match: as far
    as tcs-xtce can tell, where one context compares a value that is
    never absent with a constant by ``==`` and another compares it with
    the same constant by ``!=``. Contexts that cover every value in some
    other way, such as by ranges, are refused all the same. The reading
    of tcs-xtce 0 is ``context-no-match:raw``, which
    ``context-no-match:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    `Contradictory 13`_, a context that replaces the default with
    nothing, is near it.

14. .. _reading-undefined-14:

    **Rounding to an integer** (`undefined 14`_). tcs-xtce (see "Rounding to
    an integer" under `Supported XTCE`_): through a calibrator, half up, as
    Java's ``Math.round``; without one, truncated, as a Java cast to
    ``long``. Under every reading, a value that rounds below 0 for an
    unsigned integer, decoded or encoded, is refused with ``OutOfRange``;
    in that refusal ``half-up`` departs from Yamcs. ``--resolve-open
    calibrated-rounding:half-away`` rounds every one half away from zero;
    ``calibrated-rounding:half-even`` half to even, IEEE 754's default
    rounding, roundTiesToEven (IEEE 754-2019, 4.3.3); and
    ``calibrated-rounding:toward-zero`` towards zero, as C converts a float
    to an integer (ISO C, 6.3.1.4). The readings differ for every value that
    isn't whole: 2.5 is 3 under ``half-away``, and under ``half-up`` through
    a calibrator, and 2 under ``half-even`` and ``toward-zero``, and under
    ``half-up`` without a calibrator.

    By default tcs-xtce refuses as unsupported every type that may have to
    make a value that isn't whole into an integer (``--resolve-open
    calibrated-rounding:reject``): an integer type with a calibrator,
    whose calibrated value decoding rounds and whose raw value encoding
    rounds through the inverse; a float type held in an integer encoding,
    with a calibrator or without one, whose raw value encoding rounds; a
    time type held in an integer encoding, whose value, seconds, need not
    be whole, and which encoding rounds to the count its units,
    ``scale``, ``offset`` or calibrator give, or to whole seconds without
    them; and an algorithm's integer or enumerated output under
    ``--resolve-open algorithm-output:typed``. The reading of tcs-xtce 0 is
    ``calibrated-rounding:half-up``, which ``calibrated-rounding:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.
15. .. _reading-undefined-15:

    **Time types: calibrators, epochs and** ``OffsetFrom``
    (`undefined 15`_). tcs-xtce: the calibrator, then ``scale`` and
    ``offset``; the reference time is recorded in the generated
    documentation and never applied, so a time is the seconds from its
    reference. The epochs are ``TAI``, 1958-01-01T00:00:00 TAI, counting
    seconds of TAI; ``GPS``, 1980-01-06T00:00:00 UTC, counting seconds of
    GPS time; and ``J2000``, 2000-01-01T12:00:00 TT, counting seconds of
    TT (see `XTCE extensions`_). An ``xs:dateTime`` value of a time whose
    reference is an ``OffsetFrom`` is rejected (``--resolve-open
    offset-from-value:reject``, its only resolution), as its seconds
    depend on the other time's value at run time. A time held as bytes
    that transform algorithms make into seconds, with units, a ``scale``
    or an ``offset``, is refused by default (``--resolve-open
    time-scale-order:reject``), as nothing says whether they apply to what
    the algorithm gives; ``time-scale-order:after-transform`` takes the
    algorithm's value in the units, then the ``scale`` and ``offset``, as
    a calibrator comes before them, and refuses a ``scale`` of 0, which
    can't be undone to encode. A time held as text, or as bytes with no
    transform, with units, a ``scale`` or an ``offset``, is refused as
    unsupported (``--resolve-open time-text-scale:reject``, its only
    resolution; see `undefined 19`_ too): no reasonable reading exists,
    as nothing says what number the text or bytes are before they are
    scaled.
16. .. _reading-undefined-16:

    **A calibrator on an enumeration or boolean** (`undefined 16`_).
    tcs-xtce refuses it as unsupported (``--resolve-open
    enum-calibrator:reject``, its only resolution), as nothing says
    whether the calibrated value or the raw one picks the label or the
    truth, nor what a value that isn't a whole number picks. A reading
    would cost too much: it would take rules for both, with no document
    or implementation to follow.
17. .. _reading-undefined-17:

    **What a time written in a document means** (`undefined 17`_).
    tcs-xtce reads an ``xs:duration`` as its seconds, and an
    ``xs:dateTime`` as the seconds from its type's ``Epoch``: for
    ``UNIX`` or an epoch given as a date, in the calendar, without leap
    seconds, one without a time zone being UTC; for ``TAI``, ``GPS`` or
    ``J2000``, as a time of UTC with the leap seconds between, and only
    with a time zone (see `XTCE extensions`_): one without is refused as
    unsupported (``--resolve-open time-zone:reject``), as the leap seconds
    counted depend on the zone, which only the document's writer knows.
    ``time-zone:utc`` reads one without a zone as UTC, as one is read for
    the other epochs; it is tcs-xtce's own reading, as no document says
    what a time without a zone is (the Element Description, 3.4.3.2.6,
    p. 3-9, only recommends one). It refuses an
    ``xs:dateTime`` for a time with no ``Epoch`` or an ``OffsetFrom``,
    and a plain number, which is neither form (see Criteria under
    `Supported XTCE`_).
18. .. _reading-undefined-18:

    **The regular expressions of string types** (`undefined 18`_).
    tcs-xtce rejects ``restrictionPattern`` by default (``--resolve-open
    restriction-pattern:reject``). ``restriction-pattern:whole`` reads it
    in the syntax of string alarms (see `reading-undefined-40`_), matching
    the whole string, and ``restriction-pattern:search`` the same,
    matching anywhere in it; under either, decoding and encoding refuse a
    value that doesn't match with ``OutOfRange``, and an ``initialValue``
    that doesn't is refused.
19. .. _reading-undefined-19:

    **Numbers and times held as text** (`undefined 19`_). tcs-xtce
    refuses an integer or float type held as text by default
    (``--resolve-open number-text:reject``), keeps a time held as text as
    its text, unconverted, and refuses such a time with units, a scale or
    an offset. ``number-text:decimal-text`` reads an integer's text in the
    lexical form of XML Schema 1.0's ``xs:integer``, and a float's in that of
    ``xs:double``: decimal, ASCII, with no space around it, and an
    optional ``+`` or ``-``; a double also as ``INF``, ``-INF`` or
    ``NaN``, and with an optional decimal point and exponent
    (``1.5``, ``-.5E1``, ``1e3``, ``7.``). Anything else, ``+INF``,
    ``inf`` and ``0x10`` included, fails decoding with ``InvalidValue``;
    an integer outside its type's ``sizeInBits`` and ``signed``, or text
    too large for a double, fails with ``OutOfRange``. Encoding writes
    the canonical form of XML Schema 1.0: an integer in decimal, with
    ``-`` only for a negative one and no leading zeros (``-12``, ``7``,
    ``0``); a double as a mantissa of one digit, a point and at least one
    more digit, then ``E`` and the exponent (``1.5E0``, ``1.0E2``,
    ``1.0E-1``, ``0.0E0``, ``-0.0E0``), with the fewest digits that read
    back as the same double, or ``INF``, ``-INF`` or ``NaN``. The text is
    sized and ended as any string of its encoding is; the text written is
    never longer than 48 bytes, and the text read may be as long as the
    encoding allows (leading zeros included). An integer type held as
    text is 1 to 64 bits (see `Limitations`_); a float type held as text
    keeps a double, whatever its ``sizeInBits``. Nothing says whether the
    raw value of a number held as text is its text or its number, so a
    comparison of its raw value (``useCalibratedValue="false"``) is
    refused as unsupported (``--resolve-open raw-text:reject``).
    ``raw-text:number`` takes the raw value as the number the text
    spells, read as the calibrated value is, which no calibrator changes,
    as a string encoding has none; the comparison's value is then read as
    the calibrated value's is. It is tcs-xtce's own reading: no document
    says what that raw value is. ``ChangePerSecondAlarmRanges`` on a time held as text is
    refused as unsupported too (``--resolve-open change-rate-text:reject``,
    its only resolution): a reading would cost too much, as it would take
    reading a text time format into seconds, and XTCE names none.
20. .. _reading-undefined-20:

    **Enumeration ranges that overlap** (`undefined 20`_). tcs-xtce
    refuses ranges that overlap; ``--resolve-open enum-overlap:first``
    gives a value in two the label listed first.
21. .. _reading-undefined-21:

    **A 1-bit signed integer** (`undefined 21`_). tcs-xtce refuses it;
    ``--resolve-open signed-one-bit:twos`` takes a two's complement one
    as 0 or -1, and ``signed-one-bit:arithmetic`` takes each encoding's
    arithmetic: two's complement as 0 or -1, and sign-magnitude and ones'
    complement as 0 for either bit, encoding 0 as a 0 bit.
22. .. _reading-undefined-22:

    **The precision of calibration** (`undefined 22`_). tcs-xtce
    calibrates in 64-bit floating point, and rejects a calibrated integer
    type wider than 64 bits (``--resolve-open wide-calibration:reject``);
    ``wide-calibration:double`` calibrates one in 64-bit floating point
    all the same, rounds the result as ``calibrated-rounding`` says, and refuses
    a value outside the type's range with ``OutOfRange``. Nothing says how exact
    an elementary function must be -- a power (``^``, ``y^x``, and a
    ``PolynomialCalibrator`` term of any exponent but 0 and 1), a logarithm
    (``ln``, ``log``, ``e^x``), a trigonometric or a hyperbolic function -- and
    libraries differ in the last bit. Every language computes them in the one
    runtime, ``tcsxtce``, so a value is calibrated alike in Rust, C, C++ and
    Python, and on every target; ``--resolve-open calibration-precision``
    chooses with which library. ``libm``, the default, uses the ``libm``
    crate, a port of musl's functions to Rust, which builds for any
    target. ``correctly-rounded`` uses CORE-MATH's, which are correctly
    rounded, as glibc's are from 2.43, and differ from libm's in the last
    bit of a value now and then. CORE-MATH is C, compiled when the runtime
    is built, so it is the runtime's ``coremath-c`` feature, off by
    default, and code that needs it fails to build (Rust), to link (C and
    C++, against a ``libtcsxtce`` built without it) or to import (Python)
    without it, rather than calibrating with libm. ``reject`` rejects a
    document that uses an elementary function, naming the element.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open calibration-precision:reject``); the reading
    above is ``calibration-precision:libm``, which
    ``calibration-precision:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
23. .. _reading-undefined-23:

    **Escapes in a string value** (`undefined 23`_). tcs-xtce reads C's
    simple escapes and ``\0``, and refuses octal, hexadecimal and
    universal-character escapes (``\ooo``, ``\x``, ``\u`` and ``\U``);
    ``--resolve-open string-escapes:full-escapes`` reads them as C does.

52. .. _reading-undefined-52:

    **A negative binary size** (`undefined 52`_). tcs-xtce refuses a
    ``SizeInBits`` of ``-1`` as unsupported, so that
    ``--skip-unsupported`` skips the packets that use it, and any other
    negative size as invalid. ``--resolve-open negative-size:rest-of-packet``
    reads ``-1`` as Yamcs does: binary data takes the rest of the packet,
    whole bytes of it, and must be the packet's last entry; data that a
    ``FromBinaryTransformAlgorithm`` decodes is offered the rest of the
    packet, the algorithm says how much it takes, and entries may follow
    it. Its ``Yamcs:EmbeddedTc`` form is still refused, as is ``-1`` on a
    string, an array element, an aggregate member or a container's
    ``BinaryEncoding``.
53. .. _reading-undefined-53:

    **How an array's or an aggregate's JSON** ``initialValue`` **is
    read** (`undefined 53`_). tcs-xtce reads it strictly as RFC 8259
    defines JSON: no single quotes, trailing commas, comments or text
    after the value. Inside it, an integer is a JSON number without a
    fraction or exponent, a float any JSON number, a boolean ``true`` or
    ``false``, and a string, an enumeration's label, binary data's
    hexadecimal digits and a time in XTCE's form are JSON strings, with
    JSON's escapes. An array's gives exactly one value for each element;
    one whose count varies is refused unless ``--resolve-open
    initial-array-count:current`` reads it (`reading-undefined-62`_). An
    aggregate's may leave
    members out, which start with their own ``initialValue``, else their
    type's; a name the aggregate hasn't, or one given twice, is refused.
    Each member takes the first of these that gives it a value: the
    parameter's or argument's own JSON, the ``Member``'s own
    ``initialValue``, the aggregate type's JSON, the member type's
    ``initialValue``, a reading of tcs-xtce's own, from the schema's
    "JSON syntax". Yamcs, the one implementation found that reads this
    JSON, agrees on missing and unknown members.

    The readings differ on three forms that Yamcs reads and this one
    refuses: a boolean written as one of its type's strings, such as
    ``"True"``; a number whose digits spell one of an enumeration's
    labels, such as ``7`` for the label ``7``; and an array whose fixed
    dimension is given another number of elements. By default tcs-xtce
    refuses them as unsupported (``--resolve-open json-initial:reject``).
    ``json-initial:strict``, the reading above, tcs-xtce 0's, refuses
    them as issues in the document, and ``json-initial:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. ``--match-implementation
    json-initial:yamcs`` reads them as Yamcs does (see `Matching other
    implementations: --match-implementation`_). A string that is neither
    of a boolean's strings, and a number that spells no label, are
    refused under every reading.

62. .. _reading-undefined-62:

    **An array** ``initialValue`` **whose count another value gives**
    (`undefined 62`_). By default, tcs-xtce refuses one as unsupported.
    ``--resolve-open initial-array-count:current`` reads its JSON as
    having as many elements as it gives in the dimension that varies, the
    same in each of that dimension's arrays, and then fits it as
    `reading-incomplete-1`_ fits binary data: to the count the other
    value has when the value is first made, cutting elements from the
    end or filling it out with the element type's own ``initialValue``
    (refused where the element type has none); or, where encoding
    computes the count from the data's length, keeping it whole, within
    its largest count. An array of several dimensions is laid out as
    `reading-ambiguous-18`_ says, and cut or filled out in its dimension
    that varies. A count from a ``DiscreteLookupList`` is found, and the
    array refused, as `reading-incomplete-1`_ says for binary data; so is
    one whose count comes from a value that the packet's restriction
    criteria or argument assignments fix at a value other than its
    ``initialValue``, or that two packets sharing the array would fit
    differently. Under ``--match-implementation member-reference:yamcs``,
    an array member of a command's aggregate counted by an earlier member
    of it is fitted to that member's value in the same aggregate.

63. .. _reading-undefined-63:

    **A CRC, checksum or XOR in a data encoding** (`undefined 63`_).
    tcs-xtce refuses it as unsupported (``--resolve-open
    encoding-check:reject``, its only resolution); give it in the
    container's ``BinaryEncoding``. No reasonable reading exists, as
    nothing says which bits it covers or where its value is, and XTCE 1.3
    deprecates the element there.

65. .. _reading-undefined-65:

    **A type with another kind's data encoding** (`undefined 65`_).
    tcs-xtce refuses as unsupported each pair of type and data encoding that
    the schema allows and nothing says how the value converts to and from:
    an integer type with a ``FloatDataEncoding`` or a
    ``BinaryDataEncoding``; a float type with a ``BinaryDataEncoding``; an
    enumeration with a ``FloatDataEncoding``, a ``StringDataEncoding`` or a
    ``BinaryDataEncoding``; a boolean with a ``FloatDataEncoding`` or a
    ``BinaryDataEncoding``; a string type with an ``IntegerDataEncoding`` or
    a ``FloatDataEncoding``; and a binary type with an
    ``IntegerDataEncoding``, a ``FloatDataEncoding`` or a
    ``StringDataEncoding`` (``--resolve-open encoding-kind:reject``, the
    only resolution). No reasonable reading exists, as nothing says how a
    value of one kind becomes the bits of another, such as an integer as a
    float's bits or as raw bytes. A number held as text is
    `reading-undefined-19`_; a boolean held as text, a float with an
    ``IntegerDataEncoding`` and a string held as binary data are read as
    `Supported XTCE`_ says.

71. .. _reading-undefined-71:

    **A size or count from a value that isn't an integer**
    (`undefined 71`_). tcs-xtce refuses it by default (``--resolve-open
    size-value:reject``). ``size-value:whole-number`` takes a float's value, or
    an enumeration's integer value, adjusted by the ``LinearAdjustment``, and
    decoding and encoding fail with ``BadSize`` unless the result is a
    whole number from 0 to the size's largest, as for an integer. A
    float's largest size comes from its ``ValidRange``, if it has one. A
    boolean, a time, a string or binary data can't give a size under
    either. A calibrated integer gives its calibrated value, which must be
    whole, under both.
72. .. _reading-undefined-72:

    **A size or count from a value with an** ``IncludeCondition``
    (`undefined 72`_). tcs-xtce refuses it by default (``--resolve-open
    size-absent:reject``). ``size-absent:runtime-error`` makes decoding and
    encoding fail with ``Missing``, naming the value, when the value is
    absent; when it is there, it gives the size as any value does. A
    ``DiscreteLookupList`` whose criteria compare such a value is refused
    under both (see `Limitations`_).

96. .. _reading-undefined-96:

    **A value outside a spline that doesn't extrapolate** (`undefined
    96`_). Under ``--resolve-open spline-outside:runtime-error``, the
    default, decoding fails with ``Calibration`` for a raw value outside
    the points of a spline whose ``extrapolate`` is false, as tcs-xtce
    always has, and so does encoding an engineering value that only such a
    raw value would give. Under ``spline-outside:clamp`` such a raw value
    takes the calibrated value of the nearer end point; encoding is as
    under ``runtime-error``, the end point's raw value giving its own
    calibrated value. A spline through (0, 0) and (10, 20) gives the raw
    value 15 no value under one, and 20 under the other. Both readings are
    tcs-xtce's own, applied alike in the generated Rust, C and Python and
    in the run-time codec.

    Refusing the document isn't offered, so ``spline-outside`` has no
    ``reject``, an exception the user approved to the rule that the most
    restrictive reading is the default: a spline that doesn't extrapolate
    is the common case, and only a value outside its points relies on the
    point, which the default refuses when it comes. Yamcs extends the
    first or last segment whatever ``extrapolate`` says (see `Issues with
    other XTCE implementations <xtce-implementation-issues.html#yamcs>`__).

98. .. _reading-undefined-98:

    **A float value too large for its encoding** (`undefined 98`_). By
    default tcs-xtce refuses to encode a finite value that an IEEE 754
    encoding narrower than a double would hold as an infinity, such as
    1e300 for a 32-bit encoding: encoding fails with ``OutOfRange``
    (``--resolve-open float-overflow:reject``), in the generated Rust, C
    and Python and in the run-time codec, a raw value set as it is too.
    No document is refused, as any such encoding may meet such a value:
    the readings differ only in the values a program gives.
    ``float-overflow:ieee-overflow`` encodes it as the infinity of its
    sign, as IEEE 754's rounding to nearest gives, and as tcs-xtce 0 did;
    ``float-overflow:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. The
    other float formats have no infinity, and refuse such a value with
    ``OutOfRange`` under both; an infinity or a NaN is encoded as it is
    under both.

99. .. _reading-undefined-99:

    **A number too large for a double** (`undefined 99`_). By default
    tcs-xtce refuses a finite number written in a document as an
    ``xs:double`` that is beyond the largest 64-bit float (about
    1.8E308), such as ``1E400``, ``-1E400`` or ``1.8E308``
    (``--resolve-open double-overflow:reject``), naming it and where it
    is: in an attribute, such as a polynomial's ``coefficient`` or a
    float type's ``initialValue``, as the document is read; in a
    comparison's ``value`` or an argument assignment's for a float, or
    a ``ValueOperand``, as unsupported. ``double-overflow:infinity`` reads
    it as the infinity of its sign, as XML Schema 1.1 and IEEE 754's
    overflow do; it is tcs-xtce 0's reading, which
    ``double-overflow:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    ``INF``, ``-INF`` and ``NaN`` are read under both, and a number too
    small for a double rounds to zero, or to the nearest double, as any
    number does. A number held as text in a packet is
    `reading-undefined-19`_, which refuses one too large with
    ``OutOfRange``.

102. .. _reading-undefined-102:

     **A terminated string with no terminator within its size**
     (`undefined 102`_). A ``Variable`` string whose size a
     ``DynamicValue`` or ``DiscreteLookupList`` gives, ended by a
     ``TerminationChar``, is read under ``--resolve-open
     string-sizes:tag-or-terminator`` and, as the terminator counts in that
     size, ``string-size-includes:counted-in``. Under ``--resolve-open
     missing-terminator:runtime-error``, the default, the terminator must
     lie within that size: decoding fails with ``Unterminated``
     (``XTCE_PK_UNTERMINATED``, 22, in C), naming the field, where the
     bytes the size gives hold none, and encoding fails with ``TooLong``
     for a value that leaves no room for it. Under
     ``missing-terminator:fill-allocation`` the string runs to the end of
     those bytes, and a value that fills them is written without a
     terminator, as tcs-xtce 0 read it; ``missing-terminator:tcsxtce-0``
     and ``all:tcsxtce-0`` give it too. With a size of 3 bytes, the bytes
     ``41 42 43`` are refused under one and ``ABC`` under the other; ``41 42
     00`` is ``AB`` under both. Both readings are tcs-xtce's own, applied
     alike in the generated Rust, C and Python and in the run-time codec.

     A string bounded by its ``maxSizeInBits`` alone is read until its
     terminator, and decoding fails with ``TooLong`` where it passes that
     bound first, under either reading. A ``Fixed`` size with a
     ``TerminationChar`` is not this issue: the string may fill it, as the
     Element Description says it "may be shorter" than its size
     (660.1-G-2, 4.3.2.2.5.5.5, p. 4-29). Under
     ``string-size-includes:counted-apart`` the terminator always follows
     the size the string is given, and decoding fails with
     ``Unterminated`` where it isn't there, under either reading.

     Refusing the document isn't offered, so ``missing-terminator`` has no
     ``reject``, an exception the user approved to the rule that the most
     restrictive reading is the default: only a packet or a value without
     the terminator relies on the point, which the default refuses when it
     comes.

118. .. _reading-undefined-118:

     **Spline points out of raw order, or two at one raw value**
     (`undefined 118`_). By default tcs-xtce refuses as unsupported a
     ``SplineCalibrator`` whose points aren't in increasing order of raw
     value as the document gives them, naming the calibrator and the two
     points where the order breaks (``--resolve-open
     spline-point-order:reject``). Under ``spline-point-order:sort``,
     tcs-xtce 0's reading, the points are sorted by raw value, each
     point's own ``order`` moving with it, and two points at one raw
     value are refused as unsupported, naming ``spline-point-order:step``;
     ``spline-point-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
     Under ``spline-point-order:step`` the points are sorted so, and of
     two at one raw value, the later in the document applies from that
     raw value on: points (0, 0), (10, 5), (10, 20) and (20, 30) of order
     1 give raw 9 the value 4.5 and raw 10 the value 20. Such a spline
     can't be inverted, so encoding a value through it fails with
     ``NotInvertible``. ``step`` reads such a step only in a spline whose
     segments are all of order 0 or all of order 1, and not at an end of
     the points where a raw value outside them has a value
     (``extrapolate``, or ``spline-outside:clamp``), as nothing says
     which of the two points that end is; those are refused as
     unsupported. Both readings are tcs-xtce's own, applied alike in the
     generated Rust, C and Python and in the run-time codec.

124. .. _reading-undefined-124:

     **The characters of a value shown by its NumberFormat**
     (`undefined 124`_). By default tcs-xtce refuses as unsupported a
     type whose text can show a fraction, more than three integer digits
     with ``showThousandsGrouping``, or digits in a ``numberBase`` other
     than ``Decimal``, and refuses with ``Unformattable`` a NaN or an
     infinity where it is shown (``--resolve-open
     number-format-symbols:reject``). Under ``period-comma-lower`` a
     period separates the fraction, a comma each group of three integer
     digits in base 10, zeros padded to ``minimumIntegerDigits``
     included (42 with five digits is ``00,042``), NaN shows as ``NaN``
     and the infinities as ``INF`` and ``-INF``, with no prefix or
     suffix, as XML Schema's ``double`` writes them, hexadecimal digits
     from 10 to 15 are ``a`` to ``f``, and no mark of the base, such as
     ``0x``, shows beside the prefix. Grouping in another base isn't
     supported. The reading is tcs-xtce's own, applied alike in the
     generated Rust, C and Python and in the run-time codec.

125. .. _reading-undefined-125:

     **How scientific and engineering notation are written**
     (`undefined 125`_). By default tcs-xtce refuses as unsupported a
     type whose ``NumberFormat`` has a ``scientific`` or ``engineering``
     notation (``--resolve-open number-format-exponent:reject``). Under
     ``e-notation`` it is written as Java's ``DecimalFormat`` writes it:
     the digits, then ``E``, then the power of ten, with a ``-`` before a
     negative power and nothing before a positive one, and no padding,
     so that 12300 is ``1.23E4``, 0.00123 is ``1.23E-3`` and zero is
     ``0E0``. In scientific notation there are ``minimumIntegerDigits``
     integer digits, as in Java, so that 0.00123 with 2 is ``12.3E-4``;
     in engineering notation the power is a multiple of three, with one
     to three integer digits, so that 12345 is ``12.345E3``. The digits
     after the first integer digits are the fraction, shown and rounded
     as ``minimumFractionDigits``, ``maximumFractionDigits`` and the
     other readings say; a carry may raise the power, so that 9.96 with
     one fraction digit is ``1E1``. ``showThousandsGrouping`` and
     ``maximumIntegerDigits`` apply to the integer digits before the
     ``E`` as they do in normal notation, so that 12345678 with four
     integer digits and grouping is ``1,234.5678E4``. Scientific notation with a
     ``minimumIntegerDigits`` of 0, engineering notation with a
     ``minimumIntegerDigits`` other than 1 or with a
     ``maximumFractionDigits``, and either in another base aren't
     supported (see `Not implemented`_). The reading follows Java's
     ``DecimalFormat``, applied alike in the generated Rust, C and
     Python and in the run-time codec.

126. .. _reading-undefined-126:

     **The prefix and suffix of zero** (`undefined 126`_). By default
     tcs-xtce refuses as unsupported a type whose values can be zero
     where its ``NumberFormat`` has a ``positivePrefix`` or
     ``positiveSuffix``, and refuses with ``Unformattable`` negative
     zero, and a negative float shown as zero once rounded, where it has
     any prefix or suffix, the default ``negativePrefix`` of ``-``
     included (``--resolve-open number-format-zero:reject``). Under
     ``by-sign`` zero takes the positive prefix and suffix, so that with
     a ``positivePrefix`` of ``+`` it is ``+0``, and negative zero takes
     the negative ones, so that -0.0, and -0.25 with no fraction digits,
     are ``-0``. The reading is tcs-xtce's own, applied alike in the
     generated Rust, C and Python and in the run-time codec.

Containers and streams
~~~~~~~~~~~~~~~~~~~~~~

24. .. _reading-undefined-24:

    **Which derived container a packet is** (`undefined 24`_). By default
    (``--resolve-open derived-match:reject``) tcs-xtce refuses, as
    unsupported, a container derived from one whose criteria may hold
    together with those of another derived from the same one before it:
    the readings below differ there. Two sets of criteria are known not to
    hold together where their comparisons of some one value with
    constants leave no value that meets them all: ``== 1`` and ``== 2``,
    ``> 10`` and ``<= 10``, ``== 5`` and ``> 10``, ``< 3`` and ``>= 3``,
    ``== 4`` and ``!= 4``, or ranges that don't overlap, such as ``>= 1``
    and ``<= 5`` in one ``ComparisonList`` and ``>= 6`` in the other.
    Values are ordered as decoding compares them: integers and floats by
    their numeric value, exactly, strings and binary data byte by byte,
    and false before true; a value compared with no constant, such as a
    comparison of two parameters or a custom algorithm, may hold of any
    packet. tcs-xtce assumes nothing of the values between two constants,
    so ``> 1`` and ``< 2`` are refused even of an integer, and refuses
    whatever it can't show to be exclusive. A set holding where one of
    several alternatives does (``ORedConditions``) is exclusive with
    another where every alternative is. Under
    ``forward-condition:decode-then-test`` (`reading-contradictory-17`_),
    criteria comparing each container's own entries count two entries as
    one value where each lies the same number of bits after the base's
    entries, after entries of a fixed size, with the same type: the two
    then read the same bits the same way. An entry at another place, of
    another type, or after one whose size varies, counts as a different
    value. This is the test ``context-alarms:reject`` uses too. One with
    no criteria may hold with any.

    ``first``, tcs-xtce 0's reading, tries the containers derived from one
    in document order (with several documents, in the order they are
    given) and takes the first whose criteria hold. If that one is
    abstract and none derived from it matches, decoding fails with
    ``NoMatch`` rather than trying the next. ``runtime-error`` tests the
    criteria of all of them first, and decoding fails with ``Ambiguous``
    where more than one hold; otherwise it reads as ``first``. Both are
    tcs-xtce's own readings: the specification and the schema call the
    containers an unordered set, and the Element Description leaves the
    order of evaluation to the implementer (660.1-G-2, 5.5, p. 5-15).

    ``most-derived`` takes the packet to be the container reached through
    the most derivations from the one decoded whose criteria, and those of
    each container on the way to it, hold: the most specific of the
    subtypes the criteria identify (XTCE 1.3, 6.1.2.3.1, p. 9, "a
    constraint to identify a SequenceContainer subtype from its
    BaseContainer"), a reading of tcs-xtce's own. Each container derived
    from the one decoded, and each derived from those in turn, is tried
    with its own entries decoded, and the reader goes back to where it
    was after each; then the entries of the containers on the way to the
    one taken are decoded again. Where two that are equally deep hold and
    none deeper does, decoding fails with ``Ambiguous``; where none
    holds, the container decoded is the packet, or decoding fails with
    ``NoMatch`` if it is abstract. Only a concrete container is taken: an
    abstract one whose criteria hold, with none derived from it that
    does, is passed over, as an abstract container is never a packet
    (660.1-G-2, 4.3.4.9.5.2 e, p. 4-152), unless ``--resolve-open
    abstract-packet:pack`` makes it one (see `reading-contradictory-61`_).
    Every container is tried, so a
    packet too short for the entries of any of them fails with
    ``Truncated`` (and the like), even where another container fits it:
    which of the two is meant hasn't been decided, and this, the
    restrictive one, is the reading until it is. The generated code
    allocates nothing to try a container: the reader's state is copied,
    and the values decoded are kept in locals that end with the block.

    The ``Message``\ s on a container are tried after the containers
    derived from it under every reading, and aren't compared with them;
    under ``most-derived``, those on the container taken.

    Encoding is the same under every reading: the program names the
    container or meta-command, and its criteria fix or check the values,
    as without derivations. A packet encoded may decode as another,
    under ``first`` or ``most-derived``, or fail with ``Ambiguous`` under
    ``runtime-error`` or ``most-derived``, where the criteria of others
    hold for it too.
25. .. _reading-undefined-25:

    **What an error check covers** (`undefined 25`_). Under
    ``--resolve-open check-span:to-field``, tcs-xtce 0's reading: with
    ``reference="start"``, from ``bitsFromReference`` bits after the
    container's start to the field, or to the container's end if the
    field comes before them; with ``reference="end"``, from the
    container's start to ``bitsFromReference`` bits before its end (see
    Error detection under `Supported XTCE`_). With ``reference="end"``,
    those bits take in the field itself wherever the field, with what may
    follow it, may be more than the container's last
    ``bitsFromReference`` bits. Encoding would then compute the check with
    the field still zero, and decoding with its value in place, so that
    tcs-xtce couldn't read the packets it writes; ``to-field`` refuses
    such a check as unsupported, naming ``exclude-field``, which leaves
    the field out. tcs-xtce 0 took it, and its packets failed their own
    check.

    Under ``check-span:exclude-field``, the bits run to the container's
    end and leave out the field's own: with ``reference="start"``, from
    ``bitsFromReference`` bits after the container's start; with
    ``reference="end"``, from the container's start. The bits after the
    field follow those before it as though it weren't there. Its source
    is the Element Description's rule for a parity in an encoding
    (660.1-G-2, 4.3.2.2.5.3, p. 4-25), which "calculates from the location
    (reference, bitsFromReference) to the last bit of the item, not
    including the parity bit itself", and makes a CRC's reference
    "similar". Read literally with ``reference="end"``, it would count
    back ``bitsFromReference`` bits from the end and run from there to the
    end: a CRC in a container's last 16 bits, with a
    ``bitsFromReference`` of 16, would cover only its own bits, and so,
    leaving them out, nothing. That literal reading isn't taken, as it
    would usually cover nothing; with ``reference="end"`` the bits are the whole
    container, less the field. A check this reading gives bits on both
    sides of its field is refused as unsupported where tcs-xtce can't
    take them (see `Limitations`_): a custom checksum, a field split into
    segments or in transformed data, and a check whose bits hold another
    check's field after its own. Where the two readings give the same
    bits, a check is taken as under ``to-field``.

    By default tcs-xtce refuses as unsupported a check the readings may
    give different bits (``--resolve-open check-span:reject``): with
    ``reference="start"``, one whose field may have bits after it in the
    container the check covers, which ``to-field`` leaves out and
    ``exclude-field`` takes in; with ``reference="end"``, one whose field
    isn't surely the container's last ``bitsFromReference`` bits, where
    the bits up to ``bitsFromReference`` bits before the end and those to
    the end less the field part. A packet ends with its last byte, so
    padding to it, after a packet whose bits may not fill its last byte,
    counts as bits after the field. A field last in its container, with
    ``reference="end"`` a ``bitsFromReference`` of its size, is taken. The
    reading of tcs-xtce 0 is ``check-span:to-field``, which
    ``check-span:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    Counting the field's bits as zeros, as the IPv4, UDP and TCP
    checksums do (RFC 791, RFC 768, RFC 793), isn't offered yet: no XTCE
    document mentions it (see `Not implemented`_).
26. .. _reading-undefined-26:

    **A check value of another size than its field** (`undefined 26`_).
    By default tcs-xtce refuses a CRC's or checksum's field that is larger
    or smaller than its value as unsupported (``--resolve-open
    check-size:reject``). ``check-size:low-bits`` holds the value's low
    bits in the field: a smaller value with zeros above it, and a larger
    one cut to the field's size, as CRC tools hold a truncated CRC, and
    a decoded field is checked against those bits of the value computed.
    It is tcs-xtce's own reading. Decoding a field larger than its value
    needs the field's bits above the value to be zero, as encoding writes
    them (``zero-above`` behaviour): a field with any of them set fails
    with ``BadChecksum``, as one whose low bits differ from the value
    does. Checking the low bits alone, leaving those above free, isn't
    offered, as no document needs it: a protocol that packs other data
    above a check would give that data a field of its own. ``check-size:tcsxtce-0`` and
    ``all:tcsxtce-0`` give tcs-xtce 0's behaviour exactly: ``low-bits``
    for a smaller value, and a refusal, as unsupported, of a larger one,
    as tcs-xtce 0 refused it; ``check-size:low-bits`` takes it.
27. .. _reading-undefined-27:

    **Checks on a transformed container** (`undefined 27`_). tcs-xtce: the
    bytes before the transform, its entries (``--resolve-open
    transform-check:before``, the default, as tcs-xtce has always read
    it); ``transform-check:reject`` rejects such a check. It holds for a
    packet, an included container and each copy of a repeated one alike
    (see `reading-undefined-31`_ for the copies).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open transform-check:reject``); the reading above
    is ``transform-check:before``, which ``transform-check:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
28. .. _reading-undefined-28:

    ``containerEnd`` **in a container whose size varies**
    (`undefined 28`_). tcs-xtce: where the data ends; the entry must be the
    packet's last (see Locations under `Supported XTCE`_), as where the
    packet ends when it is encoded isn't said for one that other entries
    follow. An entry whose size only decoding it tells, such as a
    terminated string, is refused from either kind of end, as the Green
    Book makes ``containerEnd`` depend on "a known fixed size or range"
    and nothing gives its start; so is an entry located from the end of an
    included container whose size only its entries give. ``--resolve-open
    end-not-last:fit``, ``end-self-sized:after-previous`` and
    ``end-unsized-container:packet-end`` read each of these instead (see
    `Resolving open issues: --resolve-open`_). Though
    ``nextEntry`` is proposed for deprecation, tcs-xtce still reads it,
    with a warning, and refuses it with no entry after it, which is an
    issue; an entry before the next whose size varies is
    `undefined 55`_.
29. .. _reading-undefined-29:

    **What a stream's settings mean** (`undefined 29`_). tcs-xtce inverts
    the levels before decoding, starts NRZ at level 0, takes a flag as
    ``flagSizeInBits`` ones with a zero on each side (HDLC's, for 6) and
    removes the bit stuffed after ``flagSizeInBits - 1`` ones, takes a 1 in
    the mask as "compare", and counts a frame in bits. A flag of 1 bit is
    rejected (``--resolve-open short-flag:reject``, its only resolution):
    no reasonable reading exists, as a bit stuffed after no ones would
    follow every bit, and XTCE gives no other pattern for the flag.
30. .. _reading-undefined-30:

    **Transforms on data that isn't whole bytes** (`undefined 30`_).
    tcs-xtce rejects a transform in a container whose ``SizeInBits`` isn't
    whole bytes, and in an included or repeated container without one
    (``--resolve-open transform-size:reject``), and on data that may not
    start on a byte boundary (``transform-start:reject``); each is the
    only resolution. A reading of either would cost too much: transform
    algorithms take and give bytes, so one would have to say where in the
    bytes the other bits go and how many bytes an unsized container takes
    on the wire, and give the application's transform functions, in
    every language, a way to take and give bits. tcs-xtce also refuses as
    unsupported transformed binary data that isn't whole bytes
    (``--resolve-open transform-bits:reject``, its only resolution), for
    the same reason, and transformed binary data whose ``bitOrder`` is
    ``leastSignificantBitFirst`` (``--resolve-open
    transform-bit-order:reject``, its only resolution), as nothing says
    whether the algorithm takes each byte as sent or with its bits
    reversed. A reading of the second would cost too much: every
    language's runtime would have to reverse the bits of each byte given
    to and taken from the application's transform functions.
31. .. _reading-undefined-31:

    **Checksums repeated, compared or assigned** (`undefined 31`_).
    tcs-xtce rejects a ``RepeatEntry`` on a checksum field
    (``--resolve-open repeated-check-field:reject``, its only
    resolution): no reasonable reading exists, as a check gives one value
    and nothing says which copy holds it or what the others hold. A check
    in a repeated container is rejected by default
    (``repeated-check:reject``); ``repeated-check:each-copy`` checks each
    copy on its own, as a transformed repeated container is transformed
    copy by copy: the container's own checks and its bases' cover the
    copy, and an included container's that container, each copy's field
    holding its own value. tcs-xtce refuses a criterion on a checksum
    field by default (``--resolve-open check-criteria:reject``), naming
    the issue. ``check-criteria:computed`` reads it on the value the check
    computes: decoding checks it once the check is verified, so a packet
    whose check fails gives ``BadChecksum``, not ``Mismatch`` or
    ``NoMatch``; encoding computes the check, writes it, and then checks
    the criterion, failing with ``Mismatch`` if it doesn't hold. That
    covers a derived container's ``RestrictionCriteria`` when no entry
    follows it, as the demo's ``ChkFive`` is a ``ChkBase`` whose checksum
    is 5, and the ``RestrictionCriteria`` of an included container, as
    ``ChkQ``'s ``ChkTail`` requires its ``ChkSum2`` to be 5. A criterion
    that decides which entries the packet holds, an ``IncludeCondition``
    or a derived container's ``RestrictionCriteria`` with entries after
    it, is refused under both readings (see Limitations). An argument
    assignment can't name a checksum field, which is always a parameter.
32. .. _reading-undefined-32:

    **A check in a transformed container that covers bytes after it**
    (`undefined 32`_). tcs-xtce rejects a check on a field in a
    transformed container whose size on the wire varies, whose bits may
    start after the container (``--resolve-open
    check-after-transform:reject``, its only resolution). A reading would
    cost too much: where the bits start depends on the container's size
    on the wire, known only once it is transformed, so encoding would have
    to transform the container, place the check's bits, compute the check
    into the container's bytes and transform them again, with the size
    allowed to change between the two.
33. .. _reading-undefined-33:

    **An enumeration or integer that chooses an indirect entry**
    (`undefined 33`_). tcs-xtce takes an enumeration's label as the name or
    alias, a label that names no parameter being an issue, and matches an
    integer's decimal text against the names, or aliases, that are integer
    texts. A boolean is refused by default (``--resolve-open
    indirect-boolean:reject``), naming the issue;
    ``indirect-boolean:string`` takes its ``oneStringValue`` or
    ``zeroStringValue`` as the name or alias, as an enumeration's label,
    and one that names no parameter is an issue. A float, binary data, a
    time, an array or an aggregate is an issue, as none of them can be a
    parameter's name or alias.
34. .. _reading-undefined-34:

    **Comparing a value that may be absent** (`undefined 34`_). By
    default tcs-xtce refuses a comparison of a value that may be absent,
    with a constant or with another value of the packet, as unsupported
    (``--resolve-open absent-compare:reject``), naming the issue.
    ``absent-compare:absent-lowest`` compares as C++'s ``std::optional`` does,
    an absent value below any value and equal to another absent one, and
    ``absent-compare:false`` makes any such comparison false, as SQL's
    ``NULL`` does, ``!=`` too. Under either, the raw text of a boolean
    that may be absent isn't compared with another value. Both are
    tcs-xtce's own readings, after those languages.
    ``absent-compare:tcsxtce-0`` and ``all:tcsxtce-0`` read a comparison
    with a constant as ``absent-lowest`` does, and refuse one with another
    value, as tcs-xtce 0 did.
35. .. _reading-undefined-35:

    **Moved to contradictory 79** (`undefined 35`_). See
    `reading-contradictory-79`_.
36. .. _reading-undefined-36:

    **How a received command is recognised** (`undefined 36`_). Argument
    assignments and ``==`` criteria choose a command among those derived
    from one; one with neither matches any packet its base matches. Where
    more than one may match, ``--resolve-open derived-match`` reads it as
    for containers (`reading-undefined-24`_): ``reject``, the default,
    refuses the later command, ``first``, tcs-xtce 0's reading, takes the
    first in document order, ``runtime-error`` fails with ``Ambiguous``,
    and ``most-derived`` takes the one reached through the most
    derivations. Under ``most-derived`` a concrete meta-command is taken
    only where its own assignments hold too, including those a
    meta-command derived from it replaces.
37. .. _reading-undefined-37:

    **What an initialValue gives** (`undefined 37`_). XTCE says only
    that an ``initialValue`` is the value a parameter or argument starts
    with, the argument's or parameter's own taking precedence over its
    type's. That a value the application sets replaces it is settled by
    that, and needs no option; how a boolean ``initialValue`` written
    ``true`` or ``1`` is read is ``boolean-values``' point
    (`reading-ambiguous-8`_). Three points are left open, each with an
    option of its own.

    *An argument with no value* (``argument-no-value``). tcs-xtce: a
    field starts with its ``initialValue`` and is sent so until the
    application sets it; one with no ``initialValue`` starts zero (or
    empty) in the generated code, which sends it so (see Initial values
    under `Supported XTCE`_), a reading of tcs-xtce's own: XTCE never
    says that an argument with no value is sent, nor that a command
    can't be sent without one. The run-time codec's ``Store`` starts
    such an argument zero (or empty) too, and packs it so: each of its
    values outside an array, an array no element of which is set being
    packed empty, as the generated code starts it. Packing checks that
    zero as it checks any value, so one its type doesn't allow, such as
    a zero outside its valid range, fails as such a value does.
    ``argument-no-value:tcsxtce-0`` and ``all:tcsxtce-0`` give the
    reading too, but there the run-time codec refuses to pack such an
    argument with ``Unset`` until it is set, as tcs-xtce 0 did. The
    readings differ on an argument a concrete meta-command sends, which
    the application sets, that has no starting value: neither its own
    ``initialValue`` nor its type's (for an aggregate, each member's;
    for an array whose count another value gives, its own), and that no
    ``ArgumentAssignment`` or ``==`` criterion fixes. An array of a fixed
    size whose elements have no starting value starts empty, which
    encoding refuses whatever the reading, and so isn't refused.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open argument-no-value:reject``), with the
    meta-command and those derived from it; the reading above is
    ``argument-no-value:zero``, which ``argument-no-value:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. A third reading, ``runtime-error``, is
    planned: encoding, in the generated code as in the run-time codec,
    would fail for an argument the application never set. It needs a
    record, in each language, of which values were set, and isn't built
    yet.

    *A parameter a packet leaves out* (``absent-initial``). XTCE doesn't
    say what a packet gives a parameter with an ``initialValue`` that it
    leaves out: an entry whose ``IncludeCondition`` doesn't hold, one in
    a container included under such a condition, or an alternative an
    indirect entry doesn't choose. tcs-xtce: the packet gives it no
    value, as it gives any value it leaves out, so it has no alarm level
    and the generated code's field is empty (``None`` in Rust); the
    ``initialValue`` is only the value it starts with before anything is
    set. The run-time codec's ``Store``, a table of current values,
    keeps the value it had, as it does for any value a packet leaves
    out: the one the last packet that held it gave, or its
    ``initialValue`` if none has. The readings differ on a parameter
    with a starting value, its own ``initialValue``, its type's, or its
    members' or elements', in such an entry.

    By default tcs-xtce refuses a container or meta-command that holds
    such a parameter as unsupported (``--resolve-open
    absent-initial:reject``), with those derived from it; the reading
    above is ``absent-initial:absent``, which
    ``absent-initial:tcsxtce-0`` and ``all:tcsxtce-0`` give too. Two more
    readings are planned: ``initial-value``, the packet giving such a
    parameter its ``initialValue``, and ``last-value``, the packet giving
    it the value from the last packet that held it, or its
    ``initialValue`` if none has. Neither is built yet: what the
    packet's later entries read of it, what encoding does with the value
    decoding gave, and, for ``last-value``, where the generated code
    would keep values from one packet to the next, which it doesn't do
    now, are still open.

    *A base's initialValue against an assignment*
    (``assignment-initial``). A meta-command derived from another may
    give an argument of its base a value with an ``ArgumentAssignment``
    other than the one the argument starts with, its own
    ``initialValue`` or its type's. XTCE doesn't say whether the
    assignment fixes the value, the ``initialValue`` being only where it
    starts, or whether the two disagree. tcs-xtce: the assignment fixes
    the value, which the derived meta-command sends; a value the
    application sets for the argument must still be the assigned one.
    tcs-xtce 0's generated code read it so; its run-time codec refused
    to pack such a command, saying, for example, that ``/Sat/Base#K is
    0, but /Sat/D requires K = 7``, until the application set the
    assigned value. The readings differ only where the two values
    differ; an assignment of the value the argument starts with is
    taken.

    By default tcs-xtce refuses such a meta-command as unsupported
    (``--resolve-open assignment-initial:reject``), with those derived
    from it; the reading above is
    ``assignment-initial:assignment-wins``, which
    ``assignment-initial:tcsxtce-0`` and ``all:tcsxtce-0`` give too, but
    there the run-time codec refuses to pack the ``initialValue``
    against the assignment, as tcs-xtce 0 did.
38. .. _reading-undefined-38:

    **Criteria other than** ``==`` **on a command** (`undefined 38`_).
    tcs-xtce: an ``==`` comparison with a constant that a
    ``RestrictionCriteria`` in commanding ANDs fixes the value, whether its
    ``BaseContainer`` is a base meta-command's container or a
    ``CommandContainerSet`` or telemetry container that a command extends
    or includes; other criteria leave the value a field, which decoding and
    encoding check, a reading of tcs-xtce's own: the Element Description
    (4.4.5.2.4.8, p. 4-168) has the system work out values that make the
    criteria true, which for anything but an ``==`` with a constant is no
    one value. The readings differ on any other criterion: another
    operator, an ``==`` on a member or element, on a raw value or with
    another value, ``ORedConditions``, a ``BooleanExpression`` or a
    ``CustomAlgorithm``; one on a checksum field is read as
    ``check-criteria`` says.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open command-criteria:reject``); the reading
    above is ``command-criteria:checked``, which
    ``command-criteria:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
39. .. _reading-undefined-39:

    **Assignments in an included container** (`undefined 39`_). tcs-xtce
    reads what XTCE leaves unstated so:

    * a copy is plain only when no ``IncludeCondition`` or
      ``RepeatEntry`` encloses it, at any depth of inclusion;
    * otherwise the innermost enclosing kind decides whether it is
      conditional or repeated;
    * the whole ``BaseMetaCommand`` chain of the included meta-command
      supplies the assignments, the most derived winning;
    * a meta-command that includes another's container can't assign the
      included container's arguments.

    Then, with ``--resolve-open included-assignment:checked``, a plain
    copy's assigned values are written by the codec, as the command's
    own are; a conditional or repeated copy's are values the application
    sets, which decoding and encoding check, and which the run-time codec
    gives slots of their own, named through the includes as
    docs/runtime-codec-design.rst describes. With
    ``--resolve-open included-assignment:fixed``, every copy's are
    written by the codec and checked when decoding, and are no fields:
    a conditional copy's when its condition holds, each repeated copy's
    in every copy. A repeated copy that holds nothing but what it is
    fixed at has nothing to set, and the run-time codec writes as many
    copies as its count says. Both cover argument assignments and ``==``
    restriction criteria with a constant alike. Under ``fixed``, a value
    whose size or count a fixed value gives has the size that value
    gives, the same in every copy: an array a fixed count, a string or
    binary value a fixed size. A fixed value that gives no size the
    value allows -- not a whole, non-negative number of its units, or
    more than its largest -- is refused, naming both values, with or
    without ``--skip-unsupported`` (see `Issues in the documents`_).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open included-assignment:reject``); the reading
    above is ``included-assignment:checked``, which
    ``included-assignment:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

51. .. _reading-undefined-51:

    **The CRC's** ``direction`` (`undefined 51`_). tcs-xtce:
    ``direction="leastSignificantBitFirst"`` reflects the data too, so
    with ``reflectData`` the two together cancel (see Error detection
    under `Supported XTCE`_, and `ambiguous 11`_); ``--resolve-open
    crc-direction`` chooses otherwise. Under ``direction-wins`` only a
    ``direction`` written in the document decides; the schema's default,
    ``mostSignificantBitFirst``, doesn't count as given, so a CRC with
    ``reflectData="true"`` and no ``direction`` reflects its data, as it
    does under every reading, and ``reject`` takes it. Counting the
    default isn't offered: ``reflectData`` would then never matter under
    ``direction-wins``, and a reading under which an attribute the schema
    gives can never matter isn't a reasonable one.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open crc-direction:reject``); the reading above is
    ``crc-direction:cancel``, which ``crc-direction:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

55. .. _reading-undefined-55:

    ``nextEntry`` **before an entry whose size varies**
    (`undefined 55`_). tcs-xtce follows the Element Description's "known
    fixed size or range": where the next entry is placed from its
    container's start or end, an entry whose size values decoded before
    it give goes back that size from it, an included container or
    segment as well as a value. One whose size only decoding it tells is
    refused; ``--resolve-open next-self-sized:after-previous`` reads it
    after the entry before it, and it must end by the place the location
    gives (see Locations under `Supported XTCE`_). Where the next entry
    is placed from the entry before it, nothing goes back: the distance
    is the gap between them, and the entry is read after the one before
    it whatever its size, so both readings read it alike and none is
    refused.

64. .. _reading-undefined-64:

    **The** ``initialValue`` **of a repeated parameter or argument**
    (`undefined 64`_). By default, tcs-xtce refuses an entry with a
    ``RepeatEntry`` whose parameter or argument has an ``initialValue``,
    its own or its type's, as unsupported; a ``Count`` of 1, which XTCE says
    is no repetition, is not refused. ``--resolve-open
    repeat-initial:each`` starts every copy with the ``initialValue``: a
    fixed ``Count`` gives that many copies. Where another value gives
    the ``Count``, the copies follow ``initial-array-count``
    (`reading-undefined-62`_): refused under its ``reject``, and under
    its ``current`` as many as that value's own ``initialValue`` gives,
    even where encoding computes the count from the copies, each the
    repeated ``initialValue`` rather than its type's.

    The same holds of a ``ContainerRefEntry`` with a ``RepeatEntry``
    whose container's entries hold parameters or arguments with an
    ``initialValue``, their own or their types'. By default the document
    is refused, naming the container and the values each copy holds that
    have one; it used to be read, and its copies started empty, so
    encoding a packet or command whose program set none of a copy's
    values failed with ``BadSize``. Under ``repeat-initial:each`` every
    copy starts with those values' ``initialValue``\ s, and those with
    none start unset, as do those an ``IncludeCondition`` makes optional
    and those an assignment fixes; a value the program sets replaces the
    one a copy starts with. A ``Count`` of 1 is no repetition: the one
    copy starts with them under either reading. This applies alike in the
    run-time codec and in the generated Rust, C and Python.

66. .. _reading-undefined-66:

    **The** ``initialValue`` **of an entry that holds part of an array**
    (`undefined 66`_). By default, tcs-xtce refuses an
    ``ArrayParameterRefEntry`` or ``ArrayArgumentRefEntry`` whose
    ``DimensionList`` gives less than the whole array, where the
    parameter or argument has an ``initialValue``, its own or its
    type's, as unsupported. ``--resolve-open subset-initial:indices`` starts
    the part with the ``initialValue``'s elements at the part's indices,
    in the array type's index space: elements 1 to 2 of ``[1, 2, 3, 4]``
    give ``[2, 3]``; with several dimensions, the same in each, the last
    index fastest, as the part's elements are laid out. Where another
    value gives the part's ``EndingIndex``, the part follows
    ``initial-array-count`` (`reading-undefined-62`_): refused under its
    ``reject``, and under its ``current`` as many elements as that
    value's own ``initialValue`` gives, refused if that reaches past the
    array's end. Under ``repeat-initial:each`` (`reading-undefined-64`_)
    each copy of a repeated part starts with the part's elements; a
    repeated part whose size another value gives is refused, as is a
    part of an array whose own size another value gives. A
    ``DimensionList`` of the whole array, which XTCE says is not a
    subset, keeps the ``initialValue`` under either reading.

74. .. _reading-undefined-74:

    **An outside check on a field in a transformed container**
    (`undefined 74`_). tcs-xtce rejects such a check whose bits run, or
    may run, into the container (``--resolve-open
    check-into-transform:reject``, its only resolution). Covering the
    container's bytes on the wire has no reasonable reading, as they hold
    the field's own value once transformed, so the check would change as
    its value is written; and a reading covering its bytes before the
    transform would cost too much: decoding and encoding would have to
    keep those bytes beside the ones on the wire, and check a run of bits
    made of both, in every language. A check that covers bytes before or
    after the container only is read (see Transform algorithms under `Supported XTCE`_).

75. .. _reading-undefined-75:

    **A checksum field that isn't a plain unsigned integer**
    (`undefined 75`_). tcs-xtce refuses a checksum field that isn't an
    uncalibrated unsigned binary integer, big or little endian in whole
    bytes, most significant bit first, by default (``--resolve-open
    check-field:reject``), naming the issue. ``check-field:raw-bits`` holds the
    check in the field's raw bits: an unsigned integer of the field's size
    in its byte order, its calibrator, signedness, BCD and kind left aside,
    so the run-time codec gives the field's value as those bits. A field
    with no ``IntegerDataEncoding``, or with alarms, is still refused, and
    so is one sent least significant bit first, or little-endian in part of
    a byte (see `Limitations`_).

76. .. _reading-undefined-76:

    **An indirect entry that chooses a checksum field** (`undefined 76`_).
    tcs-xtce refuses it (``--resolve-open indirect-checksum:reject``, its
    only resolution), naming the issue: no reading is reasonable, as the
    check would cover a packet whose layout only the selector, decoded
    first, gives, and nothing says when it is computed.

83. .. _reading-undefined-83:

    **A checksum field split into segments** (`undefined 83`_). By
    default, tcs-xtce refuses one (``--resolve-open
    segmented-check:reject``), naming the issue.
    ``segmented-check:first-segment`` takes the field's first segment in
    the packet as its place: a check with ``reference="start"`` covers
    the bits from the container's start to that segment, which leaves
    every segment out, as ``check-span:to-field`` reads where a check
    stops (`reading-undefined-25`_; bits after the first segment make
    ``check-span:reject`` refuse it, and ``exclude-field`` refuses it as
    unsupported), and the value is assembled from the segments as
    any segmented value is, by ``segment-order``. Encoding computes it
    once the packet is written and puts each part in its segment;
    decoding checks the value assembled. Other forms are refused as
    unsupported (see `Limitations`_).

    The reading above is ``segmented-check:first-segment``;
    ``segmented-check:tcsxtce-0`` and ``all:tcsxtce-0`` give the default,
    ``segmented-check:reject``.

84. .. _reading-undefined-84:

    **A stream fed from two places** (`undefined 84`_). tcs-xtce refuses
    a stream that two others feed, through a ``StreamRef``, a
    ``CustomStream``'s ``decodedStreamRef`` or its ``encodedStreamRef``,
    as unsupported (``--resolve-open stream-sources:reject``, its only
    resolution), and the streams it feeds with it; two paths to one
    stream aren't a loop. No reading is reasonable, as nothing says how
    the bytes of two sources would combine. To work around it, have the
    ``CustomStream`` decode into a stream of its own, a copy of the other
    with another name, so that each stream has one source.

87. .. _reading-undefined-87:

    **The repeats of a segment entry with an order** (`undefined 87`_).
    By default tcs-xtce refuses as unsupported a parameter's segment
    entry with an ``order`` attribute that a ``RepeatEntry`` repeats a
    fixed number of times, more than once (``--resolve-open
    segment-repeat-order:reject``), and so is such an entry of a
    container that the entry list holds the whole of, which is put back
    together (see Segments under `Supported XTCE`_). Other segments of a
    container, a stream's, and a parameter's under an ``IncludeCondition``
    or repeated a number of times another value gives, are fields of
    their own, which the ``order`` only names, so the readings don't
    differ for them. Under
    ``segment-repeat-order:count-up``, tcs-xtce 0's reading, an
    ``order`` of N numbers the entry's first repeat, and the rest are
    N + 1 and on, so no other entry of the value may have those orders;
    ``segment-repeat-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it
    too. Under ``segment-repeat-order:same`` every repeat is the part
    numbered N, the repeats one after another in the order the packet
    holds them, so another entry may have the order N + 1. Both are
    tcs-xtce's own readings; the fields are named N, N + 1 and on under
    either.

88. .. _reading-undefined-88:

    **A checksum field as an algorithm's input** (`undefined 88`_). A
    checksum field's value is computed only once the packet is written,
    after any transform algorithm or checksum that takes it as an input
    has run, and XTCE doesn't say whether such an input is the checksum
    received or the one about to be computed. By default tcs-xtce
    refuses a ``Checksum``'s ``InputAlgorithm``, or a
    ``FromBinaryTransformAlgorithm`` or ``ToBinaryTransformAlgorithm``,
    given a checksum field of the packet as an input, as unsupported
    (``--resolve-open checksum-input:reject``); ``checksum-input:tcsxtce-0``
    and ``all:tcsxtce-0`` give that too, as tcs-xtce 0 refused it. Under
    ``checksum-input:received``, decoding gives the algorithm the value
    received, and encoding the packet fails with ``Missing``, naming the
    field, in the generated code of every language and in the run-time
    codec, as there is no value to give it before the packet is written.
    It is tcs-xtce's own reading.

97. .. _reading-undefined-97:

    **A value given for an entry left out** (`undefined 97`_). When a
    packet or command is encoded, an entry whose ``IncludeCondition``
    doesn't hold is left out, and so is every entry inside it, such as
    those of a container it includes. Under ``--resolve-open
    excluded-value:runtime-error``, the default, encoding fails with
    ``Excluded`` (``XTCE_PK_EXCLUDED`` in C), naming the field and why
    it is left out, if a value is given for a field of such an entry: in the
    generated Rust and Python, a field that isn't ``None``; in the
    generated C, one whose ``has_`` flag is set; in the run-time codec, a
    slot the program set, not one unpacking filled. Under
    ``excluded-value:ignore`` the value is dropped, and the packet is
    written without it. A size or count the packet works out, a value
    the packet fixes, and a checksum field are never a value given. Only
    a value that ends up nowhere in the packet is refused: a field that
    another entry of the packet writes, one whose own include conditions
    hold, isn't. With
    ``flag`` 0 and ``extra`` included only where ``flag`` is 1, ``extra``
    given 0xAA makes encoding fail under one, and gives ``flag`` and what
    follows it under the other. Both readings are tcs-xtce's own, applied
    alike in the generated Rust, C and Python and in the run-time codec.

    The same holds for two other constructs that leave out a value
    given, though they aren't ``IncludeCondition`` entries: the
    parameters an ``IndirectParameterRefEntry`` can hold but its
    selecting value didn't choose, and the entries of the containers
    derived from an abstract one that a container includes but that
    weren't chosen, as ``dynamic-match:first`` or ``dynamic-match:overlay``
    chooses them. ``Excluded`` then says which selecting value chose
    which parameter, or which container was chosen instead, or that none
    was. Here too only a value that ends up nowhere in the packet is
    refused: the entries of the abstract container itself are always
    written, and a value that is also written where an alternative taken
    holds it, or by another entry outside the group, isn't refused.

    For all three, in the generated code each entry is a field of its
    own, so a field is never written by another entry, and a value given
    for one left out is always refused. A field is written by two
    entries only in the run-time codec, where the entries of one
    parameter in containers laid over one another
    (``dynamic-match:overlay``) share its slots; there, another entry of
    one parameter in the packet has no slots of its own, and so is a
    field of its own as well.

    Refusing the document isn't offered, so ``excluded-value`` has no
    ``reject``, an exception the user approved to the rule that the most
    restrictive reading is the default: only a value a program gives
    relies on the point, never the document, and refusing it there would
    refuse every ``IncludeCondition``. The default refuses the value when
    it comes.

104. .. _reading-undefined-104:

     **An error check that names no field for its value**
     (`undefined 104`_). A container's ``CRC``, ``Checksum``, ``XOR`` or
     ``Parity`` with no ``parameterRef`` says how a check is computed and
     over which bits, but not which field holds its value. By default
     tcs-xtce refuses the container as unsupported (``--resolve-open
     check-location:reject``), naming the check, the container and the
     issue, in telemetry packets, base and included containers, command
     containers and a command's base containers alike. Under
     ``check-location:ignore`` the packet is read and written without the
     check: decoding verifies nothing and encoding computes nothing for
     it, alike in the generated Rust, C and Python and in the run-time
     codec, and tcs-xtce warns of each such check, naming it and its
     container, when it reads the document; the generated code, which
     can't warn, is the code of the container without the check. The
     XTCE 1.3 schema's note on ``parameterRef``, that it is optional
     because some implementations make and verify these fields by other
     means than their XTCE definition, is the source of that reading.
     tcs-xtce 0 left such a check out too, but with no warning, which
     lost the check unnoticed; ``check-location:tcsxtce-0`` and
     ``all:tcsxtce-0`` take ``ignore``, with the warning. Placing the
     value by a guess, such as in the bits the check covers or the
     container's last bits, isn't offered: no document gives a placement,
     and a wrong one would make wrong packets without a word.

140. .. _reading-undefined-140:

     **The order of several checks** (`undefined 140`_). Where one of a
     container's checks has bits that hold another check's field, the
     value of the first depends on whether the second was computed
     first. By default tcs-xtce refuses such a container as unsupported
     (``--resolve-open check-order:reject``), naming the checks, unless
     the check whose field is held comes before the other both in the
     ``ErrorDetectCorrect`` and in the packet, where every reading gives
     the same values; checks in included containers count as the
     container's. Under ``check-order:field-order``, tcs-xtce 0's
     reading, the checks are computed in the order of their fields in
     the packet, each over the fields of those before it as they will be
     sent; ``check-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
     Under ``check-order:document-order`` they are computed in the order
     the ``ErrorDetectCorrect`` lists them, and under
     ``check-order:as-received`` each over the data as it is sent, the
     checks whose fields others hold computed first. Each reading has
     the limits `Limitations`_ gives, and every document a reading
     accepts gives the same bytes under each reading that accepts it.
     The readings are tcs-xtce's own, applied alike in the generated
     Rust, C and Python and in the run-time codec.

Commands
~~~~~~~~

54. .. _reading-undefined-54:

    **Which SpaceSystem an inherited significance puts at risk**
    (`undefined 54`_). A meta-command's own ``Significance`` without
    ``spaceSystemAtRisk`` puts its own SpaceSystem at risk. One inherited
    from a base meta-command in another SpaceSystem is rejected;
    ``--resolve-open space-system-at-risk:defining`` takes the base's
    SpaceSystem, and ``issuing`` the derived meta-command's. A base in
    the same SpaceSystem needs neither.

57. .. _reading-undefined-57:

    **Inheriting constraints, an Interlock and alarm suspensions**
    (`undefined 57`_). tcs-xtce follows the Element Description's Table
    4-20: a meta-command's transmission constraints come first, then each
    base's in turn; its ``Interlock`` replaces its bases', and it has its
    nearest base's when it gives none; and its alarm suspensions come
    first, each replacing a base's for the same parameter. Source: the
    Element Description's Table 4-20 (4.4.5.2.3.4, pp. 4-164 and 4-165);
    the specification says nothing. ``--resolve-open
    sending-inheritance:base-first`` puts each base's transmission
    constraints first instead, the furthest base's first, then the
    meta-command's own, and inherits the rest as ``inherit`` does. Source:
    the schema, whose ``TransmissionConstraintListType`` says a
    meta-command's constraints are "Appended to the TramsmissionConstraint
    List of the base command. Constraints are checked in order." (XTCE 1.3
    schema, line 2394; XTCE 1.2, line 2320; XTCE 1.1, line 1013). The
    readings differ on a meta-command any of whose bases gives a
    ``TransmissionConstraintList``, an ``Interlock`` or
    ``ParametersToSuspendAlarmsOnSet``, which another reading may leave
    out or combine otherwise.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open sending-inheritance:reject``); the
    reading above is ``sending-inheritance:inherit``, which
    ``sending-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give too. It
    governs these three alone: a base's significances are reported as
    `reading-contradictory-74`_ says, its verifiers combine as
    ``--resolve-open verifier-inheritance`` (or ``--match-implementation
    verifier-inheritance:yamcs``) says, and its parameters to set as
    ``parameter-to-set-inheritance`` says, none of them under
    ``sending-inheritance``.
58. .. _reading-undefined-58:

    **Which SpaceSystem an inherited Interlock holds back**
    (`undefined 58`_). A meta-command's own ``Interlock`` without
    ``scopeToSpaceSystem`` holds back its own SpaceSystem. One inherited
    from a base meta-command in another SpaceSystem is rejected;
    ``--resolve-open interlock-scope:defining`` takes the base's
    SpaceSystem, and ``issuing`` the derived meta-command's, as for
    `reading-undefined-54`_.

60. .. _reading-undefined-60:

    **What a block's step may name, and the values it needs**
    (`undefined 60`_). A step names a concrete ``MetaCommand``, or a
    ``MetaCommandRef``, which is followed to the meta-command it imports.
    The step's values are checked against the arguments' types, and two
    for one argument are an issue.

    *A step naming an abstract meta-command.* A step is a meta-command to
    send, and the schema says abstract ones are "not instantiated" (XTCE
    1.3 schema, ``MetaCommandType``'s ``abstract`` attribute). tcs-xtce
    refuses such a step as unsupported (``--resolve-open
    block-step-abstract:reject``, its only resolution): no reading is
    reasonable, as an abstract meta-command can't be sent.

    *Where a step's argument values come from.* The schema says a block
    "contains argument values fully specified" (XTCE 1.3 schema,
    ``BlockMetaCommandType``, line 1782), and the Element Description that
    "the argument list and the necessary argument values may be specified
    as well" (660.1-G-2, 4.4.5.4.3, p. 4-180); neither says whether a
    value may come from anywhere but the step. Under ``--resolve-open
    block-step-values:any-source``, tcs-xtce 0's reading, an argument's
    value comes from the step, from an ``ArgumentAssignment`` of the
    meta-command or its bases, or from its ``initialValue``, as the
    Element Description's "may be specified" allows. Under
    ``block-step-values:step-only``, which reads the schema's "fully
    specified" as the step giving them all, the step gives every argument
    its value, and a step that leaves one to an ``ArgumentAssignment`` or
    an ``initialValue`` is an issue. An argument with no value from
    anywhere is an issue under both.

    By default tcs-xtce refuses a step that leaves a value to an
    ``ArgumentAssignment`` or an ``initialValue`` as unsupported
    (``--resolve-open block-step-values:reject``); the reading of
    tcs-xtce 0 is ``block-step-values:any-source``, which
    ``block-step-values:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    *A step naming another* ``BlockMetaCommand``. A step's
    ``metaCommandRef`` is a reference, and the schema says each step is "a
    MetaCommand with associated arguments" (XTCE 1.3 schema,
    ``MetaCommandStepListType``, line 2018), without saying whether it may
    name a block. By default tcs-xtce refuses such a step as unsupported
    (``--resolve-open block-nesting:reject``); tcs-xtce 0 refused it too,
    as an issue in the document. Under ``block-nesting:expand``, a reading
    of tcs-xtce's own, the step is replaced by the named block's steps, in
    order, those naming blocks expanded in turn; a step naming a block
    gives no values, as a block has no arguments, and one that does is an
    issue. Under every reading, a block that reaches itself through such
    steps is refused as a loop, naming each step of it; two paths to one
    block are not a loop.

    *A step value for an argument an* ``ArgumentAssignment`` *fixes.*
    Neither document says whether a step may give one. By default
    tcs-xtce refuses such a step as unsupported (``--resolve-open
    block-step-override:reject``); tcs-xtce 0 refused it too, as an issue
    in the document.
    Under ``block-step-override:step``, a reading of tcs-xtce's own, the
    step's value takes the assignment's place: it is reported among the
    step's values, checked against the argument's type, and the step
    sends it. The run-time codec's ``pack`` still writes what the
    assignment fixes, and fails with ``Requires`` if the step's value is
    set for the argument instead, so an application that sends such a
    step must encode that value itself. Under ``block-step-values:step-only``, a
    step gives every argument its value, those an assignment fixes too,
    so a step of a meta-command with assignments is read only under
    ``block-step-override:step``.

61. .. _reading-undefined-61:

    **What a MetaCommandRef imports** (`undefined 61`_). The Element
    Description says the SpaceSystem holding a ``MetaCommandRef`` "acts as
    if the MetaCommand being referenced is in the MetaCommandSet"
    (660.1-G-2, 4.4.5.4.2, p. 4-180), which may mean a second name for
    the meta-command or a copy of it there. The two differ only where a
    reference the meta-command makes by path, such as an
    ``argumentTypeRef``, a ``parameterRef`` or a ``containerRef``, would
    name something else, or nothing, from the referring SpaceSystem than
    from its own, as a name found by looking upward from each would.
    Under ``--resolve-open meta-command-ref:alias``, tcs-xtce 0's reading
    and a reading of tcs-xtce's own, a ``MetaCommandRef`` gives the
    meta-command it names a second name, its own, in the SpaceSystem that
    holds it; the meta-command is compiled once, where it is defined, and
    its references are read from there. By default tcs-xtce refuses a
    ``MetaCommandRef`` whose meta-command makes such a reference as
    unsupported (``--resolve-open meta-command-ref:reject``), naming the
    reference and what it names from each; ``meta-command-ref:tcsxtce-0``
    and ``all:tcsxtce-0`` give ``alias``. A copy compiled again in the
    referring SpaceSystem isn't offered.

    Under every reading, the name must be free in the referring
    SpaceSystem, as a meta-command's own would; a ``MetaCommandRef``
    naming another is followed to the meta-command at the end of the
    chain, each link judged at its own SpaceSystem, and a chain that
    loops is refused, naming each link. One naming a ``BlockMetaCommand``
    is not implemented (see `Not implemented`_).

68. .. _reading-undefined-68:

    **What** ``lastEntryForThisArrayInstance`` **means**
    (`undefined 68`_). tcs-xtce refuses a command's
    ``ArrayArgumentRefEntry`` or ``ArrayParameterRefEntry`` with
    ``lastEntryForThisArrayInstance="true"`` as unsupported;
    ``--resolve-open last-array-entry`` has only ``reject`` for now.
    ``false``, its default, is read, and changes nothing.

73. .. _reading-undefined-73:

    **Another meta-command's** ``CommandContainer`` **extended**
    (`undefined 73`_). A
    ``CommandContainer`` of a meta-command without a ``BaseMetaCommand``
    whose ``BaseContainer`` names another meta-command's
    ``CommandContainer`` is rejected by default (``--resolve-open
    foreign-command-container:reject``). ``foreign-command-container:own-arguments``
    takes the extended container's ``ArgumentRefEntry``
    elements as the extending meta-command's arguments of the same names,
    as a ``CommandContainerSet`` container's are, refusing one it hasn't;
    what that container extends in turn is taken the same way, and its
    ``RestrictionCriteria`` fix or check values as a command's own do.
    The other meta-command must have no ``BaseMetaCommand`` itself, as
    the reading doesn't say where its argument assignments would go.
    A command that includes such a meta-command's container reads it the
    same way.

80. .. _reading-undefined-80:

    **Moved to contradictory 80** (`undefined 80`_). See
    `reading-contradictory-80`_.

81. .. _reading-undefined-81:

    **Checks and transforms in a command's base containers**
    (`undefined 81`_). tcs-xtce rejects an ``ErrorDetectCorrect`` check
    in a base container of a container that a command includes, repeats
    or extends, in the container a meta-command's ``CommandContainer``
    extends (its ``BaseMetaCommand``'s, a base of that, or another
    meta-command's), and in a ``BaseMetaCommand``'s container that an
    included meta-command's extends; and transform algorithms in a base
    container of a container that a command includes or repeats
    (``--resolve-open command-base-check-transform:reject``, its only
    resolution). A reading would cost too much: each place would need
    its own scope for the check or transform, the base's entries, the
    derived container's or the command's, kept apart from telemetry's in
    every language and in the run-time codec, for documents that no
    public one resembles. Transform algorithms in the container a
    meta-command's ``CommandContainer`` extends, and in a
    ``BaseMetaCommand``'s container, transform that container's own
    entries, as a base's do in telemetry.

Alarms, algorithms and names
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

40. .. _reading-undefined-40:

    **The regular expressions of string alarms** (`undefined 40`_).
    tcs-xtce: Python's syntax, without backreferences, lookarounds and
    other assertions, POSIX and Unicode classes, a class inside a class,
    class operations, and flags other than ``(?i)`` at the start, which
    are rejected, naming what was found (``--resolve-open
    alarm-pattern:reject``, its only resolution).

    Whether a pattern must match the whole string or may match a part of
    it is read two ways. Under ``--resolve-open alarm-match:whole``,
    tcs-xtce 0's reading, tcs-xtce's own, as XML Schema's patterns are
    read, the whole string must match. Under ``alarm-match:search`` a
    part of it may, as Python's ``re.search`` finds one: the pattern may
    start anywhere unless it begins with ``^``, and end anywhere unless it
    ends with ``$``, which also matches before a newline that ends the
    string, as ``restriction-pattern:search`` reads a
    ``restrictionPattern``. The Element Description's example supports
    it (660.1-G-2, 4.3.2.4.2.9.4, p. 4-74): a string type restricted to
    "strings that start with 'REDALERT'" has a critical alarm with
    ``matchPattern="SHIELDS DOWN TO"``, which can be raised only if a
    pattern may match a part of the string.

    By default tcs-xtce refuses as unsupported a string alarm whose
    ``matchPattern`` matches some string in part and not as a whole
    (``--resolve-open alarm-match:reject``), which it finds by comparing
    the two automata: nearly every pattern does, even ``^ERR$``, which
    under ``search`` also matches ``"ERR\n"``; ``[\s\S]*`` doesn't. The
    reading of tcs-xtce 0 is ``alarm-match:whole``, which
    ``alarm-match:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
41. .. _reading-undefined-41:

    **How kinds of alarm combine** (`undefined 41`_). tcs-xtce takes the
    most severe level any of them gives, a reading of tcs-xtce's own,
    extending the rule XTCE gives within ``AlarmConditions`` and within
    ``AlarmMultiRanges``. The readings differ on an alarm with ranges of
    more than one kind -- static, change or multi-ranges, such as static
    ranges with change ranges -- where one kind's alone may give the
    level; and on one with ranges -- those, an enumeration's labels or
    ``defaultAlarmLevel``, a string's patterns -- and also
    ``AlarmConditions`` or a ``CustomAlarm``, which may instead replace
    the ranges.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-kinds:reject``); the reading above
    is ``alarm-kinds:most-severe``, which ``alarm-kinds:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
42. .. _reading-undefined-42:

    **Which level a** ``CustomAlarm`` **raises** (`undefined 42`_).
    tcs-xtce's hook returns a level, 0 (normal) to 5 (severe).

    Why no option: the schema has a ``CustomAlarm``'s algorithm return a boolean
    and gives no level (XTCE 1.3 schema, ``CustomAlarmType``, lines 4722 and
    4729), and tcs-xtce's hook returns a level, so the application that writes
    the hook already chooses the level it means.
43. .. _reading-undefined-43:

    **The level of a value outside every range of** ``AlarmMultiRanges``
    (`undefined 43`_). tcs-xtce: such a value is at watch, the lowest
    level that isn't normal, as the schema says it is "non-normal";
    ``--resolve-open multi-range-outside`` chooses another level. A range
    without a level is normal. The values between the bounds of a range of
    the outside form are another issue, `ambiguous 26`_: by default a
    document that leaves one in no range is refused naming
    ``multi-range-inside``, not ``multi-range-outside``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open multi-range-outside:reject``); the reading
    above is ``multi-range-outside:watch``, which
    ``multi-range-outside:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
44. .. _reading-undefined-44:

    ``minViolations`` **and** ``minConformance`` **with several levels**
    (`undefined 44`_). tcs-xtce: once an alarm is raised, every sample in
    alarm sets its level at once, higher or lower, a reading of
    tcs-xtce's own; each parameter has one state, which all its contexts
    share, each with its own counts. The readings differ on an alarm with
    ``minViolations`` above 1 that can raise more than one level, where
    the count may apply again at each change of level, and on one with
    ``minConformance`` above 1 that can, where it may apply when the
    level goes down to another that isn't normal, rather than only when
    the alarm clears; a ``CustomAlarm`` may give any level.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-level-change:reject``); the
    reading above is ``alarm-level-change:immediate``, which
    ``alarm-level-change:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
45. .. _reading-undefined-45:

    **Static alarm ranges that don't nest** (`undefined 45`_). tcs-xtce
    doesn't check, and takes the most severe range the value violates;
    ``--resolve-open alarm-nesting:reject`` refuses ranges that don't
    nest.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-nesting:reject``); the reading above is
    ``alarm-nesting:most-severe``, which ``alarm-nesting:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
46. .. _reading-undefined-46:

    **Raw values no label lists, in an alarm** (`undefined 46`_). Only
    ``--resolve-open unlisted-enum:accept`` lets a packet hold such a
    value; the other readings of `undefined 13`_ refuse it first. Under
    ``--resolve-open unlisted-enum-alarm:default-level`` tcs-xtce gives it
    the alarm's ``defaultAlarmLevel``, normal unless the document says
    otherwise, as for a label that no ``EnumerationAlarm`` names. Under
    ``unlisted-enum-alarm:watch``, ``warning``, ``distress``, ``critical``
    or ``severe`` it is at that level, as the schema calls such a value an
    alarm case, while labels that no ``EnumerationAlarm`` names keep the
    ``defaultAlarmLevel``. Normal isn't offered as a level of its own, as
    the schema makes such a value an alarm case. The run-time codec and the
    generated Python, Rust, C and C++ give the same levels.

    By default tcs-xtce refuses, under ``unlisted-enum:accept``, an alarm on
    an enumerated type whose integer encoding can hold a raw value no label
    lists as unsupported (``--resolve-open unlisted-enum-alarm:reject``);
    the reading of tcs-xtce 0 is ``unlisted-enum-alarm:default-level``,
    which ``unlisted-enum-alarm:tcsxtce-0`` and ``all:tcsxtce-0`` give
    too.
47. .. _reading-undefined-47:

    **Undefined operations** (`undefined 47`_). The schema names
    conditions in which an operator is undefined, such as ``/`` by 0, and
    doesn't say what follows. Under ``--resolve-open
    undefined-arithmetic:runtime-error``, the default, a value one of
    whose operations is undefined fails with ``Undefined``
    (``XTCE_PK_UNDEFINED`` in C), naming the field and the operation and
    saying which operand is at fault: decoding a field whose calibrator
    has one fails, and a ``MathAlgorithm``'s output fails, written
    ``error(Undefined)`` (``Failed(Undefined)`` in Rust, ``error``
    ``XTCE_PK_UNDEFINED`` in C, the ``PacketError`` returned in Python).
    Under ``undefined-arithmetic:float-result``, tcs-xtce 0's reading,
    the operation gives what IEEE 754 arithmetic gives, an infinity for
    ``/`` by 0 and NaN for most of the rest, and the value carries on.
    Both readings are tcs-xtce's own, applied alike in the generated
    Rust, C and Python and in the run-time codec.

    An operation counts as undefined where the schema calls it so, or
    where IEEE 754 signals an invalid operation or a division by zero;
    an operand that is already NaN, such as a float raw value, isn't
    counted, and gives NaN under both readings. A result too large for a
    double, such as ``e^x`` of 1000 or ``x!`` of 171, is an overflow,
    not an undefined operation, and is an infinity under both. ``x1`` is
    the first operand, ``x2`` the second, as the schema names them:

    .. list-table::
       :header-rows: 1
       :widths: 12 30 29 29

       * - Operator
         - Undefined where
         - XTCE 1.3 schema
         - IEEE 754
       * - ``/``
         - ``x2`` is 0; or both are infinities
         - "if x2 is 0"
         - 0 by 0 and an infinity by an infinity are invalid; another
           number by 0 is a division by zero
       * - ``%``
         - ``x2`` is 0, or ``x1`` is an infinity
         - "if x2 is 0"
         - both invalid
       * - ``div``
         - ``x2`` is 0, or either is an infinity
         - not addressed
         - not an operation of IEEE 754's; tcs-xtce 0 gave NaN
       * - ``^``, ``y^x``
         - the base is below 0 and the power isn't a whole number; or the
           base is 0 and the power below 0
         - "if an imaginary number is the result"
         - the first is invalid, the second a division by zero
       * - ``ln``, ``log``
         - ``x`` is 0 or below
         - "if x is less than or equal to 0"
         - below 0 is invalid, 0 a division by zero
       * - ``1/x``
         - ``x`` is 0 or below
         - "if x is less than 0", though 1/x of a number below 0 is one;
           0 isn't named
         - 0 is a division by zero; below 0 is defined
       * - ``x!``
         - ``x`` is below 0 or not a whole number
         - "if x is less than 0"; a number that isn't whole is not
           addressed
         - not an operation of IEEE 754's; tcs-xtce 0 gave NaN
       * - ``atan2``
         - both are 0
         - "if x1 and x2 are 0"
         - defined: ±0 or ±π
       * - ``atanh``
         - ``x`` is -1, 1, or outside them
         - "if x is outside the range [-1.0,+1.0]"
         - outside is invalid, -1 and 1 divisions by zero
       * - ``acosh``
         - ``x`` is below 1
         - "if n is less than 1"
         - invalid
       * - ``acos``, ``asin``
         - ``x`` is below -1 or above 1
         - not addressed
         - invalid
       * - ``sin``, ``cos``, ``tan``
         - ``x`` is an infinity
         - not addressed
         - invalid
       * - ``+``, ``-``, ``*``
         - infinities of opposite signs added (or of one sign
           subtracted), or 0 times an infinity
         - not addressed
         - invalid
       * - ``<<``, ``>>``, ``&``, ``|``, ``xor``, ``~``
         - an operand a 64-bit integer can't hold, or a shift by a count
           below 0 or above 63
         - not addressed, beyond using them on unsigned operands only
           (``bitwise-signed``)
         - not operations of IEEE 754's; tcs-xtce 0 gave NaN

    No other operator is undefined for any operand that isn't NaN.

    Refusing the document isn't offered, so ``undefined-arithmetic`` has
    no ``reject``, an exception the user approved to the rule that the
    most restrictive reading is the default: nearly every operator is
    undefined for some operand, and only a value a packet holds relies on
    the point, which the default refuses when it comes. The reading of
    tcs-xtce 0 is ``undefined-arithmetic:float-result``, which
    ``undefined-arithmetic:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    The bitwise operators, ``<<``, ``>>``, ``&``, ``|``, ``xor`` and
    ``~``, are read two ways where an operand may be negative, which the
    schema says they are not to be used on ("Use bitwise operators only
    on unsigned operands", XTCE 1.3 schema, ``MathOperatorsType``, lines
    5133 and 5136). Under ``--resolve-open
    bitwise-signed:twos-complement``, tcs-xtce 0's reading, tcs-xtce's
    own, each operand, truncated to an integer, is taken as a 64-bit
    two's complement integer: ``-1 & 255`` is 255, and ``-8 >> 1`` is
    -4. A shift by a count below 0 or above 63, or an operand a 64-bit
    integer can't hold, gives NaN.

    By default tcs-xtce refuses as unsupported a bitwise operator an
    operand of which may be negative (``--resolve-open
    bitwise-signed:reject``). As for ``modulo-sign`` (see
    `reading-contradictory-30`_), it knows an operand is at least zero
    before any packet is read only for a constant, a raw value whose
    encoding is unsigned, and what operators such as ``abs``, ``&``,
    ``|``, ``xor`` and ``>>`` keep of their operands' signs: a
    parameter's value, or a signed or float raw value, may be of either
    sign, so a bitwise operator on one is refused. One in a
    ``ParameterToSet``'s ``Derivation``, which tcs-xtce reports and
    doesn't compute, isn't. The reading of tcs-xtce 0 is
    ``bitwise-signed:twos-complement``, which
    ``bitwise-signed:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
48. .. _reading-undefined-48:

    **A computed value for an integer or enumeration** (`undefined 48`_).
    An algorithm computes a double. Under ``--resolve-open
    algorithm-output:double``, tcs-xtce's own reading, every output is
    that double, whatever its parameter's type. Under
    ``algorithm-output:typed`` an output takes its parameter's type, as
    an output parameter is "a parameter that will be updated by this
    algorithm" (XTCE 1.3 schema, ``OutputParameterRefType``, line 2721;
    XTCE 1.3 specification, 6.1.2.6.4, p. 11: the outputs "are named
    ParameterRefs") and the Element Description's pseudo-parameters are
    "session parameters (variables) associated with an algorithm used to
    produce them" (660.1-G-2, 5.11, p. 5-30):

    * an integer's is the double rounded as ``--resolve-open
      calibrated-rounding`` says: towards zero under
      ``calibrated-rounding:half-up``, as that reading takes a value no
      calibrator gives, and under ``calibrated-rounding:toward-zero``; half
      away from zero under ``calibrated-rounding:half-away``; and half to
      even under ``calibrated-rounding:half-even``. One its type doesn't hold fails with
      ``OutOfRange``, and has no value; it is not wrapped. Its type holds
      what its integer encoding holds, or, where it is calibrated, held as
      text or has no encoding, what its own ``sizeInBits`` (default 32)
      and ``signed`` (default true) hold, as a calibrated value is
      rounded into; and only what its ``ValidRange`` holds, where that
      applies to the value once calibrated (`contradictory 35`_);
    * an enumeration's is the double rounded the same way, named by the
      label that lists it, and fails with ``InvalidValue`` when none does:
      the double is its raw value, which a label lists, so that
      ``--resolve-open algorithm-output-value`` must say so
      (`reading-undefined-100`_);
    * a boolean's is true for any value but 0, as the logical operators
      take an operand and as a boolean's integer encoding takes a raw
      value; NaN, which is no number, fails with ``InvalidValue``, and
      has no value.

    A string, binary data, a time, an array or an aggregate is refused
    as unsupported under ``typed``, as nothing makes a number one, and so
    is an integer whose range a 128-bit signed integer doesn't hold, a
    limitation of tcs-xtce's own.

    By default tcs-xtce refuses as unsupported an algorithm whose output
    parameter isn't of a float type (``--resolve-open
    algorithm-output:reject``). The reading of tcs-xtce 0 is
    ``algorithm-output:double``, which ``algorithm-output:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. Under ``typed``, ``calibrated-rounding:reject``
    refuses an integer or enumerated output, as the readings of
    `undefined 14`_ round it differently. Whether the double is the raw
    or the engineering value of an output parameter whose type has a
    calibrator, or of an enumeration under ``typed``, is
    `reading-undefined-100`_, under either reading.
49. .. _reading-undefined-49:

    **Comparing floats** (`undefined 49`_). tcs-xtce compares the decoded
    value, as a double, with the value written, as a double, so a 32-bit
    float never equals ``0.1``; ``--resolve-open float-compare:encoded``
    rounds the value written to the field's precision first.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open float-compare:reject``); the reading above is
    ``float-compare:double``, which ``float-compare:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
50. .. _reading-undefined-50:

    **Ordering enumerations** (`undefined 50`_). tcs-xtce orders a label of
    one raw value by that value, and refuses ``<``, ``<=``, ``>`` and
    ``>=`` with a label of several; ``--resolve-open
    enum-order:first-value`` orders that one by its first value.

56. .. _reading-undefined-56:

    **An operand that isn't a number** (`undefined 56`_). tcs-xtce takes
    an enumeration as its integer value and a boolean as 1 or 0, and a
    relative time as its seconds. An absolute time is rejected;
    ``--resolve-open time-operand:type-epoch`` takes its seconds since its
    own type's reference time (its ``Epoch`` or ``OffsetFrom``), which
    differs from type to type. A string, binary data, an array or an
    aggregate is refused as unsupported (``--resolve-open
    operand-kind:reject``, its only resolution), as no reasonable reading
    exists: XTCE defines its math operators on numbers only, and gives no
    number for text, bytes or a structure. A ``ValueOperand`` that isn't
    a number in XML Schema 1.0's form for a ``double``, the type XTCE 1.1
    gave it, is an issue in the document. A raw value, under
    ``useCalibratedValue="false"``, is the number encoded.

69. .. _reading-undefined-69:

    **What a ParameterSet's ParameterRef includes** (`undefined 69`_).
    By default, ``--resolve-open parameter-set-ref:reject``, tcs-xtce
    refuses as unsupported a reference, in telemetry or in commanding,
    that would find a parameter only by way of a ``ParameterSet``'s
    ``ParameterRef``, and a ``ParameterRef`` that would give a
    SpaceSystem a name a parameter declared there, or another
    ``ParameterRef``, has already, as only there do the readings differ;
    a ``ParameterRef`` that no name finds a parameter through is taken.
    ``--resolve-open parameter-set-ref:also-here`` gives the parameter it
    names a second name, its own, in the SpaceSystem that holds the
    ``ParameterRef``: a reference there, or from a SpaceSystem within it,
    finds the parameter as it would one declared there, by the same rules
    (see `reading-contradictory-29`_). It is the same parameter, compiled
    once, where it is defined, not a copy. The reference is resolved as
    any parameter reference is; the name must be free there, so a
    parameter declared there or another ``ParameterRef`` with the same
    name is an issue; a ``ParameterRef`` naming another is followed to
    the parameter at the end of the chain, and a chain that loops is
    refused, naming each link. One that names the parameter through an
    alias's namespace (``--resolve-open alias-refs:namespace``) is not
    implemented, as its name isn't known until it is resolved. The
    Element Description says a SpaceSystem holding a ``MetaCommandRef``
    "acts as if" the meta-command were its own (660.1-G-2, 4.4.5.4.2, p.
    4-180), which this reading carries over to a ``ParameterRef`` by
    analogy only. Under ``parameter-set-ref:ignore`` a ``ParameterRef``
    has no effect on names: its reference must name a parameter, and the
    parameter is found only by its own path. tcs-xtce 0 skipped a
    ``ParameterRef``, which ``parameter-set-ref:tcsxtce-0`` and
    ``all:tcsxtce-0`` read as ``ignore``. The run-time codec's lookups by
    name (``Mission::parameter`` and the like) find a parameter by its own
    path only, under every reading.
70. .. _reading-undefined-70:

    **A SpaceSystem's alias as a step of a reference path**
    (`undefined 70`_). By default tcs-xtce rejects as unsupported a
    reference whose path has a step that names no SpaceSystem but is the
    alias of one at that place, written alone or after its
    ``nameSpace`` and ``:``, naming the SpaceSystem; name it by its name
    instead (``--resolve-open system-alias-path:reject``, as tcs-xtce 0
    did, which ``system-alias-path:tcsxtce-0`` and ``all:tcsxtce-0`` give
    too). Under ``system-alias-path:not-visible`` such a step names
    nothing, as the Green Book's note at 3.4.2.5 (p. 3-5) says, "Aliases
    are not visible to NameReferences", so the reference is unresolved, an
    issue in the document, which ``--skip-unsupported`` doesn't skip.
    Otherwise a SpaceSystem's ``AliasSet`` is ignored: a step that is no
    SpaceSystem's name or alias names nothing, as before.

77. .. _reading-undefined-77:

    **Comparing a whole array or aggregate** (`undefined 77`_). tcs-xtce
    refuses it by default (``--resolve-open compare-whole:reject``), naming
    the issue. ``compare-whole:json-equal`` takes ``==`` and ``!=`` with a
    value written as a JSON ``initialValue`` is (`undefined 53`_): equal
    when every element and member is, each compared as a value of its own
    type is. The value must give every member; ``<`` and the like, an array
    whose size varies, and two whole values compared with each other are
    still refused.

78. .. _reading-undefined-78:

    **Ordering booleans, strings and binary data** (`undefined 78`_).
    tcs-xtce refuses ``<``, ``<=``, ``>`` and ``>=`` on them by default
    (``--resolve-open order-kinds:reject``), naming the issue.
    ``order-kinds:natural`` orders false before true, strings by Unicode
    code point, and binary data as unsigned bytes, the first that differ
    deciding and a shorter one first when it is the start of the other. A
    boolean's raw text is ordered as a string. Numbers held as text
    (``number-text:decimal-text``) are numbers, and are compared as numbers.

79. .. _reading-undefined-79:

    **Comparing values of different kinds** (`undefined 79`_). tcs-xtce
    refuses it (``--resolve-open compare-kinds:reject``, its only
    resolution), naming the issue: no reading is reasonable, as XTCE
    assumes both are of one type and gives no conversion between kinds.

82. .. _reading-undefined-82:

    **An alarm in an array that reads an element of the array**
    (`undefined 82`_). tcs-xtce rejects a ``ContextMatch``,
    ``AlarmConditions`` or ``CustomAlarm`` input of a value in an array
    that reads an element of that array by index (``--resolve-open
    alarm-own-array:reject``, its only resolution): no reasonable reading
    exists, as an index taken as written reads one element for every
    element's alarm, an element that may come after the value and isn't
    yet decoded, and nothing in XTCE says how one would be taken relative
    to the value. With ``--skip-unsupported`` a context is dropped, and
    the others drop the alarm.

85. .. _reading-undefined-85:

    **An algorithm's input decoded after the algorithm runs**
    (`undefined 85`_). tcs-xtce refuses an input of a ``Checksum``'s
    ``InputAlgorithm`` or of a transform algorithm that the packet
    decodes after the algorithm runs, and a parameter's value as an
    input of an ``AutoInvert``'s ``InvertAlgorithm`` or a
    ``CustomStream``'s ``DecodingAlgorithm``, which run before the
    packets the stream carries are decoded, and a
    ``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` naming
    a value the packet decodes after the one calibrated (``--resolve-open
    hook-input-order:reject``, its only resolution). No reading is
    reasonable, as such an input has no value yet when the algorithm
    runs. Give an input decoded before the algorithm runs, or a
    ``Constant``.
86. .. _reading-undefined-86:

    **A SpaceSystem named by its own name** (`undefined 86`_). A
    SpaceSystem other than the root is found by its name alone from
    inside itself or below it under every reading, as an item of the
    SpaceSystem above it. Under ``--resolve-open self-name:includes-self``
    each SpaceSystem the search looks in counts itself as a node of the
    tree searched, after its own items, as the Green Book's 3.3.1 a) (p.
    3-2) may be read: the root ``T`` is then found as ``T`` from inside
    it or below it, and under ``name-scope:local`` the SpaceSystem a
    reference is in is found by its own name. ``name-scope:reject`` still
    refuses a SpaceSystem so found that encloses the reference.

    By default tcs-xtce refuses as unsupported an unqualified SpaceSystem
    reference that only the name of a SpaceSystem the search looks in
    matches (``--resolve-open self-name:reject``): name it by its path,
    such as ``/T``. tcs-xtce 0 left such a reference unresolved, an issue
    in the document, which ``self-name:tcsxtce-0`` and ``all:tcsxtce-0``
    give too; that isn't a reading of its own, as it differs from
    ``reject`` only in the kind of refusal.

    The same holds for a relative path's first step. A path is taken
    from the SpaceSystem it is written in, and under ``--resolve-open
    path-scope:upward`` from each one enclosing it too, up to the top of
    the tree; a step names an item of the SpaceSystem it is taken from.
    Under ``includes-self`` the SpaceSystem the path is written in counts
    itself, after its own items, so inside the root ``T`` the path
    ``T/P`` names ``/T/P``, and inside ``/T/S`` the path ``S/P`` names
    ``/T/S/P``, under every ``path-scope`` reading. A SpaceSystem
    enclosing it needs no such counting: from the one above it, the same
    path names the same item, which is why ``path-scope:upward`` finds
    those paths under either reading of this point, and why, from inside
    ``/T/S``, ``T/P`` names nothing under ``path-scope:exact``, which
    takes the path from ``/T/S`` alone. Under ``reject`` such a path is
    refused as unsupported where the readings differ, under
    ``path-scope:exact`` or ``reject``, naming the absolute path to write
    instead; under ``path-scope:upward`` it is taken.
    ``self-name:tcsxtce-0`` and ``all:tcsxtce-0`` leave the first step
    unread so, as tcs-xtce 0
    did: unresolved under ``path-scope:exact``, refused as
    ``path-scope:reject`` says, and found from the top of the tree under
    ``path-scope:upward``.

89. .. _reading-undefined-89:

    **A context's run of alarm samples while another context applies**
    (`undefined 89`_). tcs-xtce has no reading yet. The issue arises
    only under ``--resolve-open alarm-context-count:count-per-context``,
    a reading of `contradictory 83`_ that is not implemented (see `Not
    implemented`_); it comes with ``--resolve-open
    context-run:reject|pause|reset``. By default,
    ``context-run:reject``, an alarm is to be refused as unsupported
    where it has more than one definition (two or more ``ContextAlarm``
    elements, or a ``ContextAlarm`` and a ``DefaultAlarm``) and any of
    them has ``minViolations`` or ``minConformance`` above 1, as only
    there do the readings differ: a definition whose counts are all 1
    never has a run longer than one sample. Under ``context-run:pause``
    a definition's run keeps its count while another definition judges
    the samples, and goes on from it when its context applies again;
    under ``context-run:reset`` it starts again from zero each time its
    context applies again. Both are tcs-xtce's own readings, as XTCE
    says nothing of it.
90. .. _reading-undefined-90:

    **What a negative** ``instance`` **refers to** (`undefined 90`_).
    tcs-xtce reads a negative ``instance`` as an earlier value of the
    parameter in the same packet, wherever a ``ParameterInstanceRef`` is
    read in a packet (a criterion, a size, a count, a location, a
    calibrator's context). Where the count starts is read two ways:

    * ``--resolve-open instance-past:from-latest``, tcs-xtce 0's reading:
      -1 is the value decoded before the latest one, -2 the one before
      that, and so on, wherever ``instance-zero`` puts instance 0
      (`reading-contradictory-28`_). ``instance-past:tcsxtce-0`` and
      ``all:tcsxtce-0`` give this reading too.
    * ``--resolve-open instance-past:from-instance-zero``: -1 is the value
      decoded before instance 0, wherever ``instance-zero`` puts it, -2
      the one before that, and so on. Under ``instance-zero:last`` this is
      ``from-latest``'s value; under ``instance-zero:first-in-packet``
      nothing in the packet comes before instance 0; and under
      ``instance-zero:reject``, a packet that holds the value more than
      once before the reference is refused, as instance 0 is.

    Under either, a reference to an ``instance`` further back than the
    packet's layout holds the value before it, such as
    -9223372036854775808, is refused as unsupported when the document is
    read, not when a packet is encoded or decoded: the document's entries
    before the reference set the most values of it a packet can hold
    there, so no packet could hold that many (with
    ``--skip-unsupported``, the packet is marked unsupported as it is
    read).

    By default (``--resolve-open instance-past:reject``) tcs-xtce refuses
    a negative ``instance`` as unsupported where the two readings pick
    different values: where ``instance-zero`` doesn't put instance 0 at
    the latest value and the packet holds an earlier one. Where they
    always agree, under ``instance-zero:last``, it is read as both read
    it.

    A ``ParameterInstanceRef`` that a meta-command's verifiers,
    significances, constraints or conditions hold, outside any packet, is
    reported with its ``instance`` as written, as tcs-xtce 0 reported it,
    for the system that runs them: under ``from-latest``, or under
    ``instance-zero:last``, where the readings agree. Otherwise a
    negative ``instance`` there is refused as unsupported, as nothing
    says where instance 0 is outside a packet.

    The Element Description's "recorded values in the past" (3.4.4, p.
    3-18) may also be values received in earlier packets. That reading,
    ``instance-past:history``, is not implemented (see `Not
    implemented`_). A positive ``instance``, a value yet to come, is
    refused as unsupported under every reading, the only choice: no
    reading is reasonable for a codec, as decoding a packet can't wait for
    a value that a later packet brings, and the Element Description says
    such an instance "is not recommended".

91. .. _reading-undefined-91:

    **A relative path not found from its own SpaceSystem**
    (`undefined 91`_). By default, ``--resolve-open path-scope:reject``,
    tcs-xtce refuses as unsupported a relative path that doesn't start
    with ``.`` or ``..``, such as ``Bus/Voltage``, where it names nothing
    from the SpaceSystem the reference is in but names something from
    one that encloses it, or from the top of the tree, above every
    document's root, as only there do the readings differ. A path that
    names something from its own SpaceSystem is taken, and one that
    names nothing from anywhere is an unresolved reference, an issue in
    the document, under every reading. Under ``path-scope:exact`` it
    names only what it points to from its own SpaceSystem, as the Element
    Description says ("a qualified NameReference refers to an item
    specifically pointed to by the path"); tcs-xtce 0 read it so, which
    ``path-scope:tcsxtce-0`` and ``all:tcsxtce-0`` give too. Under
    ``path-scope:upward`` it is looked for from the SpaceSystem the
    reference is in, then from each that encloses it in turn, nearest
    first, and last from the top of the tree, as Yamcs does (its
    ``ReferenceFinder``), the first that names something winning. The
    run-time codec's lookups by path (``Mission::parameter`` and the
    like) follow the reading the mission was read with, and under
    ``reject`` refuse such a path with a ``LookupError`` that says why.

100. .. _reading-undefined-100:

     **An algorithm's output as a raw or an engineering value**
     (`undefined 100`_). An algorithm computes a double, and XTCE doesn't
     say whether it is the raw or the engineering value of its output
     parameter, though an input says which it takes
     (``useCalibratedValue``). The readings differ where the two differ:
     an output parameter of an integer or float type with a calibrator,
     a ``DefaultCalibrator`` or a ``ContextCalibratorList``, and, under
     ``--resolve-open algorithm-output:typed`` (`reading-undefined-48`_),
     one of an enumerated type, whose raw value is an integer and whose
     engineering value is a label. By default tcs-xtce refuses such an
     output as unsupported (``--resolve-open
     algorithm-output-value:reject``), a calibrated float's among them,
     which tcs-xtce took as the engineering value before this issue was
     listed.

     Under ``algorithm-output-value:engineering`` the double is the
     engineering value: the output is as ``algorithm-output`` makes it of
     the double, and its raw value, which tcs-xtce doesn't report, is what
     the calibrator's inverse would give. An enumerated output is refused
     as unsupported under ``typed``, as no number is a label. It is
     tcs-xtce 0's reading, which ``algorithm-output-value:tcsxtce-0`` and
     ``all:tcsxtce-0`` give too.

     Under ``algorithm-output-value:raw`` the double is the raw value, and
     the output parameter type's calibrator gives the engineering value,
     as decoding a value of the type does: a context calibrator chooses by
     the packet's values, as ``context-no-match``, ``calibrator-this``,
     ``calibration-precision`` and the spline issues say, and the
     calibrator may read any value the packet holds and doesn't compute.
     The double is calibrated as it is, unrounded, whatever the type's
     encoding. Under ``algorithm-output:double`` the output is then the
     calibrated double, unrounded, for an integer type as for a float.
     Under ``typed`` the calibrated double is made a value of the type as
     an uncalibrated one is: an integer's rounded into its own
     ``sizeInBits`` and ``signed``, failing with ``OutOfRange`` outside
     them or its ``ValidRange``, and an enumeration's named by the label
     that lists the double rounded, as `reading-undefined-48`_ says. A
     calibrator that gives no value, such as a spline the double is
     outside of that doesn't extrapolate, or context calibrators none of
     whose criteria hold under ``context-no-match:runtime-error``, makes
     the output fail with ``Calibration``, and it has no value: in Rust a
     ``pk::Derived::Failed`` of ``OutputError::Calibration``, in C an
     ``error`` of ``XTCE_PK_CALIBRATION``, and in Python the
     ``PacketError`` ``Calibration``, returned, not raised. The type is
     compiled as decoding compiles it, so that ``calibrated-rounding``
     must say how a calibrated integer type rounds, even under
     ``algorithm-output:double``.

     A boolean's output is true for any value but 0 under either reading,
     and a value held as text is the same number under both, so neither
     is refused.

101. .. _reading-undefined-101:

     **The first name of an absolute path** (`undefined 101`_). By
     default, ``--resolve-open absolute-path:reject``, tcs-xtce refuses as
     unsupported an absolute path, one that starts with ``/``, that names
     something under either reading below, naming what it is under each
     and suggesting a relative path, which ``..`` takes up the tree, in
     its place. The two readings never name the same thing, so every
     absolute path that names something is refused; one that names
     nothing under either is an unresolved reference, an issue in the
     document. Under ``absolute-path:root-named`` the first name after
     ``/`` is the name of a root SpaceSystem, the top element of one of
     the documents read, so that ``/Sat/Bus/Voltage``, written anywhere in
     any of them, is ``Voltage`` in ``Bus`` in the root ``Sat``; this lets
     one document name what another defines (see `Missions in several
     documents`_).
     tcs-xtce 0 read it so, which ``absolute-path:tcsxtce-0`` and
     ``all:tcsxtce-0`` give too. Under ``absolute-path:root-implied``,
     ``/`` stands for the root of the document the reference is in, as
     ``/`` stands for the top directory of a Unix file system, and the
     first name is that of a SpaceSystem within it: written in a document
     whose root is ``Sat``, ``/Bus/Voltage`` is ``Voltage`` in ``Bus`` in
     ``Sat``. An absolute path can then name nothing in another document;
     a relative path can, climbing above its root with ``..``, such as
     ``../PUS/pus-tm`` written in the root ``PUS17``. The run-time
     codec's lookups by path (``Mission::parameter`` and the like) take an
     absolute path as tcs-xtce writes a qualified name, the root's name
     first, under every reading: it is the interface's own form, not a
     reference in a document. The editor, tcs-xtcee, finds references by
     the reading it is given, as the parser does.

103. .. _reading-undefined-103:

     **Two inputs of one InputSet with one name** (`undefined 103`_).
     tcs-xtce names an input by its ``inputName``, else by the last part
     of what it reads, and a ``Constant`` by its ``constantName``, and
     refuses as invalid an ``InputSet`` two of whose inputs have one name
     (see `Issues in the documents`_), naming both. There is no
     ``--resolve-open`` choice: an application is given an algorithm's
     inputs by name, so a name must tell them apart, and no reading of
     two inputs of one name is reasonable. Give one of them an
     ``inputName`` of its own, or a ``Constant`` another
     ``constantName``.

119. .. _reading-undefined-119:

     **What a false** ``ValidityCondition`` **does** (`undefined 119`_).
     By default tcs-xtce refuses as unsupported a ``ValidityCondition``
     on a parameter that feeds what the readings below treat apart: its
     own alarm, an algorithm, another parameter's alarm context or
     ``ValidityCondition``, or a context calibrator's match. The refusal
     names the parameter and each of these
     (``--resolve-open validity-effect:reject``); with
     ``--skip-unsupported`` the condition alone is dropped, as one a
     packet can't evaluate is (see Validity conditions under
     `Supported XTCE`_).

     * ``validity-effect:no-alarm``, tcs-xtce 0's reading: a value whose
       condition doesn't hold has no alarm level, and the alarm monitor
       neither counts nor records that sample; everything else that
       reads it uses it as usual. ``validity-effect:tcsxtce-0`` and
       ``all:tcsxtce-0`` give it too.
     * ``validity-effect:mark-only``: the value is only reported invalid
       by ``validity()``, and its alarm is evaluated and counted as any
       other.
     * ``validity-effect:withhold``: as ``no-alarm``, and the value is
       absent to the algorithms, alarm contexts (``ContextMatch``) and
       other parameters' ``ValidityCondition`` that read it, as though
       the packet didn't hold it.
     * ``validity-effect:withhold-calibration``: as ``withhold``, and
       absent to context calibrators' matches too, in decoding and
       encoding alike, so the value calibrated takes the next
       calibrator, or its default.

     What an algorithm given a withheld value does is a second point,
     ``--resolve-open withheld-input``. Under ``withheld-input:reject``,
     the default, an algorithm given a value that a withhold reading may
     withhold is refused, naming the algorithm's output and the
     parameter; with ``--skip-unsupported`` the algorithm alone is
     dropped. Under ``withheld-input:absent`` it runs without the value,
     as when a packet doesn't hold it: a ``MathAlgorithm`` then has no
     output, and a ``CustomAlgorithm``'s function is given the input as
     absent. Under ``withheld-input:skip`` it doesn't run, and its
     outputs have no value. ``withheld-input`` matters only under the
     withhold readings.

     No reading withholds a value from what shapes decoding: an
     ``IncludeCondition``, ``RestrictionCriteria``, or a dynamic size or
     repeat count. The layout of a packet would then depend on a
     validity that may be decided only by values later in the same
     packet, and the result on an order of evaluation that XTCE doesn't
     define; this is not a reasonable reading.

     The withhold readings refuse, as unsupported, what they don't read
     yet: a value with a ``ValidityCondition`` given to another
     parameter's ``AlarmConditions`` or ``CustomAlarm``, or to a custom
     criterion (a ``CustomAlgorithm`` in a match), is a value that may
     not be there, which ``no-value-yet-alarm:reject`` and
     ``no-value-yet-criterion:reject``, the defaults, refuse (see
     `reading-undefined-129`_), their refusals offering ``no-alarm`` and
     ``mark-only``; and, under
     ``withhold-calibration``, a context calibrator's match that reads a
     value whose ``ValidityCondition`` can't be evaluated when the value
     is calibrated, such as one that reads a field decoded after it,
     whose refusal offers ``withhold``. ``ValidityCondition`` elements
     that read one another in a loop are a fatal error under both,
     naming each parameter of the loop. All the readings are tcs-xtce's
     own, applied alike in the generated Rust, C and Python and in the
     run-time codec.

127. .. _reading-undefined-127:

     **A** ``CustomAlgorithm`` **without a** ``TriggerSet``
     (`undefined 127`_). By default tcs-xtce refuses as unsupported such
     an algorithm in a packet that holds one of its inputs, naming it
     (``--resolve-open trigger-none:reject``); with
     ``--skip-unsupported`` that packet leaves it out. Under
     ``trigger-none:never``, tcs-xtce 0's reading, no packet runs it;
     ``trigger-none:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. Under
     ``trigger-none:any-input`` a packet that holds one of its inputs
     runs it, as though each input were the parameter of an
     ``OnParameterUpdateTrigger``, so that ``trigger-update`` says
     whether every value the packet holds is an update (see
     `reading-ambiguous-104`_), and ``algorithm-loop`` counts its inputs
     among its triggers (see `reading-undefined-130`_).

129. .. _reading-undefined-129:

     **A parameter read before any value of it has come**
     (`undefined 129`_). Each context that may read one has a
     ``--resolve-open`` name of its own, as ``number-format-rounding``
     and ``number-format-negative`` split `incomplete 11`_:
     ``no-value-yet-alarm``, another parameter's ``AlarmConditions`` or
     ``CustomAlarm``; ``no-value-yet-criterion``, a custom criterion;
     ``no-value-yet-input``, an algorithm's input, a periodic trigger's
     too; ``no-value-yet-constraint``, a ``TransmissionConstraint``'s
     condition; ``no-value-yet-significance``, a
     ``ContextSignificance``'s condition; and ``no-value-yet-time``, a
     ``TimeAssociation``'s time. Each has the readings the issue
     offers: ``reject``, refusing what can read a parameter without an
     ``initialValue`` before it has come; ``not-evaluated``, the
     algorithm or condition not evaluated until a value exists;
     ``false`` and ``true``, the
     condition's value; and ``wait``, what reads it waiting for a value,
     a constraint holding the command until one comes or its
     ``timeOut`` ends. A value withheld under ``--resolve-open
     validity-effect:withhold`` or ``withhold-calibration``
     (`reading-undefined-119`_) is a value that isn't there: ``reject``,
     the default, refuses an alarm or a custom criterion given one, and
     the other readings of ``no-value-yet-alarm`` and
     ``no-value-yet-criterion`` aren't built yet, so they are refused as
     not implemented. tcs-xtce evaluates none of the other contexts: it runs
     an algorithm only on the inputs the packet that triggers it holds,
     and never on a periodic trigger; it gives constraints and
     significances to the application as data; and it ignores a
     ``TimeAssociation``. So there ``reject`` refuses nothing, and the
     other readings, which need a processor of the data, are
     refused as not implemented, naming the context, as
     ``no-value-yet-input:not-evaluated`` is.

130. .. _reading-undefined-130:

     **Algorithms whose outputs trigger each other in a loop**
     (`undefined 130`_). By default tcs-xtce refuses as unsupported an
     algorithm in such a loop where a packet triggers it, naming every
     link, such as "A's output X triggers B, B's output Y triggers A"
     (``--resolve-open algorithm-loop:reject``), as a loop through
     references is refused elsewhere; with ``--skip-unsupported`` that
     packet leaves it out. A link is an ``OnParameterUpdateTrigger`` on
     an algorithm's output, or, under ``trigger-none:any-input``, an
     output that is an input of a ``CustomAlgorithm`` without a
     ``TriggerSet``. Under ``algorithm-loop:once-per-update``, tcs-xtce
     0's reading, each algorithm runs at most once for each update from
     outside the algorithms; ``algorithm-loop:tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. A packet runs each algorithm it
     triggers once, and an algorithm's output triggers no other in it,
     so a loop changes nothing there.

131. .. _reading-undefined-131:

     **A** ``MathOperation`` **that leaves more than one value**
     (`undefined 131`_). By default tcs-xtce refuses as unsupported a
     ``MathOperation``, of a ``MathOperationCalibrator`` or of a
     ``MathAlgorithm``, that leaves more than one value on its stack,
     saying how many (``--resolve-open stack-result:reject``). Under
     ``stack-result:top`` the value on top of the stack, the last
     pushed, is the result, and the others are ignored, as an RPN
     calculator shows only the top of its stack. One that leaves no
     value, or whose operator finds too few operands, gives no result
     under any reading, and is refused as an issue in the document (see
     `Issues in the documents`_), as tcs-xtce 0 refused it and, before
     this issue, one that left more than one too.

Incomplete
----------

Points found before incomplete issues had a kind of their own are among
the undefined ones, such as `reading-undefined-57`_.

Bit layout
~~~~~~~~~~

6. .. _reading-incomplete-6:

   **How many bits binary data that isn't whole bytes occupies**
   (`incomplete 6`_). Under ``--resolve-open binary-span:exact-bits``,
   tcs-xtce 0's reading, binary data of a fixed size that isn't whole
   bytes occupies its ``SizeInBits`` exactly, and the next entry follows
   at once, as the schema's words read most plainly: ``SizeInBits`` is
   the "Number of bits this value occupies on the stream" (XTCE 1.3
   schema, ``BinaryDataEncodingType``, lines 3863 and 3865), and an entry
   "follows contiguously from the last occupied bit of the previous entry"
   (``LocationInContainerInBitsType``, lines 585 and 587). Under
   ``binary-span:whole-bytes``, tcs-xtce's own reading, it occupies its
   ``SizeInBits`` rounded up to whole bytes: its own bits, then padding to
   the end of its last byte, which encoding fills with zeros and which
   ``unused-bits`` governs as it does other bits no entry occupies (see
   `reading-undefined-6`_). So 12 bits ``ABC`` and then an 8-bit ``5D``
   are ``AB C5 D0`` under ``exact-bits`` and ``AB C0 5D`` under
   ``whole-bytes``. How the value's bits map to its bytes is
   `undefined 5`_, which ``binary-partial`` reads. The generated code of
   every language and the run-time codec read it alike, in arrays and
   aggregates too.

   By default tcs-xtce refuses such data as unsupported where the
   readings differ (``--resolve-open binary-span:reject``): where
   anything but criteria follows it in its packet, an element or member
   of the same value included; where the packet's last entry is placed
   from its end; where it is in transformed data, whose size the
   transform measures; and where a container's ``SizeInBits`` covers it.
   Data that ends its packet, with nothing measuring it, is taken, as the
   packet is sent in the same whole bytes either way. The reading of
   tcs-xtce 0 is ``binary-span:exact-bits``, which
   ``binary-span:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

Types and encodings
~~~~~~~~~~~~~~~~~~~

1. .. _reading-incomplete-1:

   **A binary** ``initialValue`` **whose size another value gives**
   (`incomplete 1`_). By default, tcs-xtce refuses one as unsupported.
   ``--resolve-open initial-binary-size:current`` reads it as XTCE's
   rule for a fixed size applied to the size that other value has when
   the value is first made: every initial value is set then, so the
   other value has its own ``initialValue`` (a parameter's or
   argument's, else its type's), through the ``DynamicValue``'s
   ``LinearAdjustment``. A member's size never comes from another member
   of its aggregate, as XTCE's reference names a parameter or argument;
   only an array's count may, under ``--match-implementation
   member-reference:yamcs``, as `reading-undefined-62`_ says. The value
   keeps its last bytes, its "extra bits ... truncated from the MSB
   (leftmost)";
   one shorter is refused or padded as `reading-incomplete-2`_ says.
   Where encoding computes the other value from the data's length (see
   "Sizes and counts from other fields" under `Supported XTCE`_), the
   value is kept whole and that value follows it, within its largest
   size. Where a ``DiscreteLookupList`` gives the size, its entries'
   comparisons are evaluated on the ``initialValue``\ s of the values
   they read, and the first entry that matches gives it; where none
   matches, the list's ``defaultValue`` does, as the schema says: "In
   the event that no lookup condition evaluates to true, then this value
   will be used" (XTCE 1.3 schema, ``DiscreteLookupListType``'s
   ``defaultValue``, lines 4797 and 4799, and
   ``ArgumentDiscreteLookupListType``'s, lines 1479 and 1481). A value
   whose lookup has a comparison that is a custom algorithm's or reads a
   raw value is refused. It is refused where the other
   value, or a value a lookup reads, has no ``initialValue``, or gives a
   size that is negative, not whole bytes or past its largest; where the
   packet's restriction criteria or argument assignments fix the other
   value at a value other than its ``initialValue``: give it the
   ``initialValue`` the packet fixes; where two packets that share the
   value would fit it differently, as one computes its size from its
   length and the other from another value: give it the ``initialValue``
   both fit it to; and in the cases under Initial values in
   `Limitations`_.
2. .. _reading-incomplete-2:

   **A binary** ``initialValue`` **shorter than its size**
   (`incomplete 2`_). By default, tcs-xtce refuses one as unsupported.
   ``--resolve-open initial-binary-short:pad`` pads it with zeros at the
   front, as a number is padded and as tcs-xtce did before, so that
   ``0A`` in a 16-bit field is ``00 0A``.
3. .. _reading-incomplete-3:

   **A value of a type without a data encoding in a packet**
   (`incomplete 3`_). tcs-xtce takes such a type where no packet lays
   it out, as for a local or derived value, and refuses as unsupported,
   naming the issue, a container or command that lays one out
   (``--resolve-open no-encoding:reject``, its only resolution): give the
   type a data encoding. No reasonable reading exists, as any size or
   layout given to such a value would be invented.
4. .. _reading-incomplete-4:

   **How long a day, a month and a year are** (`incomplete 4`_). Under
   ``--resolve-open calendar-units:mean``, tcs-xtce 0's reading, a day is
   86,400 seconds, the Gregorian calendar's day, which has no leap
   seconds; a month is the Gregorian calendar's mean month, 2,629,746
   seconds; and a year its mean year, 365.2425 days, 31,556,952 seconds,
   wherever they are: a time type's ``Encoding`` ``units``, the
   ``timeUnits`` of a time type's ``StaticAlarmRanges`` and
   ``ChangePerSecondAlarmRanges``, and the years, months and days of an
   ``xs:duration`` that gives a relative time's value (an
   ``initialValue``, or a value a comparison or an assignment gives).
   Leap seconds and leap days are left out of them.

   By default tcs-xtce refuses as unsupported each of those in days,
   months or years (``--resolve-open calendar-units:reject``), as the
   schema's ``TimeUnitsType`` says "It is best practice to avoid days,
   months, and years due to ambiguity involving leap seconds and leap
   days" (XTCE 1.3 schema, line 5628): a day with a leap second is
   86,401 seconds long. The reading of
   tcs-xtce 0 is ``calendar-units:mean``, which
   ``calendar-units:tcsxtce-0`` and ``all:tcsxtce-0`` give too. A
   ``CheckWindow``'s times, a ``timeOut`` and a ``suspenseTime``, also
   ``xs:duration`` values, are read into their parts and passed on (see
   Durations), with no length where they have years, months or days, so
   tcs-xtce takes years, months and days in them under every reading.

   Two other readings are possible, and may be added if a document needs
   them: calendar arithmetic, which adds a duration to a date as the
   Green Book's pointer to ``javax.xml.datatype`` suggests, and so needs
   the date it starts from, such as an absolute time's epoch; and a
   month of 30 days with a year of 365.

8. .. _reading-incomplete-8:

   **Extrapolating a spline** (`incomplete 8`_). A spline calibrator's
   ``extrapolate`` lets a raw value outside its points be calibrated, but
   neither the schema ("Extrapolation allows the closest outside point
   and the associated interpolation to extend outside of the range of
   the points", XTCE 1.3 schema, ``SplineCalibratorType``, line 2920) nor
   the Element Description ("the values after the end points ... will be
   extrapolated", 660.1-G-2, 4.3.2.2.6.2.5, p. 4-41) says fully what the
   value then is: whether a value below the first point, not "after" an
   end point, extrapolates too, and whether the end segment's line
   extends or the end point's value holds. Under ``--resolve-open
   spline-extrapolate:end-segment``, tcs-xtce 0's reading, a value below
   the first point or above the last extends the interpolation of the
   segment at that end: a straight line for order 1, and the segment's
   polynomial for a higher order. Under ``spline-extrapolate:clamp`` it
   takes the calibrated value of the nearer end point, and encoding
   refuses an engineering value outside the points' with
   ``Calibration``, as without ``extrapolate``. The two agree where the
   segment at each end is flat (order 0), which keeps its point's value
   either way.

   By default tcs-xtce refuses as unsupported a spline with
   ``extrapolate`` true and a segment at an end that isn't flat
   (``--resolve-open spline-extrapolate:reject``), whether or not its
   encoding can hold a raw value outside the points. The reading of
   tcs-xtce 0 is ``spline-extrapolate:end-segment``, which
   ``spline-extrapolate:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
   What a value outside the points is when ``extrapolate`` is false is
   left open too; tcs-xtce refuses it with ``Calibration``, as it did
   before, under every reading here.

11. .. _reading-incomplete-11:

    **Showing a value as text by its NumberFormat** (`incomplete 11`_).
    Two points every implementation of ``NumberFormat`` reaches have a
    reading each (see `Showing values as text: NumberFormat`_):

    * ``--resolve-open number-format-rounding``: a value with more
      fraction digits than ``maximumFractionDigits`` allows. Under
      ``half-even`` the digits kept are rounded to the nearest, a tie to
      an even last digit, as Java's ``DecimalFormat`` does by default;
      under ``half-up`` to the nearest, a tie towards positive infinity,
      as ``half-up`` rounds in ``calibrated-rounding``, so that 2.5 is 3
      and -2.5 is -2; and under ``truncate`` the digits beyond are
      dropped, which rounds towards zero. By default
      (``number-format-rounding:reject``) tcs-xtce refuses as
      unsupported a type whose values can have more fraction digits than
      its ``maximumFractionDigits``: a float type, unless it is held in
      an integer encoding without a calibrator, or ``maximumFractionDigits``
      is 1074 or more, which cuts no digit of a double. A value shown
      with the format, such as one a program gives the runtime, that has
      more digits is refused with ``Unformattable``.
    * ``--resolve-open number-format-negative``: a negative value in a
      ``numberBase`` of ``Hexadecimal``, ``Octal`` or ``Binary``. Under
      ``sign-magnitude`` the negative prefix and suffix are shown around
      the digits of the value's magnitude, as in base 10, so that -9 in
      octal is ``-11``; under ``twos-complement`` the digits are those of
      the value's two's complement at the size of the type's integer
      encoding, so that -1 in an 8-bit integer is ``ff`` in hexadecimal,
      its prefixes and suffixes as `reading-incomplete-15`_ says, and its
      size for other types as `reading-incomplete-16`_ says. By default
      (``number-format-negative:reject``) tcs-xtce refuses as
      unsupported such a type whose values can be negative;
      an unsigned type is not refused. A negative value shown with the
      format is refused with ``Unformattable``.

    Padding to ``minimumIntegerDigits`` is with zeros under every
    reading. A fraction in a base other than 10 is refused as unsupported,
    as no reading of it has been asked for. Neither issue has a reading
    of tcs-xtce 0, which ignored ``ToString``.

    The other points of ``NumberFormat`` that XTCE leaves open have
    readings of their own (see `Showing values as text: NumberFormat`_):
    a number base other than 10 also needs
    ``number-format-symbols:period-comma-lower``
    (`reading-undefined-124`_), and a two's complement may need
    `reading-incomplete-15`_ and `reading-incomplete-16`_. The runtimes'
    formats, which a program can make itself, take every reading as the
    document's do.

13. .. _reading-incomplete-13:

    **More integer digits than maximumIntegerDigits** (`incomplete
    13`_). By default tcs-xtce refuses as unsupported a type whose
    values can have more integer digits than its ``NumberFormat``'s
    ``maximumIntegerDigits`` (``--resolve-open
    number-format-overflow:reject``). Under ``value-error`` the document
    is read, and such a value is refused with ``Unformattable`` where it
    is shown; under ``all-digits`` every integer digit is shown, so that
    123 with a ``maximumIntegerDigits`` of 2 is ``123``. No reading drops
    the digits beyond, as Java's ``DecimalFormat`` does, since that
    shows another value. In scientific and engineering notation the
    integer digits counted are those before the power of ten. Both
    readings are tcs-xtce's own, applied alike in the generated Rust, C
    and Python and in the run-time codec.

14. .. _reading-incomplete-14:

    **A minimumIntegerDigits of 0** (`incomplete 14`_). By default
    tcs-xtce refuses as unsupported a type whose ``NumberFormat`` has a
    ``minimumIntegerDigits`` of 0 and whose values can have a zero
    integer part (``--resolve-open number-format-no-integer:reject``).
    Under ``bare-fraction`` such a value shows no integer digit, so that
    0.5 is ``.5`` and -0.5 ``-.5``, and zero itself shows as ``0``, so
    that its text is never empty. Scientific notation with a
    ``minimumIntegerDigits`` of 0 isn't supported under either. The
    reading is tcs-xtce's own, applied alike in the generated Rust, C
    and Python and in the run-time codec.

15. .. _reading-incomplete-15:

    **The prefix and suffix of a two's complement value** (`incomplete
    15`_). Under ``--resolve-open number-format-negative:twos-complement``
    tcs-xtce refuses by default as unsupported a type whose values can be
    negative where its ``NumberFormat`` has any prefix or suffix, the
    default ``negativePrefix`` of ``-`` included (``--resolve-open
    number-format-twos-affixes:reject``); the runtimes refuse with
    ``Unformattable`` a value of such a format, negative or positive,
    that would take a prefix or suffix. A type none of whose values can
    be negative shows no two's complement, and its positive values take
    the positive prefix and suffix under every reading; its generated
    format's ``negative`` is ``reject``. Under ``digits-only`` a
    negative value shows the digits of its two's complement alone, so
    that -1 in an 8-bit integer is ``ff`` in hexadecimal, and a positive
    value still takes the positive prefix and suffix, so that 5 with a
    ``positivePrefix`` of ``+`` is ``+5``. The reading is
    tcs-xtce's own, applied alike in the generated Rust, C and Python
    and in the run-time codec.

16. .. _reading-incomplete-16:

    **The size of a two's complement without an integer encoding**
    (`incomplete 16`_). Under ``--resolve-open
    number-format-negative:twos-complement`` tcs-xtce refuses by default
    as unsupported a type whose values can be negative where it isn't an
    integer type held in an integer encoding without a calibrator: a
    calibrated type, a float type, or one held as text
    (``--resolve-open number-format-twos-size:reject``). Under
    ``type-size`` the two's complement is taken at the type's own
    ``sizeInBits``, so that -1 in a float type of 64 bits shown in
    hexadecimal is sixteen ``f``; a type that doesn't write one, itself
    or through its base type, is refused as unsupported, naming it, as
    its schema default isn't assumed. A value beyond that size is
    refused with ``OutOfRange``. The
    reading is tcs-xtce's own, applied alike in the generated Rust, C
    and Python and in the run-time codec.

Containers and streams
~~~~~~~~~~~~~~~~~~~~~~

21. .. _reading-incomplete-21:

    **Where a message's criteria find their values** (`incomplete
    21`_). Messages are told apart by their ``MatchCriteria``; those
    that tell a packet apart with one another are a ``MessageSet``'s, or
    a service's. Where their containers differ, and the criteria compare
    a parameter that the containers don't all lay out at one place in a
    container they share, tcs-xtce refuses each such message as
    unsupported by default (``--resolve-open
    message-match-layout:reject``), naming the parameter and the
    messages. Under ``message-match-layout:each-candidate``, tcs-xtce
    0's reading, each message's criteria are tested in its own
    container, as a container derived from it, each where its container
    lays the parameter out; ``message-match-layout:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. Under ``shared-base`` the parameter
    must be laid out in a base container the messages' containers all
    derive from, and a message whose isn't is refused, naming
    ``each-candidate``; it accepts the documents ``reject`` does, where
    both readings agree. The readings are tcs-xtce's own, applied alike
    in the generated Rust, C and Python and in the run-time codec.

Documents
~~~~~~~~~

5. .. _reading-incomplete-5:

   **XInclude** (`incomplete 5`_). By default tcs-xtce refuses every
   ``xi:include`` as unsupported, naming it, its file and line
   (``--resolve-open xinclude:reject``). Under ``xinclude:xml`` it reads
   XInclude 1.0 (W3C Recommendation, second edition, 15 November 2006)
   with ``parse="xml"`` of a local file, as `Including documents:
   XInclude`_ describes: an ``xi:include`` stands for a SpaceSystem, as
   only a SpaceSystem may carry the ``xml:base`` that XInclude puts on
   what it includes (the XTCE 1.3 schema, line 151; the Element
   Description, 4.2.5, p. 4-3), and is replaced by the document element
   of the file its ``href`` names, relative to the including file. What
   is included is its document element alone, not the comments and
   processing instructions around it, which carry no meaning; no
   ``xml:base`` is added to it, as nothing tcs-xtce reads uses one. The
   other parts of XInclude are refused as not supported. tcs-xtce 0
   refused an ``xi:include`` as an element the schema doesn't allow,
   which ``xinclude:tcsxtce-0`` and ``all:tcsxtce-0`` give too, with a
   message that says what it is; that isn't a reading of its own, as it
   differs from ``reject`` only in the kind of refusal.

Alarms, algorithms and names
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

17. .. _reading-incomplete-17:

    **When an alarm that reads another parameter is evaluated again**
    (`incomplete 17`_). By default tcs-xtce refuses as unsupported an
    alarm whose ``AlarmConditions`` or ``ContextMatch`` reads a
    parameter that some packet holds without the alarm's own, naming
    both (``--resolve-open alarm-reevaluation:reject``); with
    ``--skip-unsupported`` the packet leaves the alarm out. Elsewhere
    every reading gives the same levels, and the alarm is evaluated as
    usual. Under ``alarm-reevaluation:same-packet``, tcs-xtce 0's
    reading, an alarm is evaluated when a packet holding its value is
    decoded, with that packet's values; ``alarm-reevaluation:tcsxtce-0``
    and ``all:tcsxtce-0`` give it too. Under
    ``alarm-reevaluation:own-update`` it is evaluated when its own
    parameter is updated, with the latest value of each other parameter,
    as XTCE says of a ``CustomAlarm``; in a packet that holds them all
    that is the packet's values, which is all tcs-xtce evaluates, so it
    gives what ``same-packet`` does. ``alarm-reevaluation:any-named``,
    evaluating the alarm again whenever a parameter it reads is
    updated, is refused as not implemented: in a packet without the
    alarm's own value it needs that value from an earlier packet. Under
    every reading, an alarm that reads a parameter its packet doesn't
    hold is unsupported, as before (see Alarms under `Supported XTCE`_).

18. .. _reading-incomplete-18:

    **A change alarm before enough samples exist** (`incomplete 18`_).
    By default tcs-xtce refuses, as unsupported, every
    ``ChangeAlarmRanges`` and ``ChangePerSecondAlarmRanges``, naming the
    alarm (``--resolve-open change-too-few:reject``), as every one meets
    samples with too few before them: its first ones.
    ``--resolve-open change-too-few:normal`` lets the change ranges raise
    nothing on such a sample, so that the value's level is normal unless
    another part of its alarm raises one, as tcs-xtce always has;
    ``tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    ``change-too-few:no-level`` gives the value no level at all on such a
    sample, as it isn't judged, whatever the rest of its alarm says: the
    monitor reports it as it reports an absent value (``None``,
    ``XTCE_PK_ABSENT``), records the sample for the changes to come, and
    leaves the runs that ``minViolations`` and ``minConformance`` count
    as they were. A monitor's first sample, and each sample until
    ``spanOfInterestInSamples`` are kept, has too few. Under
    ``--resolve-open change-sample-span:decimate``, these are the
    samples before the first one judged; a sample between those judged
    after it is `reading-incomplete-19`_'s.

19. .. _reading-incomplete-19:

    **A sample between those a change alarm judges** (`incomplete
    19`_). Under ``--resolve-open change-sample-span:decimate``, by
    default tcs-xtce refuses, as unsupported, every ``ChangeAlarmRanges``
    of a change per sample whose ``spanOfInterestInSamples`` is above 1,
    naming the alarm (``--resolve-open change-unjudged:reject``), as each
    meets samples between those it judges. Under the other readings of
    ``change-sample-span`` no sample falls between, and nothing is
    refused.
    ``change-unjudged:normal`` lets the change ranges raise nothing on
    such a sample, so that the value's level is normal unless another
    part of its alarm raises one. ``change-unjudged:no-level`` gives the
    value no level at all on such a sample, as ``change-too-few:no-level``
    does a sample with too few before it: the monitor reports it as it
    reports an absent value (``None``, ``XTCE_PK_ABSENT``), records the
    sample for the changes to come, and leaves the runs that
    ``minViolations`` and ``minConformance`` count as they were.
    ``change-unjudged:carry-previous`` gives the value the level the
    monitor last reported for it, as nothing new is known: the sample is
    recorded, and isn't counted. The samples before the first one judged
    have too few before them, and are ``change-too-few``'s
    (`reading-incomplete-18`_), not this issue's.

Ambiguous
---------


Bit layout
~~~~~~~~~~

1. .. _reading-ambiguous-1:

   **What** ``bitOrder`` **means** (`ambiguous 1`_). tcs-xtce follows the
   Element Description, which says which bit "is the first bit in the
   stream". Whether that order runs within each byte of the value or
   across the whole value is a further point, which ``--resolve-open
   bit-order-scope`` settles (`reading-ambiguous-2`_): ``per-byte`` reads
   it for each group of 8 bits, ``whole-value`` for the whole value, and
   the default, ``reject``, refuses a value where the two differ.
2. .. _reading-ambiguous-2:

   ``bitOrder`` **and** ``byteOrder`` **together** (`ambiguous 2`_).
   The readings differ only for a ``leastSignificantBitFirst`` value of
   more than a byte that is whole bytes, whose bytes aren't least
   significant first: by default tcs-xtce refuses one as unsupported
   (``--resolve-open bit-order-scope:reject``).
   ``bit-order-scope:per-byte`` takes the first reading, which the
   Element Description's example shows (4.3.2.2.5.4, p. 4-26, "Within
   each byte in this construction, the bits are ordered from low-bit
   first to high-bit"): the bits are reversed within each byte, and the
   bytes are in the order ``byteOrder`` gives, so a 16-bit value holding
   ``0x1234``, most significant byte first, is ``48 2C``;
   ``bit-order-scope:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
   ``bit-order-scope:whole-value`` takes the second (the same section,
   "The bit ordering applies to the entire construction"): the whole
   value's bits are reversed, its least significant bit sent first
   whatever ``byteOrder`` says, so the same value is ``2C 48``, as
   ``partial-bit-order:whole-value`` lays out a value that isn't whole bytes.
   A value whose bytes are least significant first is ``2C 48`` by both,
   and refused by neither.

   ``bit-order-scope`` governs integers, floats and a string's size tag,
   which is an integer in the string's bit order, its bytes most
   significant first. A value or size tag of more than a byte that isn't
   whole bytes is governed by ``partial-bit-order`` instead
   (`reading-undefined-3`_). A string's characters and binary data,
   which are bytes, not numbers, are governed by ``string-bit-order``
   (`reading-undefined-4`_), which says whether a
   ``leastSignificantBitFirst`` one is read at all; its size tag is then
   laid out as ``bit-order-scope`` or ``partial-bit-order`` says.
3. .. _reading-ambiguous-3:

   ``FixedValueEntry`` **values** (`ambiguous 3`_). tcs-xtce reads the
   value as a big-endian number and keeps its low ``sizeInBits`` bits, so
   ``A5`` in 4 bits is ``5``; a value with fewer bits than its size gets
   leading zeros, or with ``--resolve-open fixed-value-short:reject`` is
   refused.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open fixed-value-short:reject``); the reading above
   is ``fixed-value-short:zero-extend``, which ``fixed-value-short:tcsxtce-0``
   and ``all:tcsxtce-0`` give too.
4. .. _reading-ambiguous-4:

   **Array and aggregate layout** (`ambiguous 4`_). tcs-xtce packs array
   elements and aggregate members with no padding between them.

   Why no option: the XTCE 1.2 and 1.3 schemas call an aggregate's members
   contiguous and packed (XTCE 1.3 schema, ``AggregateDataType``, lines 3165 and
   3172), and no document gives a size to pad array elements by, so packing is
   the only layout that can be computed from what XTCE says.

Types and encodings
~~~~~~~~~~~~~~~~~~~

5. .. _reading-ambiguous-5:

   ``ThisParameterOperand`` **in a calibrator** (`ambiguous 5`_). tcs-xtce:
   the raw value, the calibrator's input, a reading of tcs-xtce's own. It
   is the only reasonable one: the calibrated value would be circular, as
   the calibrator computes it, though the schema calls the operand "the
   calibrator's value only" and says the raw value needs a
   ``ParameterInstanceRefOperand`` (XTCE 1.3 schema,
   ``MathOperationCalibratorType``, line 2866).

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open calibrator-this:reject``); the reading
   above is ``calibrator-this:raw``, which ``calibrator-this:tcsxtce-0``
   and ``all:tcsxtce-0`` give too.
6. .. _reading-ambiguous-6:

   **Spline orders above 1** (`ambiguous 6`_). tcs-xtce interpolates each
   segment with the polynomial through its first point and those after it,
   and a point's ``order`` applies to the segment that starts at it (see
   Calibrators under `Supported XTCE`_), a reading of tcs-xtce's own. The
   readings differ on a spline with a segment of order above 1, which may
   also be drawn as one spline with continuity, or by least squares, as
   the schema's "quadratic fit" (XTCE 1.3 schema, ``SplinePointType``,
   line 5597) and the Element Description's "a quadratic spline"
   (4.3.2.2.6.2.4, p. 4-41) suggest; and on one whose points' orders
   differ, where a point's own order may cover the segment after it or
   the one before. Splines of order 0 or 1 throughout are drawn alike by
   every reading. Other readings, such as a spline with continuity or a
   least-squares fit, can be added when a document needs one.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open spline-order:reject``); the reading
   above is ``spline-order:per-segment``, which ``spline-order:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
7. .. _reading-ambiguous-7:

   **An array's** ``StartingIndex`` (`ambiguous 7`_). The schema says
   "Indexes are zero based" (XTCE 1.3 schema, ``DimensionType``, line
   3423), but since XTCE 1.2 an array type's own dimensions may start at
   another index, and nothing says whether the dimension then holds
   ``EndingIndex`` - ``StartingIndex`` + 1 elements, indexed from
   ``StartingIndex``, or ``EndingIndex`` + 1 with the first ones absent.
   The two agree where every dimension of the type starts at 0. Under
   ``--resolve-open starting-index:offset``, tcs-xtce 0's reading,
   tcs-xtce's own, which follows the schema's word ``StartingIndex``,
   the dimension is ``EndingIndex`` - ``StartingIndex`` + 1 long, indexed
   from ``StartingIndex``. An entry's ``DimensionList``, which gives part
   of an array, is in the type's indexes under it.

   By default tcs-xtce refuses an array type with a dimension whose
   ``StartingIndex`` isn't a ``FixedValue`` of 0 as unsupported
   (``--resolve-open starting-index:reject``), one another value gives
   among them, as that value may not be 0; the reading of tcs-xtce 0 is
   ``starting-index:offset``, which ``starting-index:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
8. .. _reading-ambiguous-8:

   **Boolean values written in a document** (`ambiguous 8`_). The
   schema writes a comparison's, an assignment's and a ``NewValue``'s
   value as "boolean=xs:boolean" (XTCE 1.3 schema, ``ComparisonType``,
   line 4697), ``true``, ``false``, ``1`` or ``0``, as the Element
   Description does (660.1-G-2, 3.4.3.2.6, p. 3-9); but a boolean type
   names its values with ``oneStringValue`` and ``zeroStringValue``, and
   its ``initialValue`` "must match either the oneStringValue or the
   zeroStringValue" (XTCE 1.3 schema, ``BooleanDataType``, line 3404).
   The two forms agree on a value that is one of the type's strings and
   the same value as an ``xs:boolean``, as ``true`` is where the type's
   strings are ``true`` and ``false``. Under ``--resolve-open
   boolean-values:either``, tcs-xtce 0's reading, tcs-xtce's own, every
   value written in a document, an ``initialValue`` among them, may take
   either form: the type's ``oneStringValue`` or an ``xs:boolean`` true
   value is true, and otherwise its ``zeroStringValue`` or an
   ``xs:boolean`` false value is false.

   By default tcs-xtce refuses a value that is in one form and not the
   other, or that the two forms give different values, as unsupported
   (``--resolve-open boolean-values:reject``): with the schema's default
   strings, ``True`` and ``False``, that is every value. The reading of
   tcs-xtce 0 is ``boolean-values:either``, which
   ``boolean-values:tcsxtce-0`` and ``all:tcsxtce-0`` give too. A value
   in neither form is an issue under both.

22. .. _reading-ambiguous-22:

    **A boolean's engineering value** (`ambiguous 22`_). The Element
    Description writes a boolean's value as an ``xs:boolean`` ("For
    Boolean, xsd:boolean is used", 660.1-G-2, 3.4.3.2.6, p. 3-9), but the
    schema calls ``oneStringValue`` the "Enumeration string representing
    the 1 value" (XTCE 1.3 schema, ``BooleanDataType``, line 3410), which
    reads as the value being that text, as an enumeration's is its
    label. Under ``--resolve-open boolean-value:boolean``, tcs-xtce 0's
    reading, a boolean's engineering value is true for raw 1 and false
    for raw 0, in every language. Under ``boolean-value:string`` it is
    the text of ``oneStringValue`` for 1 and of ``zeroStringValue`` for
    0, both ways: the run-time codec's slots give and take that text, and
    refuse a boolean value, true or false, and any text that is neither
    string; text is compared with the strings only, so the text
    ``true`` is taken where ``oneStringValue`` is ``true``. Criteria, alarms
    and algorithms read the value as before, and the documents' boolean
    values are written as `reading-ambiguous-8`_ says. The generated
    code doesn't hold the text yet, and generating code for a mission
    with a boolean is refused under ``string``, as is the run-time
    codec's decoding or encoding of a value of such a type alone, outside
    a packet.

    By default tcs-xtce refuses every boolean type as unsupported
    (``--resolve-open boolean-value:reject``), as the readings give every
    boolean value differently. The reading of tcs-xtce 0 is
    ``boolean-value:boolean``, which ``boolean-value:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

18. .. _reading-ambiguous-18:

    **How the JSON** ``initialValue`` **of an array of several
    dimensions is laid out** (`ambiguous 18`_). By default, tcs-xtce
    refuses one as unsupported. ``--resolve-open json-dimensions:nested``
    reads it as Yamcs does: arrays inside arrays, the first dimension
    outermost, each with as many values as its dimension has.

23. .. _reading-ambiguous-23:

    **A calibrator's operand naming the calibrated value of its own
    parameter** (`ambiguous 23`_). By default tcs-xtce refuses a
    ``MathOperationCalibrator`` whose ``ParameterInstanceRefOperand``
    names the calibrated value of the parameter it calibrates
    (``useCalibratedValue`` true, its default) as unsupported
    (``--resolve-open calibrated-self:reject``).
    ``calibrated-self:circular`` reads it as the value the calibrator is
    computing, the schema's "current value" of instance 0 (XTCE 1.3
    schema, ``ParameterInstanceRefType``, line 1035), and refuses it as
    a loop, naming the calibrator's type and the parameter. The value the
    calibrator computed for the packet before, as the operand's "last
    received/assigned value" (``MathOperationCalibratorType``, line 2876)
    can be read, is a reasonable reading too, but isn't offered: it would
    need the calibrated value kept from one packet to the next, and costs
    too much. With ``useCalibratedValue="false"`` the operand names the
    raw value, the value being calibrated, and this point doesn't arise.

25. .. _reading-ambiguous-25:

    **What a float type's** ``sizeInBits`` **means** (`ambiguous 25`_).
    By default tcs-xtce refuses as unsupported a float parameter or
    argument type whose written ``sizeInBits`` is narrower than what the
    type may have to hold, where the readings differ (``--resolve-open
    float-type-size:reject``): narrower than a float encoding, such as 32
    with a 64-bit encoding; with an integer encoding, and no calibrator,
    whose largest magnitude is beyond the integers the float holds
    exactly, 2 to the 24th for 32 bits and the 53rd for 64, so that a
    25-bit two's complement or 28-bit packed BCD encoding passes for 32;
    or below 64 with a calibrator, or for a number held as text, either
    of which can give a value beyond any narrower float. A type that
    doesn't write the size is never refused, as its default, 32, is a
    hint.

    ``float-type-size:encoding-size`` takes the size as the schema's
    hint: the encoding or the calibration decides, and the value is a
    double, as tcs-xtce 0 read it; ``float-type-size:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. ``float-type-size:type-size`` takes a
    written size as real, as the Element Description does: with 32, a
    value decoded or encoded is rounded to the nearest 32-bit IEEE 754
    value, ties to even, and a finite one beyond that format's range is
    refused with ``OutOfRange``, decoding and encoding, in the generated
    Rust, C and Python and in the run-time codec. Its valid ranges are
    checked on the rounded value, and a raw value set as it is isn't
    rounded. With 64 or 128 the value is a double, as tcs-xtce holds
    every float.

108. .. _reading-ambiguous-108:

     **What a NUL is in UTF-16 and UTF-32** (`ambiguous 108`_). By default
     tcs-xtce refuses as unsupported a fixed-size UTF-16 or UTF-32 string
     that ``string-fixed-padding:strip-nul`` would end at its first NUL
     (``--resolve-open nul-width:reject``), as XTCE gives that NUL as the
     one byte ``00``, which there may be a zero byte or the NUL character.
     In US-ASCII, the single-byte sets and UTF-8 the two are the same, and
     nothing is refused. Under ``nul-width:whole-character`` the NUL is the
     character U+0000, a zero code unit, two zero bytes in UTF-16 and four
     in UTF-32, found only where a code unit starts, both when decoding and
     when writing a NUL after a shorter string. A zero byte that is part of
     a code unit ends nothing: the UTF-16BE field ``00 41 20 ac 00 00``
     holds ``A€``, and the UTF-32BE field ``00 00 03 a9 00 00 00 00``
     holds ``Ω``. It is what tcs-xtce 0's ``fixed-string:zero`` did, and
     ``nul-width:tcsxtce-0`` and ``all:tcsxtce-0`` give it. Reading a
     single zero byte as the end isn't offered: it would end most UTF-16
     text before its first character, and no other tool surveyed reads it
     so.

103. .. _reading-ambiguous-103:

     **The fraction digits without maximumFractionDigits** (`ambiguous
     103`_). By default tcs-xtce refuses as unsupported a type whose
     ``NumberFormat`` has no ``maximumFractionDigits`` and whose values
     can have a fraction, and refuses with ``Unformattable`` a value,
     such as one a program gives the runtime, whose exact digits and
     fewest digits differ (``--resolve-open
     number-format-unbounded:reject``); a value whose exact digits are
     its fewest, as 2.5's are, is shown under either. Under ``shortest``
     the fraction shows the fewest decimal digits that read back as the
     same double, as Rust's own formatting gives them, so that 0.1 is
     ``0.1`` and 1/3 is ``0.3333333333333333``; a whole value shows its
     exact integer digits, as it has no fraction, and in scientific
     notation its fewest digits, so that the double nearest 1e23 is
     ``1E23``. The digits are those of the float the value is: a single
     precision value's own fewest digits, so that the 32-bit float
     nearest 0.1 is ``0.1``, not the double's ``0.10000000149011612``. A
     value is single precision where the type's ``sizeInBits`` is 32 under
     ``--resolve-open float-type-size:type-size``, or, under its other
     readings, where it is held in a 32-bit ``IEEE754`` encoding with no
     calibrator; the runtimes' formats say so with a float size of 32,
     and show a value that isn't a single precision one as the double it
     is. The reading is tcs-xtce's own, applied
     alike in the generated Rust, C and Python and in the run-time
     codec.

Containers and streams
~~~~~~~~~~~~~~~~~~~~~~

9. .. _reading-ambiguous-9:

   **A container's** ``SizeInBits`` (`ambiguous 9`_). tcs-xtce follows
   the Element Description's Table 4-19: a container without a
   ``BinaryEncoding`` has its base's, and the size covers the whole
   packet, base containers' entries too. A concrete container with a
   size that others derive from is rejected by default (``--resolve-open
   inherited-size:reject``), as its own packet may take the size alone or
   share it with theirs; ``inherited-size:shared`` shares it: its own
   packet is padded to the size when no derived container matches, and
   each derived container's packet is padded to it too, its entries
   having to fit (see Containers under `Supported XTCE`_). A third
   reading, ``inherited-size:own-packet``, in which the size is its own
   packet's alone, is planned (see `Not implemented`_).
10. .. _reading-ambiguous-10:

    **The Verify and Check states** (`ambiguous 10`_). The schema's
    ``SyncStrategyType`` has the state machine stay in Verify "until a
    specified number of successive good sync markers are found" (XTCE 1.3
    schema, line 3076), ``verifyToLockGoodFrames``, 4 by default, but
    doesn't say whether the marker Search found is one of them, or what a
    missed marker in Verify does. The readings differ wherever Verify
    needs a good frame: wherever ``verifyToLockGoodFrames`` is above 0.
    With 0, every reading locks on the marker Search found.

    The schema's ``SyncStrategyType`` has Check go back to Lock "if the
    next sync marker is where it's expected within a specified number of
    frames" (XTCE 1.3 schema, line 3076): one good marker within
    ``checkToLockGoodFrames`` frames, while the attribute's name reads as
    that many good frames. The two agree where ``checkToLockGoodFrames``
    is 1, its default. Under ``--resolve-open sync-check:consecutive``,
    tcs-xtce 0's reading, tcs-xtce's own, which follows the attribute's
    name, Check needs ``checkToLockGoodFrames`` good markers in a row, and
    a miss sends it back to Search. Verify, too, needs good markers in a
    row, the marker Search found being the first of them, so that a
    ``verifyToLockGoodFrames`` of 1 locks on it; and a miss in Verify
    sends it back to Search, which looks again from the bit after that
    marker. One good marker within the frames isn't offered yet.

    By default tcs-xtce refuses as unsupported a fixed frame stream's
    ``SyncStrategy`` with a ``checkToLockGoodFrames`` above 1, or a
    ``verifyToLockGoodFrames`` above 0, given or by default
    (``--resolve-open sync-check:reject``); the reading of tcs-xtce 0 is
    ``sync-check:consecutive``, which ``sync-check:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
11. .. _reading-ambiguous-11:

    **What** ``reflectData`` **reflects** (`ambiguous 11`_). tcs-xtce
    takes it as the usual model of CRCs does, reflecting the bits of each
    byte.

    Why no option: reading ``reflectData`` as a byte order of the CRC's input
    would need a word size to order the bytes within, and XTCE never gives one,
    so reflecting the bits of each byte is the only reading that can be
    computed. ``reflectRemainder`` is a separate point, with its own option.

20. .. _reading-ambiguous-20:

    **Which bits of a container a segment holds** (`ambiguous 20`_).
    tcs-xtce puts a container back together from the
    ``ContainerSegmentRefEntry`` segments of one entry list when they add
    up to exactly its size (see Segments under `Supported XTCE`_). Then
    the two readings agree: laid from the container's start or counted
    back from its end, each segment holds the same bits, those after the
    segments before it in the order their ``order`` attributes give, or
    else in the order they come. They differ only when the segments add
    up to more than the container, so that one of them holds fewer bits
    than its ``sizeInBits``: the last, laid from the start, or the first,
    counted back from the end. tcs-xtce refuses such segments by default
    (``--resolve-open container-segment-bits:reject``), naming the issue.
    It refuses only segments that add up to more than their container,
    though less than two copies of it; those adding up to two copies or
    more are refused whatever the reading (see Segments under `Supported
    XTCE`_).
    ``container-segment-bits:first-bits`` lays the segments from the
    container's start, so that the last of them, in the order their
    ``order`` attributes give or else the order they come, is short;
    ``last-bits`` counts them back from its end, so that the first is.

    The user decided how many bits of the packet the short segment takes:
    only the bits of the container it holds, not its ``sizeInBits``, and
    the next entry follows right after them. 660.1-G-2 (4.3.4.8.6)
    describes a segment's size as cut back at the container's end, which
    leaves no bits over for the segment to hold. Where the segments have
    so many bits more than the container that the one left short would
    hold none of them, so that another would be short too, tcs-xtce
    refuses them as unsupported under either reading. Segments that add
    up to less than their container hold only part of it, the rest being
    in other packets, and are fields of their own whichever reading is
    taken. A segment with more bits than its container is refused as an
    issue, whichever end it is counted from.

24. .. _reading-ambiguous-24:

    **Which container a packet is when its base isn't abstract**
    (`ambiguous 24`_). By default tcs-xtce refuses a container that isn't
    abstract and that another container derives from (``--resolve-open
    non-abstract-base:reject``), naming it, with every container derived
    from it; making it abstract is the usual fix, as it is then no packet
    of its own. ``non-abstract-base:derived`` takes a packet that a
    derived container's criteria match as that container, and one that
    none matches as the base, as tcs-xtce always has; ``tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. ``non-abstract-base:base`` takes every
    packet whose criteria the base's own hold as the base: decoding never
    tries the containers derived from it, which can still be encoded.
    ``non-abstract-base:both``, Yamcs's reading, decodes as ``derived``
    does, and the packet is also each base it derives from that isn't
    abstract, which the run-time codec's ``Mission::also`` lists, nearest
    first (``xtce_dyn_also_count`` and ``xtce_dyn_also`` in C,
    ``Mission.also`` in Python); generated code reports the one container
    it decodes. ``Mission::unpack`` decodes a packet as the container it is
    given unless that is abstract; ``Mission::classify`` recognises it
    from any container, abstract or not, under each reading
    (``xtce_dyn_classify``, ``Mission.classify``).

107. .. _reading-ambiguous-107:

     **Values for the copies of a repeated entry** (`ambiguous 107`_). An
     entry with a ``RepeatEntry`` is decoded as a list of its copies, one
     value each, under every reading: a parameter's or argument's values,
     or for a ``ContainerRefEntry``, each copy's entries. Encoding is where
     the readings differ. Under ``--resolve-open repeat-encode:each-copy``,
     the reading tcs-xtce has always taken, the program gives a list with
     a value for each copy, and encoding fails with ``BadSize`` unless it
     holds as many as the count; a count another value gives is worked
     out from the list's length, and isn't a field of its own. Under
     ``repeat-encode:same-value`` the program gives a list of one value,
     which encoding writes into every copy, failing with ``BadSize`` for
     a list of any other length; a count another value gives is then a
     field of its own, which the program sets, as nothing else says how
     many copies there are. A list decoded under ``same-value`` holds
     every copy, and so must be cut to one value before it is encoded
     again. With ``X`` repeated 3 times, ``each-copy`` encodes [1, 2, 3]
     as 1, 2 and 3, and ``same-value`` encodes [7] as 7, 7 and 7.

     The one value is given as the list is: a ``Vec`` or ``FixedVec`` of
     one element in the generated Rust, a list of one in the generated
     Python, ``len`` 1 in the generated C, and in the run-time codec, the
     first copy's slots alone (``X[0]``, or each entry of ``Rec[0]``). A
     fixed-size list that ``each-copy`` starts full of the type's initial
     values starts empty under ``same-value``; one with an
     ``initialValue`` starts with that one value, as ``repeat-initial``
     concerns only ``each-copy``'s copies.

     By default tcs-xtce refuses, as unsupported, an entry with a
     ``RepeatEntry`` whose count can be above 1 (``--resolve-open
     repeat-encode:reject``), naming the entry and the readings. The
     document is refused when it is read, as the readings give the
     encoder of every such entry another interface, and give the
     generated code a count field under ``same-value`` that ``each-copy``
     has not, whatever count a packet turns out to have; a count another
     value gives is taken as able to be above 1. A fixed count of 1 is no
     repeat, and is accepted under every reading. The repeats of a
     segment entry are parts of one value (see `reading-undefined-87`_),
     and this doesn't apply to them. ``each-copy`` is tcs-xtce 0's
     reading, which ``repeat-encode:tcsxtce-0`` and ``all:tcsxtce-0`` give
     too. Both readings are tcs-xtce's own, applied alike in the generated
     Rust, C and Python and in the run-time codec.

109. .. _reading-ambiguous-109:

     **What** ``reflectRemainder`` **does to a CRC's remainder**
     (`ambiguous 109`_). By default tcs-xtce refuses a CRC of 2 bits or
     more with ``reflectRemainder="true"`` as unsupported
     (``--resolve-open remainder-reflect:reject``); on a 1-bit CRC every
     reading leaves the remainder as it is. ``remainder-reflect:bit-reflect``
     reverses the remainder's bits before the final XOR, as the usual model
     of CRCs does and as tcs-xtce always has; ``tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. ``remainder-reflect:byte-swap`` puts
     the remainder's bytes in the other order before the final XOR, where
     ``bit-reflect`` reverses its bits, and leaves a one-byte remainder as
     it is; it refuses a CRC that isn't a whole number of bytes, such as a
     12-bit one, as unsupported, with no other reading, as such a remainder
     has no bytes to swap. The final XOR is applied to the swapped
     remainder. ``--resolve-open crc-direction`` (`undefined 51`_) says
     only how the data is taken in, and this only what is done to the
     remainder, so each of its readings goes with each of these.

114. .. _reading-ambiguous-114:

     **What** ``badFramesToAutoInvert`` **counts** (`ambiguous 114`_).
     The schema's note on ``AutoInvert`` speaks of searching "for some
     number of bits" (XTCE 1.3 schema, line 2934), while
     ``badFramesToAutoInvert``, 1024 by default, counts frames. By
     default tcs-xtce refuses a fixed frame stream with an
     ``AutoInvert`` as unsupported (``--resolve-open
     auto-invert-count:reject``). Under
     ``auto-invert-count:bits-searched``, tcs-xtce 0's reading, Search
     inverts the bits after ``badFramesToAutoInvert`` frames' worth of
     bits without finding the sync pattern; under ``failed-verify``,
     after that many failed attempts to verify a pattern Search found,
     counted since the stream last locked or was inverted.

     Nor does XTCE say whether losing the lock undoes the inversion, so
     the same stream is refused as well by default (``--resolve-open
     auto-invert-lock-loss:reject``). Under
     ``auto-invert-lock-loss:keep``, tcs-xtce 0's reading, the next
     search goes on with the bits inverted; under ``revert``, the bits
     are taken as they come again. ``tcsxtce-0`` and ``all:tcsxtce-0``
     give ``bits-searched`` and ``keep``. The readings are tcs-xtce's
     own, applied alike in the generated Rust, C and Python and in the
     run-time codec: the ``FrameSpec`` of Rust, ``xtce_pk_frame_spec`` of
     C and ``FrameSync`` of Python carry them as ``invert_after``,
     ``invert_fails`` and ``invert_revert``.

Commands
~~~~~~~~

12. .. _reading-ambiguous-12:

    **Which names share a namespace** (`ambiguous 12`_). tcs-xtce follows
    the Element Description (3.3.2): the containers of a ``ContainerSet``,
    of a ``CommandContainerSet`` and of every ``MetaCommand`` in a
    SpaceSystem share one namespace, so two of one name are an issue, and
    a container reference names the nearest container of the name,
    whichever kind it is. A telemetry container can't hold a command's
    container, and a ``CommandContainerSet`` container extends a
    meta-command's only as ``--resolve-open command-container-extend``
    says (`contradictory 23`_); both are refused as unsupported by
    default.

19. .. _reading-ambiguous-19:

    **Whether a block and a meta-command may share a name**
    (`ambiguous 19`_). By default a ``BlockMetaCommand`` with the name of
    a meta-command in its SpaceSystem, its own or one a
    ``MetaCommandRef`` gives, is rejected; ``--resolve-open
    block-names:separate`` allows it, and a step or reference with the
    name then means the meta-command.

110. .. _reading-ambiguous-110:

     **Whether a** ``BlockMetaCommand`` **is one packet or one per step**
     (`ambiguous 110`_). By default tcs-xtce refuses, as
     unsupported, a ``BlockMetaCommand`` of more than one step, its
     nested blocks' steps counted under ``block-nesting:expand``, naming
     it (``--resolve-open block-packets:reject``); a block of one step is
     one packet under both readings. ``--resolve-open
     block-packets:per-step`` sends each step as a packet of its own, in
     order, as tcs-xtce's block API has always presented a block: steps,
     each with its meta-command and argument values, for the application
     to pack and send; ``tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
     ``block-packets:joined`` sends the steps as one packet, the steps'
     packets one after another, in order, with nothing between them.
     ``Mission::pack_block`` packs a block as its reading says, each
     step's arguments given the step's values and the others their
     ``ArgumentAssignment``\ s' or ``initialValue``\ s, and gives each
     packet to a function the caller passes: once for each step under
     ``per-step``, once under ``joined``; ``Mission.pack_block`` gives
     them in Python as a list, ``xtce_dyn_pack_block`` to a C function,
     and ``tcsxtce::pack_block`` in C++ as a vector. Packing a block
     allocates, as it reads the steps' values from their text; it is for
     tools.

Alarms, algorithms and names
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

13. .. _reading-ambiguous-13:

    **Inclusive bounds of alarm ranges** (`ambiguous 13`_). tcs-xtce
    follows the Element Description: outside, an inclusive bound is in
    alarm. ``--resolve-open alarm-bounds:bound-normal`` takes a range as ``[min,
    max]``, as Yamcs does, so a value at an inclusive bound is normal.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-bounds:reject``); the reading above is
    ``alarm-bounds:bound-in-alarm``, which ``alarm-bounds:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
14. .. _reading-ambiguous-14:

    **What** ``disabled`` **cuts short** (`ambiguous 14`_). The XTCE 1.3
    schema's annotation of ``disabled`` (on ``AlarmType``, the only
    source that speaks of it) has a disabled alarm definition leave the
    parameter's alarm empty and cut short the context matches after it
    and the default, so that no alarm is active. So, under every reading
    of `contradictory 82`_, a disabled ``ContextAlarm`` whose
    ``ContextMatch`` holds and that the search reaches ends the search
    with no alarm: under ``context-alarms:most-severe`` that holds even
    when other contexts whose matches hold raise levels, and under
    ``context-alarms:fall-through`` neither the contexts after it nor the
    default are tried. What the annotation leaves open is whether a
    disabled context whose own ``ContextMatch`` doesn't hold cuts short
    the rest too. tcs-xtce: it disables the parameter's alarm only when
    it is chosen, the first context in list order whose ``ContextMatch``
    holds, or, under ``most-severe`` and ``fall-through``, any context
    whose ``ContextMatch`` holds and that the search reaches;
    ``--resolve-open alarm-disabled:reached`` disables it whenever the
    search reaches the disabled context, whether or not its match holds.
    A context is reached when it is evaluated, in list order, before the
    search ends: under ``first-active`` when no context before it holds,
    under ``fall-through`` when none before it that holds raises a level,
    and under ``most-severe`` always, as that search evaluates every
    context; so under ``most-severe`` and ``reached``, a disabled
    context anywhere in the list disables the parameter's alarm.
    Disabled, no alarm is active, so the definition's ``minViolations``
    and ``minConformance`` count as 1, and a level raised before clears
    at once.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open alarm-disabled:reject``): a disabled
    context followed by another context or a default, or, under
    ``most-severe``, in a list with another context or a default. The
    reading above is
    ``alarm-disabled:chosen``, which ``alarm-disabled:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
15. .. _reading-ambiguous-15:

    **Algorithms of one name defined in place** (`ambiguous 15`_).
    tcs-xtce takes the reading the schema's note on algorithms supports,
    which all three versions of the schema give: an algorithm's name may
    be its reference to the code outside the document, so algorithms of
    one name are one algorithm, the same code, with one function however
    many places define it. The definitions must agree in what that
    function is: a criterion's, ``CustomAlgorithm``'s or
    ``CustomAlarm``'s definitions of one name must give it the same
    inputs (names and types), and a ``CustomAlgorithm``'s the same number
    of outputs; one name used as two kinds of algorithm, such as a
    transform and a criterion, is refused too, as one function can't be
    both. Each is refused as unsupported; give the algorithms names of
    their own. An ``AlgorithmText``, which tcs-xtce never runs, may
    differ. ``--resolve-open algorithm-names:reject`` refuses a second
    definition of a name, even one alike in all but where it is; one
    definition reached many times, as a base container's criterion is
    for each container derived from it, or a type's transform or alarm
    for each type that inherits it, is still one definition.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open algorithm-names:reject``); the reading above
    is ``algorithm-names:share``, which ``algorithm-names:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
16. .. _reading-ambiguous-16:

    **Which SpaceSystems an algorithm's name spans** (`ambiguous 16`_).
    By default, tcs-xtce refuses algorithms of one name defined in two
    SpaceSystems, where the readings differ, as unsupported; in one
    SpaceSystem the two readings agree. ``--resolve-open
    algorithm-scope:mission`` takes them as one algorithm across the
    mission, and ``algorithm-scope:space-system`` as one in each
    SpaceSystem. The application supplies a function by the algorithm's
    name, as ``algorithms()`` lists it: the name alone, or under
    ``algorithm-scope:space-system`` its qualified name, such as
    ``/Sat/Sub/X``.
17. .. _reading-ambiguous-17:

    **Whether the name or an** ``ExternalAlgorithmSet`` **says which code
    an algorithm is** (`ambiguous 17`_). tcs-xtce knows an algorithm's
    function by its name. By default it refuses, as unsupported, where
    reading the ``ExternalAlgorithmSet`` would differ: definitions of one
    name whose external algorithms differ (in ``implementationName`` or
    ``algorithmLocation``), and an external algorithm given for two
    names. ``--resolve-open external-algorithms:name`` goes by the name
    alone, as the external algorithms are for other ground systems.

26. .. _reading-ambiguous-26:

    **Whether the middle of an outside** ``AlarmMultiRanges`` **range is
    normal** (`ambiguous 26`_). A ``Range`` of the outside form puts in
    alarm the values beyond its minimum and maximum; the values between
    them are its middle. By default tcs-xtce refuses as unsupported an
    ``AlarmMultiRanges`` with such a range whose middle holds a value the
    type can have -- for an integer, one its encoding holds -- that no
    other range covers (``--resolve-open multi-range-inside:reject``). A
    range at ``normal`` over the middle settles it, and is the change to
    make to the document.

    ``multi-range-inside:normal-inside`` takes the middle as normal, as the
    schema's note on ``rangeForm`` draws the outside form; another range
    over part of it still raises that part to its own level.
    ``multi-range-inside:unspecified-inside`` takes the middle as in no
    range, which the schema calls non-normal, at the level
    ``--resolve-open multi-range-outside`` chooses (`undefined 43`_), as
    tcs-xtce 0 read it; ``multi-range-inside:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. Under it, ``multi-range-outside:reject``
    refuses the document instead.

104. .. _reading-ambiguous-104:

     **What counts as an update for an** ``OnParameterUpdateTrigger``
     (`ambiguous 104`_). By default tcs-xtce refuses as unsupported an
     algorithm that a packet triggers only by holding the parameter of
     one of its ``OnParameterUpdateTrigger`` elements, naming it
     (``--resolve-open trigger-update:reject``); one the packet's
     container triggers too is run, as every reading runs it. With
     ``--skip-unsupported`` that packet leaves it out. Under
     ``trigger-update:every-sample``, tcs-xtce 0's reading, every value
     the packet holds is an update, so each packet that holds the
     parameter runs the algorithm; ``trigger-update:tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. ``trigger-update:changed-value``,
     only a value that differs from the last, is refused as not
     implemented: it needs the value an earlier packet held, which a
     codec, decoding each packet alone, doesn't keep. Whether an
     algorithm's output, or a command's ``ParameterToSet``, counts as an
     update has no reading yet: an output triggers no algorithm in a
     packet, and tcs-xtce sets no parameter for a command.

105. .. _reading-ambiguous-105:

     **An** ``OnContainerUpdateTrigger`` **on a base container**
     (`ambiguous 105`_). By default tcs-xtce refuses as
     unsupported an algorithm whose ``OnContainerUpdateTrigger`` names a
     container that the packet's own derives from, where nothing else
     triggers it in that packet, naming both (``--resolve-open
     trigger-abstract-container:reject``); with ``--skip-unsupported``
     that packet leaves it out. Under
     ``trigger-abstract-container:derived-too``, tcs-xtce 0's reading,
     every container derived from the one named triggers it, as the
     Element Description says a Service's abstract container stands for
     those derived from it; ``trigger-abstract-container:tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. Under
     ``trigger-abstract-container:exact`` only a packet of the container
     named triggers it, so a trigger on an abstract container never
     fires.

106. .. _reading-ambiguous-106:

     **An algorithm's** ``triggerContainer`` (`ambiguous 106`_).
     tcs-xtce refuses as unsupported a ``CustomAlgorithm`` with a
     ``triggerContainer`` where a packet triggers it, naming it
     (``--resolve-open trigger-container:reject``), the only reading: no
     reading of the attribute is plainly meant, and each gives other
     outputs. Leave it out. tcs-xtce 0 read it and did nothing with it.

Contradictory
-------------


Bit layout
~~~~~~~~~~

1. .. _reading-contradictory-1:

   **A character set's own byte order and** ``byteOrder``
   (`contradictory 1`_). ``UTF-16`` and ``UTF-32`` are written with their
   mark, in the order ``byteOrder`` gives (``--resolve-open
   utf-byte-order:always-big-endian`` writes them big endian), read in the
   order the mark gives, and refused without one.

   A character set with a byte order of its own, ``UTF-16LE``,
   ``UTF-16BE``, ``UTF-32LE`` or ``UTF-32BE``, conflicts with a
   ``byteOrder`` that gives the other order, and, as the XTCE 1.2 and 1.3
   schemas give ``byteOrder`` the default ``mostSignificantByteFirst``,
   ``UTF-16LE`` and ``UTF-32LE`` conflict with an absent one too. By
   default, ``--resolve-open charset-byte-order:reject``, tcs-xtce refuses
   such an encoding as unsupported. The other readings each draw a
   warning:

   * ``charset-byte-order:charset-wins``: the character set's order is
     used, whether ``byteOrder`` is written or is the default. Source: the
     schema's annotations of ``UTF-16LE`` and the like ("will always be
     represented as little endian"). tcs-xtce 0 read it so, which
     ``charset-byte-order:tcsxtce-0`` and ``all:tcsxtce-0`` give too,
     without the warning where ``byteOrder`` is absent, as tcs-xtce 0
     gave none there.
   * ``charset-byte-order:attribute-wins``: ``byteOrder``'s order is used,
     the default ``mostSignificantByteFirst`` where it is absent. Source:
     the schema's ``byteOrder`` and its default.
   * ``charset-byte-order:written-wins``: a ``byteOrder`` written in the
     document wins over the character set's order, and the character
     set's order wins over the schema's default. Source: tcs-xtce's own.

   By default tcs-xtce refuses a document that relies on the mark as
   unsupported too (``--resolve-open utf-byte-order:reject``); the reading
   above is ``utf-byte-order:follow-byte-order``, which ``tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
2. .. _reading-contradictory-2:

   **A container's** ``BinaryEncoding`` (`contradictory 2`_). tcs-xtce
   reads only XTCE 1.3, whose ``ContainerBinaryDataEncodingType`` has no
   ``bitOrder`` or ``byteOrder``: it refuses either as an unexpected
   attribute, even where ``--match-implementation element-namespace:yamcs``
   reads an earlier version's elements, and refuses a document of XTCE 1.1
   or 1.2 otherwise, naming the converter, tcs-xtcee. Converting to 1.3,
   tcs-xtcee drops the ``bitOrder`` and byte order of a
   ``SequenceContainer``'s or a ``CommandContainer``'s ``BinaryEncoding``
   (an XTCE 1.1 ``ByteOrderList`` becoming ``byteOrder`` first) where they
   are the defaults, ``mostSignificantBitFirst`` and
   ``mostSignificantByteFirst``; any other it records as lost, which XTCE
   1.3 can't say, and refuses to convert without ``--allow-loss``, with
   which it drops it (see `converting between versions
   <tcs-xtcee.html#converting-between-versions>`__ in the tcs-xtcee
   manual).
3. .. _reading-contradictory-3:

   **The form of a byte order list** (`contradictory 3`_). tcs-xtce reads
   the ``byteOrder`` attribute, as XTCE 1.3 has it.

   Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
   p. 16), and the XTCE 1.3 schema has only the ``byteOrder`` attribute
   (line 3992), into which the Element Description itself says the element was
   reworked (4.3.2.2.5.4, p. 4-25); XTCE 1.1's ``ByteOrderList`` matters only
   for XTCE 1.1 documents.
4. .. _reading-contradictory-4:

   **The character sets** (`contradictory 4`_). tcs-xtce supports the
   schema's ten.

   Why no option: the XTCE 1.3 schema's enumeration (lines 4391 to 4420) is the
   list of values a document may hold, and the Element Description lists the
   same ten (4.3.2.2.5.5.2, p. 4-28); the text's "(UTF-8 or UTF-16)" (6.1.2.1,
   p. 7) is unchanged from XTCE 1.1, whose schema had only those two.
5. .. _reading-contradictory-5:

   **A location example** (`contradictory 5`_). tcs-xtce does the
   arithmetic: 60.

   Why no option: the example's own words and the schemas' ``previousEntry``
   give 60; its 50 is a slip in the sum, as 44 plus 16 is 60.

50. .. _reading-contradictory-50:

    **The order of an array's elements** (`contradictory 50`_). Under
    ``--resolve-open array-order:row-major``, tcs-xtce 0's reading,
    tcs-xtce follows the schema's ``DimensionListType`` (XTCE 1.3 schema,
    line 3449): the last dimension changes fastest. Under
    ``array-order:column-major`` it lays out every array of more than one
    dimension as the Element Description allows by agreement (4.3.4.8.9.1,
    p. 4-146: "It is up to the implementations that exchange the data to
    designate whether the definitions refer to row major order or column
    major order"): the first dimension changes fastest. The reading holds
    for the whole mission, in generated code and the run-time codec alike:
    where the elements lie in a packet, which element an index in a
    criterion, a ``DimensionList`` subset or a ``DynamicValue`` names, how a
    nested JSON ``initialValue`` is laid out, and the indices that name an
    element in the run-time codec's slots and in alarm entries, which stay
    in the document's order. A generated array's elements stay a flat list
    in the order the packet holds them.

    By default tcs-xtce refuses an array of more than one dimension as
    unsupported (``--resolve-open array-order:reject``), the case the
    readings differ on; the reading of tcs-xtce 0 is
    ``array-order:row-major``, which ``array-order:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

Types and encodings
~~~~~~~~~~~~~~~~~~~

6. .. _reading-contradictory-6:

   **Float formats and sizes** (`contradictory 6`_). tcs-xtce lays out
   ``IEEE754_1985`` and ``IEEE754`` alike of 16, 32, 64, 80 (x87's) or 128
   bits, ``MILSTD_1750A`` of 32 or 48, ``DEC`` of 32 (F_floating) or 64
   (D_floating), ``IBM`` of 32, 64 or 128 and ``TI`` of 16, 32 or 40, all
   sizes the Element Description lists for every format (4.3.2.2.5.7.1).
   A format with another of those sizes, such as a 16-bit
   ``MILSTD_1750A``, a 48-bit ``DEC``, a 64-bit ``TI`` or a 40-bit
   ``IEEE754``, is refused as unsupported (``--resolve-open
   float-format-size:reject``, its only resolution), whatever the other
   options: no reasonable reading exists, as none of XTCE's documents
   lays it out. That holds for a 64-bit ``MILSTD_1750A`` too, though the
   Element Description says "Setting the value to 'non-32' is a workaround
   for the MIL-1750A 48 bits" (4.3.2.2.5.7.3, p. 4-36), which could be
   read as a 48-bit value described as a 64-bit field: no document says
   where its 48 bits lie within the 64. Of the sizes
   it lays out, by default (``--resolve-open float-size:reject``) it
   refuses those the 1.3 schema's annotations on
   ``FloatEncodingSizeInBitsType`` say are "only valid" for other
   formats: a 16-bit ``IEEE754_1985`` (the default encoding) or ``TI``,
   an 80-bit ``IEEE754`` and a 128-bit ``IBM``; ``float-size:any-listed-size``
   takes them as the Element Description lists them. The Element
   Description's ancillary data changes nothing.
7. .. _reading-contradictory-7:

   **More than one size on a string** (`contradictory 7`_). tcs-xtce
   follows the schema: a size tag wins over a terminator, and a
   ``DynamicValue`` or ``DiscreteLookupList`` gives a terminated or tagged
   string's whole allocation in bits ("the container entry list allocation
   in bits", XTCE 1.3 schema, ``VariableStringType``), within which the
   terminator or tag ends its characters; ``--resolve-open
   string-sizes:reject`` refuses either, as the Element Description calls
   them errors.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open string-sizes:reject``); the reading above is
   ``string-sizes:tag-or-terminator``, which ``string-sizes:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.
8. .. _reading-contradictory-8:

   **What** ``SizeRangeInCharacters`` **restricts** (`contradictory 8`_).
   By default tcs-xtce rejects it, as unsupported, as it can't tell which
   of the three readings is meant. ``--resolve-open
   size-range:characters`` reads it as its name does, and as the public
   documents that use it (the BogusSAT documents, with ``minInclusive="1"
   maxInclusive="256"``) seem to: the least and most characters a value
   may have, counting Unicode code points, so that a character of
   several bytes is one. Decoding and encoding refuse a value outside it
   with ``OutOfRange``. A length in bits and a range of character codes
   aren't offered.
9. .. _reading-contradictory-9:

   **Inheriting a type through** ``baseType`` (`contradictory 9`_).
   tcs-xtce follows the Element Description, which alone says what
   happens to elements, and warns of what a type gives that it can't
   change (see Parameter and argument types under `Supported XTCE`_);
   ``--resolve-open base-type-merge:replace-or-merge`` reads types as Yamcs
   does, and as the schema's "any of which may be redefined" has it for
   attributes. A derived type's ``validRangeAppliesToCalibrated``, for
   one, is its base type's under the Element Description's rules, with a
   warning where it gives another, and its own under
   ``replace-or-merge``, with the ``ValidRange`` or ``ValidRangeSet`` it
   is on.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open base-type-merge:reject``); the reading above is
   ``base-type-merge:table-rules``, which ``base-type-merge:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.

   Under ``table-rules``, a choice of readings for a derived type's data
   encoding, ``--resolve-open derived-encoding``, is planned though not
   yet implemented (see `Not implemented`_).
10. .. _reading-contradictory-10:

    **An enumeration's value written as a number** (`contradictory 10`_).
    tcs-xtce takes a label, and otherwise reads the value as an integer,
    so a label that is itself a number wins over the value;
    ``--resolve-open enum-number`` chooses otherwise.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open enum-number:reject``); the reading above is
    ``enum-number:label-first``, which ``enum-number:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
11. .. _reading-contradictory-11:

    **A value too large for what it is compared with**
    (`contradictory 11`_). tcs-xtce follows the annotations of the value
    itself: a value outside what the type's encoding holds, or outside
    its ``ValidRange``, is an issue, so ``300`` compared with an 8-bit
    unsigned value is refused (see Criteria under `Supported XTCE`_);
    ``--resolve-open compare-range:truncate`` cuts it to the field's bits,
    as the ``ComparisonType`` annotation says.
12. .. _reading-contradictory-12:

    **Whether a time type needs an encoding** (`contradictory 12`_).
    By default tcs-xtce takes a time type without an ``Encoding`` where
    no packet lays it out, as for a local value, as the Element
    Description's ``MissionTimeType`` (9.2.1.3, p. 9-3) has none, and
    refuses as unsupported a packet that lays one out (``--resolve-open
    time-no-encoding:reject``), as tcs-xtce 0 did, which
    ``time-no-encoding:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    Under ``time-no-encoding:invalid`` every time type without an
    ``Encoding`` is an issue in the document, used or not, local or laid
    out, as the schema's annotation of ``BaseTimeDataType`` says: "if the
    time data type is not telemetered, it still must have a data encoding
    set". tcs-xtce supports all four encodings.

    No reading lays such a type out in a packet: one would have to invent
    its bits, such as 8 of them, which nothing in XTCE gives, or read it
    as `incomplete 3`_ leaves any type without an encoding, which has no
    reading either.
13. .. _reading-contradictory-13:

    **A context with no calibrator** (`contradictory 13`_). tcs-xtce
    follows the schema, which requires the context's ``Calibrator``.
    Where an encoding has no ``DefaultCalibrator`` and no context
    matches, see `reading-undefined-94`_.

    Why no option: no valid document can give a context calibrator without its
    ``Calibrator`` (XTCE 1.3 schema, line 4709), so none can rely on an empty
    change for a calibrator; the alarm side is `contradictory 82`_'s.
14. .. _reading-contradictory-14:

    ``ErrorDetectCorrect`` **in a data encoding** (`contradictory 14`_).
    tcs-xtce refuses a ``Parity`` there as unsupported (``--resolve-open
    encoding-parity:reject``, its only resolution), as the documents
    place its bits differently, and XTCE 1.3 deprecates the element
    there; give it in the container's ``BinaryEncoding``. A reading would
    cost too much: each numbering of the bits would need a parity layout
    used nowhere else, for an element XTCE 1.3 deprecates there. A CRC,
    checksum or XOR there is refused too (see `reading-undefined-63`_).

36. .. _reading-contradictory-36:

    **Table 4-6's signedness** (`contradictory 36`_). tcs-xtce reads its
    example's ``IntegerDataEncoding``, which gives no ``encoding``, as
    unsigned.

    Why no option: the schema's default ``encoding``, ``unsigned`` (XTCE 1.3
    schema, line 4157), decides the example, which gives none; the table's title
    is a copy of Table 4-5's.
37. .. _reading-contradictory-37:

    **Table 4-1's** ``@initialValue`` **row** (`contradictory 37`_). No
    reading needed: tcs-xtce takes the row to be about ``initialValue``,
    which a type inherits as it inherits any attribute (see Parameter and
    argument types under `Supported XTCE`_, and `contradictory 9`_).

    Why no option: the row's rule is a copy of the row above it; read as being
    about ``initialValue``, it agrees with the schema, under which a derived
    type inherits every attribute of its base type and may redefine any of them
    (XTCE 1.3 schema, line 3241).

39. .. _reading-contradictory-39:

    **The default** ``oneStringValue`` **and** ``zeroStringValue``
    (`contradictory 39`_). tcs-xtce follows the schema: ``True`` and
    ``False`` by default (see Booleans under `Supported XTCE`_);
    ``--resolve-open boolean-strings:lowercase`` takes the Element
    Description's ``true`` and ``false``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open boolean-strings:reject``); the reading above
    is ``boolean-strings:capitalized``, which ``boolean-strings:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
40. .. _reading-contradictory-40:

    **What an** ``Epoch`` **may be** (`contradictory 40`_). tcs-xtce
    follows the schema: an ``Epoch`` is ``TAI``, ``J2000``, ``UNIX``,
    ``GPS``, a date or a date and time (see Times under `Supported
    XTCE`_).

    Why no option: the XTCE 1.3 schema's union (line 4044) decides for an XTCE
    1.3 document; the Element Description describes XTCE 1.1's ``EpochType``,
    and its own list of XTCE 1.2's changes says the type was updated (2.3.2,
    p. 2-2).
41. .. _reading-contradictory-41:

    **Escapes in a string** ``initialValue`` (`contradictory 41`_).
    tcs-xtce reads C's simple escapes and ``\0``, and refuses octal,
    hexadecimal and universal-character escapes (``\ooo``, ``\x``, ``\u``
    and ``\U``), so the Element Description's ``\u`` is refused, unless
    ``--resolve-open string-escapes:full-escapes`` is given (see `undefined 23`_
    and Initial values under `Supported XTCE`_).
42. .. _reading-contradictory-42:

    **Element Description examples the schema refuses**
    (`contradictory 42`_). tcs-xtce follows the schema: its reader checks
    a document against the XTCE 1.3 schema, and refuses these examples.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), so an example the schema refuses is invalid, with nothing to read;
    those valid in XTCE 1.1 matter only for XTCE 1.1 documents.

47. .. _reading-contradictory-47:

    **The names of the integer encodings** (`contradictory 47`_).
    tcs-xtce reads the XTCE 1.2 and 1.3 schemas' names, ``unsigned``,
    ``twosComplement``, ``signMagnitude``, ``onesComplement``, ``BCD`` and
    ``packedBCD`` (see Integer encoding under `Supported XTCE`_). Its
    editor, tcs-xtcee, writes XTCE 1.1's ``twosCompliment`` and
    ``onesCompliment`` as ``twosComplement`` and ``onesComplement`` when
    it converts a document from XTCE 1.1, and back when it converts one to
    XTCE 1.1 (see `Converting between versions
    <tcs-xtcee.html#converting-between-versions>`__ in the tcs-xtcee
    manual).

    tcs-xtce refuses the other spellings -- the Element Description's
    ``signedMagnitude`` (Tables 4-6 and 4-15) and ``signed`` (Table
    4-18), and XTCE 1.1's ``twosCompliment`` and ``onesCompliment`` --
    as its check against the schema does, as an issue in the document,
    saying where each comes from and what the schema calls it. Refusal is
    the only choice, as no reading is reasonable: reading one as a schema
    name would accept a document that every XTCE schema refuses, and so
    contradict the schema, which tcs-xtce never does.

49. .. _reading-contradictory-49:

    **Who maps an enumeration's values to labels**
    (`contradictory 49`_). tcs-xtce maps labels to values as the
    ``EnumerationList`` gives them (see Parameter and argument types under
    `Supported XTCE`_).

    Why no option: the ``EnumerationList`` is the only mapping a document can
    give (XTCE 1.3 schema, ``ValueEnumerationType``, lines 5679 to 5693; Element
    Description, 4.3.2.4.3.6 to 4.3.2.4.3.9, pp. 4-78 and 4-79), and the
    sentence in 4.3.2.4.3.3 (p. 4-77) names no other.

51. .. _reading-contradictory-51:

    **Which types may have a** ``baseType`` (`contradictory 51`_). tcs-xtce
    follows the schema: a time type may have a ``baseType`` of its own kind.

    Why no option: the XTCE 1.2 and 1.3 schemas give the time types a
    ``baseType`` on purpose, with an annotation saying what it is for (XTCE 1.3
    schema, ``BaseTimeDataType``, line 3337), so tcs-xtce accepts one in an XTCE
    1.3 document; XTCE 1.1's rule belongs to the reading of XTCE 1.1 and 1.2
    documents.
52. .. _reading-contradictory-52:

    **Calibrators as named and aliased items** (`contradictory 52`_). tcs-xtce
    follows the schema, whose reader refuses an ``AliasSet`` on a calibrator.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), and the XTCE 1.3 schema's ``BaseCalibratorType`` (line 2791) has no
    ``AliasSet``; the Element Description describes XTCE 1.1's
    ``CalibratorType``, which matters only for XTCE 1.1 documents.
53. .. _reading-contradictory-53:

    ``changeThreshold`` **called a flag** (`contradictory 53`_). tcs-xtce
    follows the schema, whose reader takes a number, and otherwise ignores
    ``changeThreshold``, which changes no bits.

    Why no option: tcs-xtce computes nothing from ``changeThreshold``, so none
    of its output depends on the reading; the schema's types (XTCE 1.3 schema,
    lines 4075 and 4167) decide only what a document may hold.
54. .. _reading-contradictory-54:

    **What** ``signed`` **means, and its values** (`contradictory 54`_).
    tcs-xtce follows the schema: ``signed`` is a boolean that says whether a
    calibrated integer's value is signed, and the encoding alone says how the
    raw value is held. This covers ``BCD`` and ``packedBCD`` too: a signed
    type may have a BCD encoding, whose raw digits are unsigned, and a
    calibrator may give it negative values.

    A choice of readings, ``--resolve-open signed-encoding``, is planned
    though not yet implemented (see `Not implemented`_).
55. .. _reading-contradictory-55:

    **A** ``UTF-16`` **example without room for its mark** (`contradictory
    55`_). tcs-xtce follows the schema: the mark is inside the size, so the
    example's 176 bits hold 10 characters.

    Why no option: the schema (XTCE 1.3 schema, line 4397) and the Element
    Description's own note (4.3.2.4.2.7.2, p. 4-70) agree that the mark is part
    of the string's size; only the example miscounts.
56. .. _reading-contradictory-56:

    **A parameter without a** ``dataSource`` (`contradictory 56`_). No reading
    needed: tcs-xtce ignores ``dataSource`` (see `Not implemented`_), and a
    parameter in a packet must have an encoding, whatever its data source
    (`incomplete 3`_).

    Why no option: tcs-xtce ignores ``dataSource``, and a parameter in a packet
    needs an encoding whatever its source, so none of its output depends on the
    reading.
57. .. _reading-contradictory-57:

    **Which way a command's calibrator runs** (`contradictory 57`_).
    tcs-xtce 0 followed the schema: a calibrator maps the raw value to the
    engineering value, for arguments too, and encoding inverts it (see
    Calibrators under `Supported XTCE`_); its ``CalibratorType`` converts
    "a source data type raw/uncalibrated value ... to an engineering
    unit/calibrated value" (XTCE 1.3 schema, line 2815). This is
    ``--resolve-open command-calibrator:invert``.
    ``command-calibrator:direct`` follows the Element Description, whose
    command calibrators "take values that are already in their proper
    units and convert them to an encoding for uplink" (660.1-G-2,
    4.4.2.1, p. 4-160): the calibrator is evaluated on the engineering
    value to give the raw value, and decoding inverts it. The issue, and
    each reading, covers the calibrators of a command's types: an
    argument type's, and a parameter type's in a ``CommandMetaData``'s
    ``ParameterTypeSet``, as the Element Description's text on command
    calibrators covers both. A ``TelemetryMetaData``'s parameter types
    are always read as the schema says, whatever packet uses them.

    The two give the same bits only for a calibrator that is its own
    inverse, on an argument held as an integer: a polynomial ``x``, or,
    on an integer argument, ``a - x``, each exponent's term given at most
    once; and a context calibrator whose every calibrator is one. Any
    other calibrator, a linear one included, gives other bits: under
    ``invert``, ``y = 1 + 2x`` sends 3 for 7, and under ``direct``, 15. On
    a float argument, ``a - x`` gives a zero of either sign, and on an
    argument held as a float, ``x`` may too. A time argument's calibrator
    is refused under ``direct`` (see `Known limitations`_).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open command-calibrator:reject``); the
    reading of tcs-xtce 0 is ``command-calibrator:invert``, which
    ``command-calibrator:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

77. .. _reading-contradictory-77:

    **An aggregate member that is an array** (`contradictory 77`_).
    By default tcs-xtce refuses such a member as unsupported, naming the
    issue (``--resolve-open aggregate-array:reject``), as the schema's
    annotation of ``MemberType`` says it is "not supported"; tcs-xtce 0
    refused it too, and ``aggregate-array:tcsxtce-0`` and
    ``all:tcsxtce-0`` give that. ``--resolve-open aggregate-array:allow``
    lays it out as the Element Description allows (660.1-G-2,
    4.3.2.4.11.2, p. 4-110): packed, with no alignment or padding, as any
    member (`ambiguous 4`_). ``--match-implementation
    aggregate-array:yamcs`` does the same, as Yamcs does; as the two
    agree, both may be given, though ``aggregate-array:reject`` given
    with it is refused as giving the issue twice. Its size may come from a parameter or
    argument decoded before the aggregate, as any member's may; from
    another member of the same aggregate, or of one around it, only with
    ``member-reference:yamcs`` too (see `Matching other implementations: --match-implementation`_).

81. .. _reading-contradictory-81:

    **How an argument type's** ``ValidRangeSet`` **inherits**
    (`contradictory 81`_). Under ``--resolve-open
    valid-range-inheritance:override``, tcs-xtce 0's reading, an integer
    or float argument type's ``ValidRangeSet`` with ranges replaces its
    base type's, as the Green Book's Table 4-2 (p. 4-19) has a parameter
    type's ``ValidRange`` do, and as its 4.4.4.2 (p. 4-161) has argument
    types inherit as parameter types do. Under
    ``valid-range-inheritance:prepend`` its ranges come before its base
    type's, and a value is valid in any of them, as the same 4.4.4.2 says
    of the ``ValidRangeSet``: "Child items are to be prefixed to any
    parent content". Under ``valid-range-inheritance:intersect`` its
    ranges further bound its base type's, as the XTCE 1.1 schema's
    annotation of an argument type's ``ValidRangeSet`` says, "Used to
    further bound argument values inside the ValidRange for the overall
    Data Type" (XTCE 1.1 schema, lines 903 and 925): a value is valid
    where it lies in one of the type's ranges and in one of its base
    type's, and a type none of whose ranges overlaps any of its base
    type's is refused as invalid, as no value would be valid. The XTCE
    1.3 schema says nothing of it. A ``ValidRangeSet`` with no ranges
    isn't valid XTCE, as the schema requires at least one ``ValidRange``
    in it, and is refused when the document is read. Its
    ``validRangeAppliesToCalibrated`` is as ``--resolve-open
    base-type-merge`` reads it (see `reading-contradictory-9`_): its base
    type's under ``table-rules``, its own under ``replace-or-merge``.
    Under ``prepend`` and ``intersect``, a type whose ranges apply to
    calibrated values where its base type's apply to raw ones, or the
    other way, is refused as unsupported under either reading: the ranges
    they give apply to one kind of value only, so one set's ranges would
    be checked against the other kind of value, and bounding ranges of one
    kind of value by ranges of the other means nothing. Give both the same
    ``validRangeAppliesToCalibrated``, or the resolution ``override``.

    By default tcs-xtce refuses as unsupported an argument type that has
    a ``ValidRangeSet`` where its base type has one with ranges, the case
    the readings differ on (``--resolve-open
    valid-range-inheritance:reject``); the reading of tcs-xtce 0 is
    ``valid-range-inheritance:override``, which
    ``valid-range-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

86. .. _reading-contradictory-86:

    **A polynomial's terms by place or by exponent** (`contradictory
    86`_). A ``PolynomialCalibrator`` term's power is always its
    ``exponent``, whatever its place in the list, under every reading:
    a lone ``<Term coefficient="0.5" exponent="1"/>`` is 0.5x, terms of
    exponents 0 and 2 with none of 1 are 1 + x\ :sup:`2` for coefficients
    of 1, and terms out of order are read by their exponents. The
    schemas' annotation of the calibrator says the first coefficient
    goes with x\ :sup:`0`, the next with x\ :sup:`1` and so on; that
    describes the usual layout of a complete list in increasing order,
    not a rule, as read as a rule it would make the required
    ``exponent`` meaningless (the user, 2026-12-19). So no reading by
    place is offered: no reading of it is reasonable.

    What two or more terms of one exponent in one polynomial mean is
    said nowhere. By default tcs-xtce refuses such a calibrator as
    unsupported, naming the two terms and their exponent
    (``--resolve-open polynomial-terms:reject``). Under
    ``polynomial-terms:accumulate``, tcs-xtce 0's reading, every term
    counts, so their coefficients add: terms 1x, 2 and 3x are 2 + 4x;
    ``polynomial-terms:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    space_packet_parser 6.2.0 reads a polynomial so. Under
    ``polynomial-terms:override`` a later term of an exponent replaces
    an earlier one, so only the last counts, as Yamcs 5.14.2 and
    COSMOS (OpenC3) 7.6.0 read a polynomial, keeping one coefficient for
    each exponent: the same terms are 2 + 3x. Both readings are
    applied alike in the generated Rust, C and Python and in the
    run-time codec, encoding inverting the polynomial each gives.

Containers and streams
~~~~~~~~~~~~~~~~~~~~~~

15. .. _reading-contradictory-15:

    ``RepeatEntry`` ``Count`` (`contradictory 15`_). tcs-xtce: the count
    is the number of entries, as XTCE 1.3 says and Yamcs does; a fixed
    count below 1 is refused, and one another value gives may be 0, for
    no entries. ``--resolve-open repeat-count:count-extra`` reads it as the
    Element Description does, a count from a ``DiscreteLookupList`` too.
    A repeated container with no entries takes only the bits of its
    copies' ``Offset``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open repeat-count:reject``); the reading above is
    ``repeat-count:count-all``, which ``repeat-count:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
16. .. _reading-contradictory-16:

    ``RepeatEntry`` ``Offset`` (`contradictory 16`_). tcs-xtce: 0, as the
    schema says, with no gap after the last repeat.

    Why no option: an XTCE 1.3 document's ``Offset`` has the default its schema
    states, 0, with no space reserved after the last repeat (lines 5551 and
    5561); the ``offsetSizeInBits`` with a default of 1 that the Element
    Description describes is XTCE 1.1's, and matters only for XTCE 1.1
    documents.
17. .. _reading-contradictory-17:

    **Criteria on a derived container's own entries**
    (`contradictory 17`_). By default tcs-xtce follows the
    specification: criteria are on the base's values, and the Element
    Description's container, whose criteria compare an entry of its own,
    is refused as unsupported (``--resolve-open forward-condition:reject``;
    see `reading-contradictory-79`_).

    ``forward-condition:decode-then-test`` reads it as the Green Book does
    (660.1-G-2, 5.8.3, p. 5-29: unqualified references in a container's
    ``RestrictionCriteria`` "first refer to the entries in that
    container"; and its example in 4.3.4.9.3, p. 4-151): the derived
    container's own entries are decoded first, and then its criteria
    tested. Where they don't hold, the reader goes back to where it was
    and the next derived container is tried, as ``derived-match`` reads
    it (`reading-undefined-24`_); a packet too short for its entries
    while it is tried fails with ``Truncated`` (and the like), the
    restrictive choice, as which is meant hasn't been decided. Decoding
    the container itself tests the criteria once its entries are
    decoded, and fails with ``Mismatch`` where they don't hold. Encoding
    is unchanged: the program names the container, and a criterion that
    compares an own entry with ``==`` fixes it, as one on the base's
    values does, and others are checked. Only criteria that can't be
    compiled on the base's values are compiled on the container's own
    entries; the containers a ``ContainerRefEntry`` includes, and those
    ``dynamic-match:first`` and ``dynamic-match:overlay`` pick, are
    still refused where their criteria compare their own entries.
18. .. _reading-contradictory-18:

    ``NextContainer`` (`contradictory 18`_). tcs-xtce can't see the next
    packet: decoding the base never picks such a container, so it must be
    decoded directly. A ``NextContainer`` in a ``CommandContainer``'s
    ``RestrictionCriteria`` orders the packets a commanding system sends,
    which isn't a codec's work: it is refused as unsupported
    (``--resolve-open command-next-container:reject``, its only
    resolution; see Not planned under `Not implemented`_). A reading would
    cost too much: it would take the codec knowing which packets were
    sent before, which is the commanding system's to know.
19. .. _reading-contradictory-19:

    ``IndirectParameterRefEntry`` (`contradictory 19`_). tcs-xtce follows
    the second reading, an entry whose parameter the value of a
    ``ParameterInstance`` names.

    Why no option: the type's own annotation (XTCE 1.3 schema, line 574), its
    ``aliasNameSpace`` attribute (line 581), which has a use only when the
    instance's value names a parameter, and the Element Description (4.3.4.8.8,
    pp. 4-144 and 4-145) all make it a dwell entry; only the element's
    one-line annotation (lines 562 and 1836) differs, and a previous value has
    no meaning as bits being decoded.
20. .. _reading-contradictory-20:

    **Segment** ``order`` (`contradictory 20`_). tcs-xtce accepts 0, and
    puts the segments of lowest ``order`` in the most significant bits;
    ``--resolve-open segment-order:lsb-first`` puts them in the least.
21. .. _reading-contradictory-21:

    ``idlePattern`` (`contradictory 21`_). Under ``--resolve-open
    idle-pattern:whole-container`` tcs-xtce follows the Element
    Description, under which the pattern is that of a whole container
    sent when there is no telemetry, which a packet codec never makes, so
    it ignores it, and unallocated bits are zero (`undefined 6`_).

    By default tcs-xtce refuses as unsupported (``--resolve-open
    idle-pattern:reject``) a packet that may have bits no entry occupies
    (gaps, padding to a ``SizeInBits``, or the bits that round it up to
    whole octets, as ``unused-bits`` counts them) where its container, or a
    container it is derived from, has an ``idlePattern`` other than 0, as
    the schema puts the pattern in those bits. The reading of tcs-xtce 0 is
    ``idle-pattern:whole-container``, which ``idle-pattern:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. An ``idlePattern`` that isn't an integer
    as XTCE writes one (``FixedIntegerValueType``: base 10, or hexadecimal
    after ``0x``, octal after ``0o`` or binary after ``0b``) is refused as
    invalid under either reading.
22. .. _reading-contradictory-22:

    **Including an abstract container that others derive from**
    (`contradictory 22`_). By default tcs-xtce refuses a container that
    includes an abstract container others derive from as unsupported
    (``--resolve-open dynamic-match:reject``), as the Element Description
    gives two answers to what it includes.

    ``--resolve-open dynamic-match:first`` includes the abstract
    container's entries, then, of the concrete containers derived from
    it, the first in document order (with several documents, in the order
    they are given) whose ``RestrictionCriteria`` hold, with its own
    entries; where none holds, the abstract container's entries alone, as
    the Element Description says (4.3.4.8.5.2 b), p. 4-143, and 5.5, p.
    5-15: "If no child matches occur, the abstract container itself is
    inserted"). Taking the first is a reading of tcs-xtce's own: 5.5
    leaves "the order of evaluation of the conditions" to the
    implementer, and the Element Description's own reading, a union of
    every match, is ``overlay`` below. The two agree wherever at most one
    derived container matches.

    ``--resolve-open dynamic-match:overlay`` is the Element Description's
    reading: it includes the abstract container's entries, then the
    entries of every concrete container derived from it whose
    ``RestrictionCriteria`` hold, each starting where the first does,
    "literally one container overlays the other", so that together they
    take "a block large enough to hold the largest EntryList among them";
    where none holds, the abstract container's entries alone (4.3.4.8.5.2
    c), p. 4-143: "If multiple derived containers of that abstract
    container match, all will be dynamically included as a union"; 5.5,
    pp. 5-15 and 5-16). The Green Book's pattern with dynamic secondary
    header matching relies on it (6.2.5, p. 6-3, Figure 6-4). Decoding
    reads each match from the same start, and goes on after the one that
    ends furthest. Each derived container's entries are optional fields
    of the packet, present when its criteria hold, so that several
    matches give several sets of fields. Encoding writes each match from
    the same start, and refuses the packet with ``BadOverlay`` where
    their bits differ, as the Green Book doesn't say which wins; bits a
    match leaves unused count as zeros there. In the run-time codec, a
    parameter that two matches both hold has one value: decoding fails
    with ``BadOverlay`` where the two values decoded differ. The
    generated code keeps each as a field of its own.

    Under both, a container reached only as a candidate of an included
    abstract container, a concrete one derived directly from an abstract
    container that a ``ContainerRefEntry`` names, which none derives from
    in turn, is not a packet of its own, in the run-time codec and the
    generated code alike: its criteria may compare values only the
    including container holds, as the time stamp formats of the Green
    Book's pattern with dynamic secondary header matching do (6.2.5, p.
    6-3, Figure 6-4). Under ``dynamic-match:reject`` every concrete
    container is a packet, as such an entry is refused.

    Under both, a container derived from the abstract one that is
    abstract itself, or that others derive from in turn, is refused as
    unsupported, as the Element Description speaks only of the "derived
    concrete child containers" and what such a one includes isn't
    decided yet; so are a repeated ``ContainerRefEntry`` to the abstract
    container and a derived container with a ``BinaryEncoding`` (see
    `Not implemented`_). Yamcs includes the first derived container that
    matches, starting from the root of the included container's tree. No
    public document includes an abstract container so.

43. .. _reading-contradictory-43:

    **The stream example's sync pattern** (`contradictory 43`_). tcs-xtce
    truncates the pattern from the left, as the schema says, so the
    example's pattern is ``1D``, surely not what was meant (see Streams
    under `Supported XTCE`_).

    Why no option: the schema's rule (XTCE 1.3 schema, line 3107) is explicit,
    and only the example's length disagrees with it.
44. .. _reading-contradictory-44:

    **An** ``IncludeCondition`` **the 5.5 example doesn't have**
    (`contradictory 44`_). No reading needed: tcs-xtce reads the entry as
    it is written, with no ``IncludeCondition``, and refuses a container
    that includes an abstract container others derive from unless
    ``--resolve-open dynamic-match:first`` or ``dynamic-match:overlay``
    reads it (`contradictory 22`_).
45. .. _reading-contradictory-45:

    **"Otherwise it is always included"** (`contradictory 45`_). tcs-xtce
    reads it as XTCE 1.1 words it: an entry with an ``IncludeCondition``
    is included only when its condition holds, and one without is always
    included (see Include conditions under `Supported XTCE`_).

    Why no option: read literally, the clause would make an ``IncludeCondition``
    do nothing, which the schema's next sentence (XTCE 1.3 schema, line 689),
    XTCE 1.1's annotation (XTCE 1.1 schema, line 392) and the Element
    Description (4.3.4.8.10.4, p. 4-149; 5.3.4, p. 5-8) all deny.

48. .. _reading-contradictory-48:

    **Slips in the Element Description** (`contradictory 48`_). No
    reading needed: editorial. tcs-xtce reads ``signMagnitude``, which
    the Element Description's list of integer encodings leaves out, as
    the schemas define it.

    Why no option: the slips are editorial but one. Where a ``Parity`` with
    ``reference="end"`` sits matters only for a ``Parity`` in a data encoding,
    which `contradictory 14`_'s refusal covers (``--resolve-open
    encoding-parity:reject``); a container's ``Parity`` is held in the field its
    ``parameterRef`` names.

58. .. _reading-contradictory-58:

    **Where an array's dimensions are sized** (`contradictory 58`_). tcs-xtce
    follows the XTCE 1.2 and 1.3 schemas: an array type gives its dimensions'
    sizes, and an entry's ``DimensionList`` takes a subset of them.

    Why no option: the XTCE 1.3 schema requires the type's ``DimensionList``
    (line 890) and lets an entry's only take a subset of it (lines 414 and 416),
    and the Element Description's own 2.3.2 (p. 2-2) lists the change; its
    description is XTCE 1.1's, which matters only for XTCE 1.1 documents.
59. .. _reading-contradictory-59:

    **The form of a CRC's polynomial** (`contradictory 59`_). tcs-xtce follows
    the schema: the polynomial is ``hexBinary``.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), and the XTCE 1.3 schema's CRC ``Polynomial`` is ``hexBinary``
    (line 3924); the Element Description describes XTCE 1.1's form, which
    matters only for XTCE 1.1 documents.
60. .. _reading-contradictory-60:

    **A message's container and its** ``BaseContainer`` (`contradictory 60`_).
    By default tcs-xtce refuses as unsupported a message whose container
    has a ``BaseContainer`` that lays out values or has
    ``RestrictionCriteria`` (``--resolve-open message-container:reject``),
    where the readings differ: the schema's, that the message is its
    container with its bases' entries, and the Element Description's,
    that a ``BaseContainer`` "should be ignored for Message" (660.1-G-2,
    4.3.5, p. 4-155). A base that lays out nothing and has no criteria
    reads the same either way, and is taken.

    ``--resolve-open message-container:with-base`` takes the schema's
    reading, tcs-xtce 0's: the message is generated as a packet derived
    from its container, with the bases' entries and criteria.
    ``message-container:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.

    The Element Description's reading, the container's own entries alone,
    is not offered yet: the message would be a packet of its own, chosen
    by criteria on its own values, which the generated code and the
    run-time codec don't yet check after a packet's entries.
61. .. _reading-contradictory-61:

    **The inheritance example's abstract packet** (`contradictory 61`_).
    By default tcs-xtce follows the schema: an abstract container or
    meta-command is never a packet (``--resolve-open
    abstract-packet:reject``). The document isn't refused, as the
    readings differ only in what a program asks of the container: the
    generated code has no packet for it, the run-time codec refuses to
    pack one as unsupported, naming ``abstract-packet:pack``, and
    decoding a packet whose deepest match is abstract fails with
    ``NoMatch``. tcs-xtce 0 did the same, which ``abstract-packet:tcsxtce-0``
    and ``all:tcsxtce-0`` give.

    ``--resolve-open abstract-packet:pack`` reads the Green Book's
    inheritance example, whose abstract ``MyPacket1`` "constructs a packet
    with the three entries: ID, Length, and Volt" (660.1-G-2, 4.3.4.9.5.3,
    p. 4-154): an abstract container or meta-command is a packet of its
    own entries, with its bases', as a concrete one is. The generated code
    has a packet for it, and it is a member of its kind, so that decoding
    may end at it; the run-time codec packs it, and unpacking it still
    classifies a packet as one of those derived from it, as it does an
    abstract one, the packet being the abstract container itself where
    none of theirs holds. Everything tcs-xtce asks of a concrete
    container or meta-command is then asked of it too, such as a value
    for each argument it sends (`undefined 37`_). It changes nothing of
    a ``ContainerRefEntry`` to an abstract container
    (`contradictory 22`_), or of a ``BlockMetaCommand``'s step that names
    an abstract meta-command, which is refused under every resolution
    (`undefined 60`_).

79. .. _reading-contradictory-79:

    **A condition on a value that comes later** (`contradictory 79`_).
    tcs-xtce refuses a criterion, an ``IncludeCondition`` or an
    ``IndirectParameterRefEntry`` on a value the telemetry packet decodes
    after it as unsupported (``--resolve-open forward-condition:reject``),
    citing the Green Book (5.8.4). For an ``IndirectParameterRefEntry`` or
    a lookup's criteria no reading is reasonable, as the value isn't known
    when the condition is, and they are refused under every resolution.
    For an ``IncludeCondition`` one is, though not yet implemented (see
    `Not implemented`_): ``forward-condition:history`` would test it
    against the parameter's value from the last packet that held it, as
    the Green Book reads an instance of zero, "the last decommutated value
    of the named Parameter (Last Recorded Value)" (660.1-G-2, 3.4.4, p.
    3-18), and a reference no entry of the container answers, which "refers
    to a conceptual received telemetry table" (5.8.3, p. 5-29). Until it
    is, such an ``IncludeCondition`` is refused under every resolution. For
    a derived container's
    ``RestrictionCriteria`` on its own entries, one is:
    ``decode-then-test`` decodes the derived container's entries first,
    then tests its criteria, as the Green Book's 5.8.3 (p. 5-29:
    unqualified references "first refer to the entries in that
    container") and its example in 4.3.4.9.3 (p. 4-151) read them (see
    `reading-contradictory-17`_). A value the packet doesn't hold at all
    is refused as unsupported (see `Not implemented`_). A
    ``MathOperationCalibrator``'s operand naming a value decoded later is
    not a condition: it is an input with no value yet (see
    `reading-undefined-85`_).

    For such ``RestrictionCriteria``, ``forward-condition:history`` is
    planned too, though not yet implemented (see `Not implemented`_): the
    criteria would be tested before the derived container's entries are
    decoded, against the value each names from the last packet that held
    it, as Yamcs tests them.

    A command's ``IncludeCondition`` may compare an argument whose entry
    comes after it in the ``CommandContainer``, as one sending a
    ``Payload`` only when a later ``Mode`` is 2 does. ``reject``, the
    default, refuses it as unsupported, as ``decode-then-test`` does too,
    which reads telemetry's criteria alone. ``forward-condition:given-value``
    reads it for building the command: encoding tests the condition
    against the value the program gives the later argument, as it gives
    every argument before encoding starts. Decoding a received command
    can't, as the later argument isn't read yet where the condition is, so
    decoding such a command fails with ``Undecodable``
    (``XTCE_PK_UNDECODABLE`` in C), in the run-time codec and in the
    generated Rust, C and Python alike: it can be built, not decoded.
    Only an argument whose later entry holds it whole and once is read
    so; one whose entry is repeated or holds part of an array, one the
    command's entries never hold, and one an included container or a
    derived meta-command holds, stay refused under every resolution.

Commands
~~~~~~~~

23. .. _reading-contradictory-23:

    **Referring to a meta-command's** ``CommandContainer``
    (`contradictory 23`_). tcs-xtce allows a command's
    ``ContainerRefEntry`` to one. A ``ContainerRefEntry`` or
    ``BaseContainer`` in telemetry that names one is rejected
    (``--resolve-open telemetry-command-container:reject``, its only
    resolution): no reasonable reading exists, as telemetry holds
    parameters, and nothing says what an argument entry decoded from
    telemetry would be the value of. A ``CommandContainer`` of a
    meta-command without a ``BaseMetaCommand`` that extends another
    meta-command's is `undefined 73`_.

    A ``CommandContainerSet`` container whose ``BaseContainer`` names a
    meta-command's ``CommandContainer`` is what the Element Description
    calls "legal" (660.1-G-2, 4.4.6.2, p. 4-181) and the schema forbids,
    as that container "is private" (XTCE 1.3 schema, ``MetaCommandType``,
    line 2039); nor does either say whose arguments the extended
    container's ``ArgumentRefEntry`` elements then hold. By default
    tcs-xtce refuses such a container as unsupported (``--resolve-open
    command-container-extend:reject``); tcs-xtce 0 refused it too. Under
    ``command-container-extend:own-arguments``, which follows the Element
    Description, a command that includes or extends the
    ``CommandContainerSet`` container holds the extended container
    first, its ``ArgumentRefEntry`` elements taken as that command's own
    arguments of the same names, refusing one it hasn't, as
    ``foreign-command-container:own-arguments`` takes them
    (`reading-undefined-73`_); what that container extends in turn is
    read as ``foreign-command-container`` says, and its meta-command must
    have no ``BaseMetaCommand``. Generated code and the run-time codec
    read it alike. A ``CommandContainerSet`` container a command repeats
    is refused under ``own-arguments`` (see `Known limitations`_).
24. .. _reading-contradictory-24:

    **Whether** ``ArgumentAssignmentList`` **is required**
    (`contradictory 24`_). tcs-xtce follows the schema, whose
    ``ArgumentAssignmentList`` has ``minOccurs="0"``: it may be left out,
    and the derived meta-command then assigns none of its bases'
    arguments. The annotation of ``BaseMetaCommandType`` calls the list
    required. The readings differ on a ``BaseMetaCommand`` with no
    ``ArgumentAssignmentList``; one that assigns only some of the base's
    arguments is valid under both, as the list, when given, needs only
    one ``ArgumentAssignment``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open base-assignments:reject``); the reading
    above is ``base-assignments:optional``, which
    ``base-assignments:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
25. .. _reading-contradictory-25:

    **Inheriting a** ``CommandContainer`` (`contradictory 25`_). tcs-xtce:
    a meta-command without a ``CommandContainer`` has its base's, and a
    ``CommandContainer`` without a ``BaseContainer`` doesn't extend the
    base's container, as the Element Description says;
    ``--resolve-open command-container-base:extend`` makes it extend it, as
    Yamcs reads it.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open command-container-base:reject``); the reading
    above is ``command-container-base:no-extend``, which
    ``command-container-base:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

62. .. _reading-contradictory-62:

    ``SystemName`` **on an argument** (`contradictory 62`_). tcs-xtce follows
    the schema, whose reader refuses a ``SystemName`` on an argument.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), which gives ``SystemName`` only to ``ParameterProperties`` and
    ``MetaCommand`` (XTCE 1.3 schema, lines 1049 and 2049), so an argument with
    one is invalid, with nothing to read.
63. .. _reading-contradictory-63:

    **The significance levels, and what they mean** (`contradictory 63`_).
    tcs-xtce follows the XTCE 1.2 and 1.3 schemas: a ``consequenceLevel``
    is one of ``normal``, ``vital``, ``critical``, ``forbidden``,
    ``user1`` and ``user2``, ``normal`` when not given, and is reported
    as given, with no meaning attached; what a level demands is the
    application's to decide. The specifications' levels (``none``,
    ``watch``, ``warning``, ``distress`` and ``severe``) are refused by
    the reader.

    Why no option: tcs-xtce reports a ``consequenceLevel`` as written and never
    acts on it, so none of its output depends on the reading; a program that
    acts on it meets the point itself.
64. .. _reading-contradictory-64:

    **Which way a transmission constraint works** (`contradictory 64`_). No
    reading needed: tcs-xtce reports a transmission constraint's condition
    as data and never acts on it (see Sending a command under `Supported
    XTCE`_), so the application decides whether a true condition allows
    sending or blocks it.

    ``--resolve-open constraint-sense``, which would let tcs-xtce report
    the reading an application should apply, is planned though not yet
    implemented (see `Not implemented`_).
65. .. _reading-contradictory-65:

    **A transmission constraint's** ``timeOut`` (`contradictory 65`_). No
    reading needed: tcs-xtce reports a transmission constraint's
    ``timeOut`` as data and never acts on it (see Sending a command under
    `Supported XTCE`_), so the application decides whether the command
    fails or may be sent when the time runs out.

    Why no option: tcs-xtce reports a transmission constraint's ``timeOut`` as
    written and never acts on it, so none of its output depends on the reading;
    a program that acts on it meets the point itself.
66. .. _reading-contradictory-66:

    **Inheriting constraints, verifiers and parameters to set** (`contradictory
    66`_). For verifiers, a stage of one verifier is the derived
    meta-command's own, as every source agrees. Where both it and its base
    give Complete verifiers, or both give Execution verifiers, tcs-xtce
    rejects the meta-command; ``--resolve-open verifier-inheritance``
    combines them as the schema, the specification or the Element
    Description says (see `Resolving open issues: --resolve-open`_).
    Yamcs keeps the base's verifier of a stage and
    drops the derived command's, against all three, and keeps only the
    first of several Complete verifiers with no names, taking a named
    verifier's stage to be its name;
    ``--match-implementation verifier-inheritance:yamcs`` copies it.
    tcs-xtce reports transmission constraints and parameters to set as
    data (see Sending a command under `Supported XTCE`_): a meta-command's
    transmission constraints come first, then each base's in turn, as
    `reading-undefined-57`_ says, and its parameters to set combine with
    its bases' as `reading-contradictory-75`_ says.
67. .. _reading-contradictory-67:

    ``verificationProgressPercentage`` **at other stages** (`contradictory
    67`_). The attribute is an ``Interlock``'s, which tcs-xtce reports as
    data and never acts on (see Sending a command under `Supported
    XTCE`_). A ``verificationProgressPercentage`` with a stage other than
    ``queued`` or ``executing`` is reported as given, with a warning, as
    the Element Description allows (4.4.5.3.5.4, p. 4-174, whose example
    pairs it with ``complete``); the schema says it applies only to
    ``queued`` and ``executing``. The readings differ on an ``Interlock``,
    a meta-command's own or inherited, with such a percentage.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open progress-stage:reject``); the reading
    above is ``progress-stage:as-given``, which
    ``progress-stage:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
68. .. _reading-contradictory-68:

    **What a verifier's** ``ContainerRef`` **means** (`contradictory 68`_). No
    reading needed: tcs-xtce reports a verifier's container and its
    ``CheckWindow`` as data and evaluates neither, so the application may
    take the container's arrival as passing the verifier, as the schema
    says, or as starting its check, as the Element Description's example
    does.

    Why no option: tcs-xtce reports a verifier's ``ContainerRef`` as written and
    never acts on it, so none of its output depends on the reading; a program
    that acts on it meets the point itself.

74. .. _reading-contradictory-74:

    **Whether a base meta-command's significance adds to its own**
    (`contradictory 74`_). tcs-xtce reports every significance along the
    chain of base meta-commands, the derived command's own first, each
    marked with the meta-command that gives it, so the application may
    read either way. ``Mission::default_significance`` gives the Element
    Description's reading of the default: the command's own
    ``DefaultSignificance``, else its nearest base's.
    ``Mission::default_significances`` gives the defaults as
    ``--resolve-open significance-inheritance`` reads them: under
    ``override``, the Element Description's reading, that one alone;
    under ``additive``, the specification's, every
    ``DefaultSignificance`` on the chain, the command's own first. The C
    bridge (``xtce_dyn_default_significance_count`` and
    ``xtce_dyn_default_significance_at``, which give each one's place
    among ``xtce_dyn_significance``'s), the C++ wrapper and the Python
    bridge (``default_significances``) give the same. No order of the
    levels is needed, which XTCE doesn't give (`contradictory 63`_);
    deciding what several defaults mean together is the application's.

    By default tcs-xtce refuses a meta-command with more than one
    ``DefaultSignificance`` on its chain of bases as unsupported
    (``--resolve-open significance-inheritance:reject``), where the
    readings differ; ``significance-inheritance:override``, the reading
    of tcs-xtce 0's ``default_significance``, is what
    ``significance-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give.
    Every significance is reported under each reading.
75. .. _reading-contradictory-75:

    **Where a base meta-command's parameters to set go**
    (`contradictory 75`_). Where only one meta-command along the chain
    gives parameters to set, they are taken as they are. Where more than
    one does, the document is rejected; ``--resolve-open
    parameter-to-set-inheritance:base-first-all`` appends each derived
    command's to its base's, keeping all, and ``own-first-replace`` puts the
    derived command's first, each replacing a base's for the same
    parameter.

76. .. _reading-contradictory-76:

    **How a block's step gives argument values** (`contradictory 76`_).
    tcs-xtce follows the schemas: a step's values are in an
    ``ArgumentAssignmentList``. A step with the Element Description's
    ``ArgumentList`` is refused, with a message that says it is that
    example's form and what to write instead.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), which has only the ``ArgumentAssignmentList`` (XTCE 1.3 schema,
    ``MetaCommandStepType``, line 2033), so the example's form is invalid, with
    nothing to read; tcs-xtce's refusal already says what to write.

80. .. _reading-contradictory-80:

    ``CommandContainer`` **extending another than its**
    ``BaseMetaCommand``'s (`contradictory 80`_). A ``CommandContainer`` of
    a meta-command with a ``BaseMetaCommand`` whose ``BaseContainer``
    names a container other than its ``BaseMetaCommand``'s (or, through
    bases with no ``CommandContainer`` of their own, theirs) is rejected
    by default (``--resolve-open command-base-other:reject``), as the
    schema's annotation and the Green Book (4.4.5.2.4.1, p. 4-165) say
    it names the ``BaseMetaCommand``'s, while the schema's type and the
    same paragraph allow any container. ``command-base-other:named``
    follows the schema's type: it takes the container named as its only
    base, a reading of tcs-xtce's own where nothing says more: the packet
    is that container's entries, then its own, and the
    ``BaseMetaCommand``'s container isn't included, though its arguments
    and argument assignments are still inherited. Another meta-command's
    container named so is then read as `undefined 73`_ says, under
    ``foreign-command-container``. A command that includes such a
    meta-command's container reads it the same way.

Alarms, algorithms and names
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

26. .. _reading-contradictory-26:

    **The default of** ``minConformance`` (`contradictory 26`_). tcs-xtce:
    1, the XTCE 1.3 schema's default; ``--resolve-open
    min-conformance:min-violations`` takes ``minViolations``, as the
    annotation says and XTCE 1.2 alone does.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open min-conformance:reject``); the reading above
    is ``min-conformance:one``, which ``min-conformance:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
27. .. _reading-contradictory-27:

    **Change alarms: absolute or signed** (`contradictory 27`_). tcs-xtce
    compares the signed change with the ranges as given, as the Element
    Description's examples do: "severe range: x <= -10 and x >= 10"
    (660.1-G-2, 4.3.2.3.7.4, p. 4-61, and 4.3.2.3.7.5, p. 4-62).
    ``--resolve-open change-sign:absolute`` compares the change's absolute
    value with them, as the schema says: "it is further assumed the
    absolute value of each range and sampled value it taken to evaluate
    the alarm" (XTCE 1.3 schema, ``ChangeAlarmRangesType``, line 5920).
    The two agree on a range symmetric about zero, its minimum the
    negative of its maximum, both inclusive or both exclusive: such a
    range holds a change exactly when it holds the change's absolute
    value. On any other range they differ, for changes of one sign at
    least. Under ``absolute``, a range with a negative bound that isn't
    symmetric about zero is refused as unsupported, as nothing says what
    the absolute value of such a range is; ranges with bounds of 0 or
    more, as the schema's annotation sets them with ``maxInclusive``, are
    compared as given. ``ChangePerSecondAlarmRanges``, whose type says
    nothing of absolute values, compares the signed change.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open change-sign:reject``); the reading above
    is ``change-sign:signed``, which ``change-sign:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
28. .. _reading-contradictory-28:

    **Instance 0** (`contradictory 28`_). tcs-xtce: the value decoded last
    before the reference; ``--resolve-open instance-zero:first-in-packet`` takes
    the first in the packet, as the schema says.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open instance-zero:reject``); the reading above is
    ``instance-zero:last``, which ``instance-zero:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
29. .. _reading-contradictory-29:

    **Where an unqualified name is looked for** (`contradictory 29`_).
    tcs-xtce searches upward for an unqualified name, as the Element
    Description says (``--resolve-open name-scope:local`` looks in its
    SpaceSystem alone, as the schema says). An unqualified
    ``namespace:alias`` reference, read so under ``--resolve-open
    alias-refs:namespace``, is a name too, and is looked for in the same
    places. The run-time codec's lookups of an unqualified name
    (``Mission::parameter`` and the like) follow the reading the mission
    was read with, and under ``reject`` refuse one found only in an
    enclosing SpaceSystem with a ``LookupError`` that says why. Where a
    relative path is looked for is `reading-undefined-91`_.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open name-scope:reject``); the reading above is
    ``name-scope:upward``, which ``name-scope:tcsxtce-0`` and ``all:tcsxtce-0``
    give too.
30. .. _reading-contradictory-30:

    **The math operators** (`contradictory 30`_). tcs-xtce: ``!`` and
    ``~`` take one operand, ``~`` is read as ``complement`` says, ``over``
    follows its notation, and ``div`` takes two operands (see Calibrators
    under `Supported XTCE`_). The operators' number of operands and
    ``over`` have each no reasonable reading but one, so they have no
    ``--resolve-open`` resolution: a logical or bitwise not has one
    operand and a quotient two, whatever the notation shows, as an
    operator of another number computes nothing those names say; and
    ``over``'s notation, ``(x1 x2 -- x1 x2 x1)``, is what an operator of
    that name does in stack languages such as Forth, while its words,
    "Duplicate top item on the stack", are ``dup``'s.

    The sign of ``%``'s result is read two ways. The schema calls it "the
    modulo" and says "Implementations should verify modulo versus
    remainder behavior" (XTCE 1.3 schema, ``MathOperatorsType``, lines
    5001 and 5002). Under ``--resolve-open modulo-sign:floored``, tcs-xtce
    0's reading, tcs-xtce's own, the result takes the sign of the
    divisor, as a modulo does in mathematics and Python: ``7 % -3`` is
    ``-2``. Under ``modulo-sign:truncated``, tcs-xtce's own too, it
    takes the sign of the dividend, as a remainder does in C (``fmod``)
    and Rust: ``7 % -3`` is ``1``. The two agree where the operands are
    of one sign.

    By default tcs-xtce refuses as unsupported a ``%`` whose operands
    may be of different signs (``--resolve-open modulo-sign:reject``).
    It knows an operand's sign before any packet is read only for a
    constant, a raw value whose encoding is unsigned, and what operators
    such as ``abs`` keep of their operands' signs: a parameter's value,
    or a signed or float raw value, may be of either sign, so a ``%`` of
    one is refused. A ``%`` in a ``ParameterToSet``'s ``Derivation``,
    which tcs-xtce reports and doesn't compute, isn't. The reading of
    tcs-xtce 0 is ``modulo-sign:floored``, which ``modulo-sign:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

    ``~`` is read two ways too. The schema calls it a "Bitwise not
    operation" and says "The result of this can only be 0 or 1" (XTCE
    1.3 schema, ``MathOperatorsType``, line 5244), though a bitwise
    complement is 0 or 1 only for -1 and -2. Under ``--resolve-open
    complement:bitwise``, tcs-xtce 0's reading, ``~`` gives the 64-bit
    two's complement of its operand truncated to an integer: ``~0`` is
    -1, ``~5`` is -6. Under ``complement:logical`` it gives 1 for 0 and
    0 otherwise, as ``!`` does. By default tcs-xtce refuses as
    unsupported every ``~`` in a calibrator or a ``MathAlgorithm``
    (``--resolve-open complement:reject``), as the readings differ on
    every operand but -1; one in a ``ParameterToSet``'s ``Derivation``,
    which tcs-xtce reports and doesn't compute, isn't. The reading of
    tcs-xtce 0 is ``complement:bitwise``, which ``complement:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.
31. .. _reading-contradictory-31:

    **What a math algorithm is** (`contradictory 31`_). tcs-xtce follows
    the schema: a whole postfix expression.

    Why no option: the schema's structure allows any number of operations (XTCE
    1.3 schema, ``MathOperationType``, lines 5312 and 5314), as the Element
    Description's example shows (5.11, p. 5-31), and the specification's
    sentence (6.1.2.6.1, p. 11) is garbled on its own terms, ending with an
    operand where an operator is meant; no document is read differently by the
    two, only accepted or not.
32. .. _reading-contradictory-32:

    **What a name may hold** (`contradictory 32`_). Every reading
    follows the XTCE 1.2 and 1.3 schemas' ``NameType`` as far as it
    goes: a name with ``.``, ``[``, ``]``, ``:``, ``/`` or white space,
    or an empty one, is an issue. Under ``--resolve-open
    name-characters:permissive``, tcs-xtce 0's reading, a name may hold
    any other character, as ``NameType`` says.

    By default tcs-xtce refuses as unsupported a name with a character
    the schema allows and the specification's text doesn't
    (``--resolve-open name-characters:reject``): any but the letters of
    either case, digits, ``_``, ``-`` and ``\``. The reading of tcs-xtce
    0 is ``name-characters:permissive``, which
    ``name-characters:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    The specification's own set isn't offered as a reading: read
    literally, its "numeric, a-z letters, underscores, hyphens, or
    backslashes" refuses an uppercase letter, and so almost every
    document.
33. .. _reading-contradictory-33:

    **The default** ``rangeForm`` (`contradictory 33`_). tcs-xtce follows
    the schema, ``outside``; ``--resolve-open range-form:inside``
    takes the Element Description's.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open range-form:reject``); the reading above is
    ``range-form:outside``, which ``range-form:tcsxtce-0`` and ``all:tcsxtce-0``
    give too.
34. .. _reading-contradictory-34:

    **A received value outside its** ``ValidRange``
    (`contradictory 34`_). tcs-xtce fails on invalid data, so decoding
    refuses one with ``OutOfRange``, as encoding always has;
    ``--resolve-open valid-range:accept`` decodes it.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open valid-range:reject``); the reading above is
    ``valid-range:runtime-error``, which ``valid-range:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.
35. .. _reading-contradictory-35:

    **Whether** ``ValidRange`` **applies to the raw or the calibrated
    value** (`contradictory 35`_). For a type with no calibrator the two
    are the same. For a calibrated type, under ``--resolve-open
    valid-range-domain:calibrated``, tcs-xtce 0's reading, tcs-xtce
    follows the schema, whose ``validRangeAppliesToCalibrated`` defaults
    to ``true``: a range applies to the calibrated value. A calibrated
    type whose range is marked ``validRangeAppliesToCalibrated="false"``,
    which this reading would never check, is refused as unsupported,
    naming ``valid-range-domain:raw``, the reading that checks it; under
    ``valid-range-domain:tcsxtce-0`` and ``all:tcsxtce-0`` such a range is
    not checked, as tcs-xtce 0 left it. Under
    ``valid-range-domain:raw`` it follows the Element Description's
    4.3.2.4.4.2 (p. 4-86), "ValidRange occurs on the raw values, before
    Calibration", and 4.3.2.4.6.2 (p. 4-94), where
    ``validRangeAppliesToCalibrated`` "is ignored since the ValidRange
    check is always applied before calibration", as its Figure 4-10
    (p. 4-17) draws it: a range applies to the raw value, whatever
    ``validRangeAppliesToCalibrated`` says. Decoding checks the raw value
    read, as ``--resolve-open valid-range`` says; encoding checks the
    raw value the inverted calibrator gives, rounded as an integer
    encoding rounds it, so that a value encoded decodes again, and
    refuses one outside with ``OutOfRange``. A size or count taken from
    such a type is then bounded by its encoding alone.

    By default tcs-xtce refuses as unsupported a type with both a
    calibrator and a ``ValidRange`` (or ``ValidRangeSet``), the case the
    readings differ on (``--resolve-open valid-range-domain:reject``);
    the reading of tcs-xtce 0 is ``valid-range-domain:calibrated``, which
    ``valid-range-domain:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

38. .. _reading-contradictory-38:

    ``useCalibratedValue="false"`` **for parameters and commands**
    (`contradictory 38`_). tcs-xtce takes command arguments as it takes
    parameters: with ``useCalibratedValue="false"``, a comparison reads
    the raw value (see Criteria under `Supported XTCE`_);
    ``--resolve-open argument-calibrated:reversed-for-commands`` reverses
    it for arguments, as the Element Description does (660.1-G-2,
    3.4.3.2.6 b). Under ``reversed-for-commands`` a comparison without
    ``useCalibratedValue="false"`` takes its value as the argument's raw
    value, so a value an enumeration's raw value can't be, such as the
    label ``ON``, is refused when the document is read; the label's
    integer value is taken instead.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open argument-calibrated:reject``); the reading
    above is ``argument-calibrated:as-telemetry``, which
    ``argument-calibrated:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

46. .. _reading-contradictory-46:

    **Integer constants in a comparison** (`contradictory 46`_). tcs-xtce
    takes an integer as an ``xs:integer`` in base 10, as XTCE 1.3 says:
    "For integer types it is base 10 form" (XTCE 1.3 schema,
    ``ComparisonType``, line 4686). Under ``--resolve-open
    integer-prefix:prefixed``, tcs-xtce 0's reading, it also takes, as
    XTCE 1.1 and 1.2 did and the Element Description recommends
    (3.4.3.2.6), one of the forms of the schema's
    ``FixedIntegerValueType``: ``HexadecimalType`` (``0x1F``),
    ``OctalType`` (``0o17``) or ``BinaryType`` (``0b101``), with no sign
    (``-0x1F`` is refused), in a comparison's ``value``, an argument's
    assignment and a parameter's, argument's or member's
    ``initialValue`` alike (see Criteria under `Supported XTCE`_). An
    integer type's own ``initialValue`` is an ``xs:long`` in the XTCE 1.3
    schema (lines 3605 and 3652), so a prefix there is refused as
    invalid under every reading.

    By default tcs-xtce refuses as unsupported an integer written with a
    ``0x``, ``0o`` or ``0b`` prefix, in either case (``--resolve-open
    integer-prefix:reject``); the reading of tcs-xtce 0 is
    ``integer-prefix:prefixed``, which ``integer-prefix:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

69. .. _reading-contradictory-69:

    **The Header's** ``validationStatus`` (`contradictory 69`_). tcs-xtce
    follows the schema, whose reader takes only its values, and otherwise
    ignores the ``Header``.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), whose enumeration decides the values (XTCE 1.3 schema,
    ``ValidationStatusType``, line 5668), and tcs-xtce computes nothing from the
    ``Header``, so none of its output depends on the meaning.
70. .. _reading-contradictory-70:

    **Aliases in references** (`contradictory 70`_). tcs-xtce follows the
    Element Description: no reference names an item through an alias, and a
    reference with ``:`` names nothing, which is an issue;
    ``--resolve-open alias-refs:namespace`` reads it as
    ``namespace:alias``.
71. .. _reading-contradictory-71:

    ``spanOfInterestInSamples`` **for a change per second** (`contradictory
    71`_). Under ``--resolve-open change-rate-span:samples``, tcs-xtce 0's
    reading, tcs-xtce follows the schema, whose ``ChangeAlarmRangesType``
    says "The alarm also requires the spanOfInterest in both samples and
    seconds to have passed before it is to trigger" (XTCE 1.3 schema, line
    5920): a change per second, ``changeType="changePerSecond"`` or by
    default, is the change since the sample ``spanOfInterestInSamples``
    before, and raises nothing until there is one. A
    ``spanOfInterestInSeconds`` other than 0 is refused as unsupported
    (see `Not implemented`_); ``--skip-unsupported`` leaves out that
    field's alarm and lists it with what was skipped.

    The Element Description's reading, that ``spanOfInterestInSamples``
    "should be ignored if changeType is set to 'changePerSecond'" and
    that ``spanOfInterestInSeconds`` "must be set to a positive value"
    then (660.1-G-2, 4.3.2.3.7.3.4 and 4.3.2.3.7.3.5, p. 4-61), isn't
    offered: it needs spans in seconds, which are among what tcs-xtce
    doesn't implement, so its cost is too high.

    By default tcs-xtce refuses as unsupported every
    ``ChangeAlarmRanges`` of a change per second, which the readings
    differ on whatever its spans (``--resolve-open
    change-rate-span:reject``); a change per sample is taken. The reading
    of tcs-xtce 0 is ``change-rate-span:samples``, which
    ``change-rate-span:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

88. .. _reading-contradictory-88:

    ``spanOfInterestInSamples`` **above 1** (`contradictory 88`_). By
    default tcs-xtce refuses, as unsupported, a ``ChangeAlarmRanges`` of
    a change per sample (``changeType="changePerSample"``) whose
    ``spanOfInterestInSamples`` is above 1, naming it (``--resolve-open
    change-sample-span:reject``); at 1 the readings agree. A change per
    second's span is `reading-contradictory-71`_'s. With a span of N:

    * ``--resolve-open change-sample-span:total`` follows the schema,
      "the change is calculated over the number of samples specified in
      spanOfInterestInSamples" (XTCE 1.3 schema, ``ChangeAlarmRangesType``,
      line 5920), as the whole change over the span: each sample is
      judged by its change since the one N before it, as tcs-xtce always
      has; ``tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    * ``change-sample-span:per-sample`` reads the same words as the
      change per sample over the span: each sample's change since the one
      N before it, divided by N, so that a rise of 6 over a span of 3 is
      2 a sample.
    * ``change-sample-span:decimate`` follows the Element Description,
      for which a span of two means "every other sample is used in the
      calculation" (660.1-G-2, 4.3.2.3.7.3.4, p. 4-61): only one sample in
      every N that a monitor records is judged, the first being sample N,
      counted from 0, each against the one N before it, which was judged
      before; the samples between are recorded but not judged; what level
      they have is ``--resolve-open change-unjudged``'s (see
      `reading-incomplete-19`_).

    Under each, the samples before the first one judged are
    ``change-too-few``'s (see `reading-incomplete-18`_). With
    ``changeBasis="percentageChange"``, the percentage is taken of the
    sample N before, and ``per-sample`` divides it by N.
    A sample whose ValidityCondition doesn't hold isn't recorded, and so
    isn't counted.

72. .. _reading-contradictory-72:

    **Argument types and command parameter types of one name** (`contradictory
    72`_). tcs-xtce follows the XTCE 1.3 schema: an argument type and a
    parameter type may share a name.

    Why no option: the XTCE 1.3 schema's ``argumentTypeNameKey`` selects only
    argument types (lines 92 and 96), so an argument type and a parameter type
    may share a name, and a reference names which of the two it means
    (``argumentTypeRef`` or ``parameterTypeRef``), so no lookup is ambiguous;
    XTCE 1.2's key belongs to the reading of XTCE 1.1 and 1.2 documents.
73. .. _reading-contradictory-73:

    **A fixed string with neither a terminator nor a size tag**
    (`contradictory 73`_). By default tcs-xtce refuses such a string as
    unsupported (``--resolve-open string-fixed-padding:reject``). Under
    ``string-fixed-padding:keep-padding`` it follows the Element
    Description: the string is its whole field, zero bytes too, and
    encoding fails with ``OutOfRange`` for a string that doesn't fill the
    field. Under ``string-fixed-padding:strip-nul`` it ends at its first
    NUL character, a zero code unit of its character set, as the schema's
    default ``TerminationChar`` would make it, or at the field's end, and
    a shorter string is written followed by a NUL character and zeros to
    the field's end; what a NUL character is in UTF-16 and UTF-32 is
    `reading-ambiguous-108`_. Each reading acts the same in
    both directions: tcs-xtce 0 decoded the whole field, as
    ``keep-padding`` does, but wrote a shorter string followed by zeros,
    as ``strip-nul`` does; ``string-fixed-padding:tcsxtce-0`` and
    ``all:tcsxtce-0`` give ``keep-padding``. The issue was named
    ``fixed-string``, its readings ``field`` and ``zero-terminated``,
    before tcs-xtce 1.0.

82. .. _reading-contradictory-82:

    **Which of an alarm's contexts gives its level** (`contradictory
    82`_). Under ``--resolve-open context-alarms:first-active``,
    tcs-xtce 0's reading, the first ``ContextAlarm`` whose
    ``ContextMatch`` holds gives the level, and the ``DefaultAlarm`` only
    when none holds, as the Green Book's 4.3.2.3.2 (p. 4-46) says, "The
    first context to evaluate to 'true' is used", and as the schema has
    the contexts processed "in list order". Under
    ``context-alarms:most-severe`` the level is the most severe that any
    context whose ``ContextMatch`` holds gives, as the Green Book's
    4.3.2.3.4 (p. 4-53) has them "all ... evaluated to determine if they
    are active"; the default applies only when none holds. Under
    ``context-alarms:fall-through``, when a context whose
    ``ContextMatch`` holds raises no level, the next such context is
    tried, and then the default, as the same 4.3.2.3.4 goes on: "if none
    of them are active or in the alarm state, the default alarm should be
    considered next". A monitored parameter's ``minViolations`` and
    ``minConformance`` are those of the definition whose level is given:
    under ``most-severe``, the first of those giving the most severe
    level; under ``fall-through``, the last one tried. Under every
    reading, a disabled ``ContextAlarm`` (``disabled="true"``) whose
    ``ContextMatch`` holds, and that the search reaches, ends the search
    with no alarm, as the XTCE 1.3 schema's annotation of ``disabled``
    has it cut short the remaining contexts and the default: so under
    ``most-severe`` it gives no alarm even when other contexts whose
    matches hold raise levels, and under ``fall-through`` neither the
    contexts after it nor the default are tried. Whether one whose match
    doesn't hold does too is `ambiguous 14`_.

    By default tcs-xtce refuses as unsupported an alarm the readings may
    give different levels (``--resolve-open context-alarms:reject``): one
    with an enabled ``ContextAlarm`` and a ``DefaultAlarm``, as
    ``fall-through`` alone goes on to the default when the context raises
    nothing, and one with two ``ContextAlarm`` elements whose
    ``ContextMatch`` may hold at once, the first of them enabled. A
    disabled context whose match holds gives no alarm under every
    reading, so it is accepted with a default, and before another
    context. Two can't hold at once, and are accepted, when their
    comparisons of some one parameter with constants leave no value
    that meets them all, as contexts chosen by a mode do, or ranges that
    don't overlap: the test `reading-undefined-24`_ describes. tcs-xtce
    looks no further, so other criteria that exclude each other are
    refused too. The reading of tcs-xtce 0 is
    ``context-alarms:first-active``, which ``context-alarms:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

83. .. _reading-contradictory-83:

    **Whether a run of alarm samples crosses a change of context**
    (`contradictory 83`_). Under ``--resolve-open
    alarm-context-count:one-count``, tcs-xtce 0's reading, the run-time
    codec and the generated code keep one count of samples in a row per
    parameter, shared by every alarm definition: a run that one context
    began goes on when another context, or the default, judges the next
    sample, against the ``minViolations`` and ``minConformance`` of the
    definition whose level is given. That follows the Green Book's
    4.3.2.3.3.1 (p. 4-49): "the number of successive violations that must
    occur before the Parameter is in the alarm state". Its 4.3.2.3.4 (p.
    4-53) gives each context alarm a state of its own instead: "if none
    of them are active or in the alarm state"; that reading is not built
    yet (see `Not implemented`_).

    By default tcs-xtce refuses as unsupported a parameter type whose
    alarm has more than one definition (two or more ``ContextAlarm``
    elements, or a ``ContextAlarm`` and a ``DefaultAlarm``) where any of
    them has ``minViolations`` or ``minConformance`` above 1, as only
    there do the readings differ (``--resolve-open
    alarm-context-count:reject``). The reading of tcs-xtce 0 is
    ``alarm-context-count:one-count``, which
    ``alarm-context-count:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

.. _undefined 1: xtce-issues.html#undefined-1
.. _undefined 2: xtce-issues.html#undefined-2
.. _undefined 3: xtce-issues.html#undefined-3
.. _undefined 4: xtce-issues.html#undefined-4
.. _undefined 5: xtce-issues.html#undefined-5
.. _undefined 6: xtce-issues.html#undefined-6
.. _undefined 7: xtce-issues.html#undefined-7
.. _undefined 8: xtce-issues.html#undefined-8
.. _undefined 9: xtce-issues.html#undefined-9
.. _undefined 10: xtce-issues.html#undefined-10
.. _undefined 11: xtce-issues.html#undefined-11
.. _undefined 12: xtce-issues.html#undefined-12
.. _undefined 13: xtce-issues.html#undefined-13
.. _undefined 14: xtce-issues.html#undefined-14
.. _undefined 15: xtce-issues.html#undefined-15
.. _undefined 16: xtce-issues.html#undefined-16
.. _undefined 17: xtce-issues.html#undefined-17
.. _undefined 18: xtce-issues.html#undefined-18
.. _undefined 19: xtce-issues.html#undefined-19
.. _undefined 20: xtce-issues.html#undefined-20
.. _undefined 21: xtce-issues.html#undefined-21
.. _undefined 22: xtce-issues.html#undefined-22
.. _undefined 23: xtce-issues.html#undefined-23
.. _undefined 24: xtce-issues.html#undefined-24
.. _undefined 25: xtce-issues.html#undefined-25
.. _undefined 26: xtce-issues.html#undefined-26
.. _undefined 27: xtce-issues.html#undefined-27
.. _undefined 28: xtce-issues.html#undefined-28
.. _undefined 29: xtce-issues.html#undefined-29
.. _undefined 30: xtce-issues.html#undefined-30
.. _undefined 31: xtce-issues.html#undefined-31
.. _undefined 32: xtce-issues.html#undefined-32
.. _undefined 33: xtce-issues.html#undefined-33
.. _undefined 34: xtce-issues.html#undefined-34
.. _undefined 35: xtce-issues.html#undefined-35
.. _undefined 36: xtce-issues.html#undefined-36
.. _undefined 37: xtce-issues.html#undefined-37
.. _undefined 38: xtce-issues.html#undefined-38
.. _undefined 39: xtce-issues.html#undefined-39
.. _undefined 51: xtce-issues.html#undefined-51
.. _undefined 52: xtce-issues.html#undefined-52
.. _undefined 53: xtce-issues.html#undefined-53
.. _undefined 54: xtce-issues.html#undefined-54
.. _undefined 55: xtce-issues.html#undefined-55
.. _undefined 56: xtce-issues.html#undefined-56
.. _undefined 57: xtce-issues.html#undefined-57
.. _undefined 58: xtce-issues.html#undefined-58
.. _undefined 59: xtce-issues.html#undefined-59
.. _undefined 60: xtce-issues.html#undefined-60
.. _undefined 61: xtce-issues.html#undefined-61
.. _undefined 62: xtce-issues.html#undefined-62
.. _undefined 63: xtce-issues.html#undefined-63
.. _undefined 64: xtce-issues.html#undefined-64
.. _undefined 65: xtce-issues.html#undefined-65
.. _undefined 66: xtce-issues.html#undefined-66
.. _undefined 68: xtce-issues.html#undefined-68
.. _undefined 69: xtce-issues.html#undefined-69
.. _undefined 70: xtce-issues.html#undefined-70
.. _undefined 71: xtce-issues.html#undefined-71
.. _undefined 72: xtce-issues.html#undefined-72
.. _undefined 73: xtce-issues.html#undefined-73
.. _undefined 74: xtce-issues.html#undefined-74
.. _undefined 75: xtce-issues.html#undefined-75
.. _undefined 76: xtce-issues.html#undefined-76
.. _undefined 77: xtce-issues.html#undefined-77
.. _undefined 78: xtce-issues.html#undefined-78
.. _undefined 79: xtce-issues.html#undefined-79
.. _undefined 80: xtce-issues.html#undefined-80
.. _undefined 81: xtce-issues.html#undefined-81
.. _undefined 82: xtce-issues.html#undefined-82
.. _undefined 83: xtce-issues.html#undefined-83
.. _undefined 84: xtce-issues.html#undefined-84
.. _undefined 85: xtce-issues.html#undefined-85
.. _undefined 86: xtce-issues.html#undefined-86
.. _undefined 87: xtce-issues.html#undefined-87
.. _undefined 88: xtce-issues.html#undefined-88
.. _undefined 89: xtce-issues.html#undefined-89
.. _undefined 90: xtce-issues.html#undefined-90

.. _undefined 91: xtce-issues.html#undefined-91
.. _undefined 92: xtce-issues.html#undefined-92
.. _undefined 93: xtce-issues.html#undefined-93
.. _undefined 94: xtce-issues.html#undefined-94
.. _undefined 96: xtce-issues.html#undefined-96
.. _undefined 97: xtce-issues.html#undefined-97
.. _undefined 98: xtce-issues.html#undefined-98
.. _undefined 99: xtce-issues.html#undefined-99
.. _undefined 100: xtce-issues.html#undefined-100
.. _undefined 101: xtce-issues.html#undefined-101
.. _undefined 102: xtce-issues.html#undefined-102
.. _undefined 103: xtce-issues.html#undefined-103
.. _undefined 104: xtce-issues.html#undefined-104
.. _undefined 118: xtce-issues.html#undefined-118
.. _undefined 119: xtce-issues.html#undefined-119
.. _undefined 124: xtce-issues.html#undefined-124
.. _undefined 125: xtce-issues.html#undefined-125
.. _undefined 126: xtce-issues.html#undefined-126
.. _undefined 127: xtce-issues.html#undefined-127
.. _undefined 128: xtce-issues.html#undefined-128
.. _undefined 129: xtce-issues.html#undefined-129
.. _undefined 130: xtce-issues.html#undefined-130
.. _undefined 131: xtce-issues.html#undefined-131
.. _undefined 138: xtce-issues.html#undefined-138
.. _undefined 140: xtce-issues.html#undefined-140
.. _incomplete 1: xtce-issues.html#incomplete-1
.. _incomplete 2: xtce-issues.html#incomplete-2
.. _incomplete 3: xtce-issues.html#incomplete-3
.. _incomplete 4: xtce-issues.html#incomplete-4
.. _incomplete 5: xtce-issues.html#incomplete-5
.. _incomplete 6: xtce-issues.html#incomplete-6
.. _incomplete 7: xtce-issues.html#incomplete-7
.. _incomplete 8: xtce-issues.html#incomplete-8
.. _incomplete 11: xtce-issues.html#incomplete-11
.. _incomplete 13: xtce-issues.html#incomplete-13
.. _incomplete 14: xtce-issues.html#incomplete-14
.. _incomplete 15: xtce-issues.html#incomplete-15
.. _incomplete 16: xtce-issues.html#incomplete-16
.. _incomplete 17: xtce-issues.html#incomplete-17
.. _incomplete 18: xtce-issues.html#incomplete-18
.. _incomplete 19: xtce-issues.html#incomplete-19
.. _incomplete 21: xtce-issues.html#incomplete-21
.. _undefined 40: xtce-issues.html#undefined-40
.. _undefined 41: xtce-issues.html#undefined-41
.. _undefined 42: xtce-issues.html#undefined-42
.. _undefined 43: xtce-issues.html#undefined-43
.. _undefined 44: xtce-issues.html#undefined-44
.. _undefined 45: xtce-issues.html#undefined-45
.. _undefined 46: xtce-issues.html#undefined-46
.. _undefined 47: xtce-issues.html#undefined-47
.. _undefined 48: xtce-issues.html#undefined-48
.. _undefined 49: xtce-issues.html#undefined-49
.. _undefined 50: xtce-issues.html#undefined-50
.. _ambiguous 1: xtce-issues.html#ambiguous-1
.. _ambiguous 2: xtce-issues.html#ambiguous-2
.. _ambiguous 3: xtce-issues.html#ambiguous-3
.. _ambiguous 4: xtce-issues.html#ambiguous-4
.. _ambiguous 5: xtce-issues.html#ambiguous-5
.. _ambiguous 6: xtce-issues.html#ambiguous-6
.. _ambiguous 7: xtce-issues.html#ambiguous-7
.. _ambiguous 8: xtce-issues.html#ambiguous-8
.. _ambiguous 9: xtce-issues.html#ambiguous-9
.. _ambiguous 10: xtce-issues.html#ambiguous-10
.. _ambiguous 11: xtce-issues.html#ambiguous-11
.. _ambiguous 12: xtce-issues.html#ambiguous-12
.. _ambiguous 13: xtce-issues.html#ambiguous-13
.. _ambiguous 14: xtce-issues.html#ambiguous-14
.. _ambiguous 15: xtce-issues.html#ambiguous-15
.. _ambiguous 16: xtce-issues.html#ambiguous-16
.. _ambiguous 17: xtce-issues.html#ambiguous-17
.. _ambiguous 18: xtce-issues.html#ambiguous-18
.. _ambiguous 19: xtce-issues.html#ambiguous-19
.. _ambiguous 20: xtce-issues.html#ambiguous-20
.. _ambiguous 21: xtce-issues.html#ambiguous-21
.. _ambiguous 22: xtce-issues.html#ambiguous-22
.. _ambiguous 23: xtce-issues.html#ambiguous-23
.. _ambiguous 24: xtce-issues.html#ambiguous-24
.. _ambiguous 25: xtce-issues.html#ambiguous-25
.. _ambiguous 26: xtce-issues.html#ambiguous-26
.. _ambiguous 103: xtce-issues.html#ambiguous-103
.. _ambiguous 104: xtce-issues.html#ambiguous-104
.. _ambiguous 105: xtce-issues.html#ambiguous-105
.. _ambiguous 106: xtce-issues.html#ambiguous-106
.. _ambiguous 107: xtce-issues.html#ambiguous-107
.. _ambiguous 108: xtce-issues.html#ambiguous-108
.. _ambiguous 109: xtce-issues.html#ambiguous-109
.. _ambiguous 110: xtce-issues.html#ambiguous-110
.. _ambiguous 114: xtce-issues.html#ambiguous-114
.. _contradictory 1: xtce-issues.html#contradictory-1
.. _contradictory 2: xtce-issues.html#contradictory-2
.. _contradictory 3: xtce-issues.html#contradictory-3
.. _contradictory 4: xtce-issues.html#contradictory-4
.. _contradictory 5: xtce-issues.html#contradictory-5
.. _contradictory 6: xtce-issues.html#contradictory-6
.. _contradictory 7: xtce-issues.html#contradictory-7
.. _contradictory 8: xtce-issues.html#contradictory-8
.. _contradictory 9: xtce-issues.html#contradictory-9
.. _contradictory 10: xtce-issues.html#contradictory-10
.. _contradictory 11: xtce-issues.html#contradictory-11
.. _contradictory 12: xtce-issues.html#contradictory-12
.. _contradictory 13: xtce-issues.html#contradictory-13
.. _contradictory 14: xtce-issues.html#contradictory-14
.. _contradictory 36: xtce-issues.html#contradictory-36
.. _contradictory 37: xtce-issues.html#contradictory-37
.. _contradictory 39: xtce-issues.html#contradictory-39
.. _contradictory 40: xtce-issues.html#contradictory-40
.. _contradictory 41: xtce-issues.html#contradictory-41
.. _contradictory 42: xtce-issues.html#contradictory-42
.. _contradictory 47: xtce-issues.html#contradictory-47
.. _contradictory 49: xtce-issues.html#contradictory-49
.. _contradictory 15: xtce-issues.html#contradictory-15
.. _contradictory 16: xtce-issues.html#contradictory-16
.. _contradictory 17: xtce-issues.html#contradictory-17
.. _contradictory 18: xtce-issues.html#contradictory-18
.. _contradictory 19: xtce-issues.html#contradictory-19
.. _contradictory 20: xtce-issues.html#contradictory-20
.. _contradictory 21: xtce-issues.html#contradictory-21
.. _contradictory 22: xtce-issues.html#contradictory-22
.. _contradictory 43: xtce-issues.html#contradictory-43
.. _contradictory 44: xtce-issues.html#contradictory-44
.. _contradictory 45: xtce-issues.html#contradictory-45
.. _contradictory 48: xtce-issues.html#contradictory-48
.. _contradictory 23: xtce-issues.html#contradictory-23
.. _contradictory 24: xtce-issues.html#contradictory-24
.. _contradictory 25: xtce-issues.html#contradictory-25
.. _contradictory 26: xtce-issues.html#contradictory-26
.. _contradictory 27: xtce-issues.html#contradictory-27
.. _contradictory 28: xtce-issues.html#contradictory-28
.. _contradictory 29: xtce-issues.html#contradictory-29
.. _contradictory 30: xtce-issues.html#contradictory-30
.. _contradictory 31: xtce-issues.html#contradictory-31
.. _contradictory 32: xtce-issues.html#contradictory-32
.. _contradictory 33: xtce-issues.html#contradictory-33
.. _contradictory 34: xtce-issues.html#contradictory-34
.. _contradictory 35: xtce-issues.html#contradictory-35
.. _contradictory 38: xtce-issues.html#contradictory-38
.. _contradictory 46: xtce-issues.html#contradictory-46
.. _contradictory 50: xtce-issues.html#contradictory-50
.. _contradictory 51: xtce-issues.html#contradictory-51
.. _contradictory 52: xtce-issues.html#contradictory-52
.. _contradictory 53: xtce-issues.html#contradictory-53
.. _contradictory 54: xtce-issues.html#contradictory-54
.. _contradictory 55: xtce-issues.html#contradictory-55
.. _contradictory 56: xtce-issues.html#contradictory-56
.. _contradictory 57: xtce-issues.html#contradictory-57
.. _contradictory 58: xtce-issues.html#contradictory-58
.. _contradictory 59: xtce-issues.html#contradictory-59
.. _contradictory 60: xtce-issues.html#contradictory-60
.. _contradictory 61: xtce-issues.html#contradictory-61
.. _contradictory 62: xtce-issues.html#contradictory-62
.. _contradictory 63: xtce-issues.html#contradictory-63
.. _contradictory 64: xtce-issues.html#contradictory-64
.. _contradictory 65: xtce-issues.html#contradictory-65
.. _contradictory 66: xtce-issues.html#contradictory-66
.. _contradictory 67: xtce-issues.html#contradictory-67
.. _contradictory 68: xtce-issues.html#contradictory-68
.. _contradictory 69: xtce-issues.html#contradictory-69
.. _contradictory 70: xtce-issues.html#contradictory-70
.. _contradictory 71: xtce-issues.html#contradictory-71
.. _contradictory 72: xtce-issues.html#contradictory-72
.. _contradictory 73: xtce-issues.html#contradictory-73
.. _contradictory 74: xtce-issues.html#contradictory-74
.. _contradictory 75: xtce-issues.html#contradictory-75
.. _contradictory 76: xtce-issues.html#contradictory-76
.. _contradictory 77: xtce-issues.html#contradictory-77
.. _contradictory 79: xtce-issues.html#contradictory-79
.. _contradictory 80: xtce-issues.html#contradictory-80
.. _contradictory 81: xtce-issues.html#contradictory-81
.. _contradictory 82: xtce-issues.html#contradictory-82
.. _contradictory 83: xtce-issues.html#contradictory-83
.. _contradictory 86: xtce-issues.html#contradictory-86
.. _contradictory 88: xtce-issues.html#contradictory-88

Resolving open issues: --resolve-open
-------------------------------------

Each point above that the table below lists has the default resolution
``reject``, the most restrictive reading (see `Conformance to XTCE`_):
a document that relies on the point is refused, with a message naming
the resolutions that relax the refusal. What tcs-xtce
doesn't implement at all is no open point and has no resolution; it is
listed under `Not implemented`_. For the points that the table below
lists, ``--resolve-open`` chooses another reading, for instance the one
another implementation takes (`Documents written for other
implementations`_ gives those):

.. code-block:: sh

   tcs-xtce --lang c \
       --resolve-open=overlap:runtime-error,unused-bits:must-be-zero \
       mission.xtce mission.h

Its value is a comma-separated list of ``issue:resolution`` items. The
option may be given more than once; the items add up, and a later
resolution of an issue replaces an earlier one. An unknown issue or
resolution is an error that lists the known ones.

Every issue but ``excluded-value``, ``missing-terminator``,
``spline-outside`` and ``undefined-arithmetic`` has the resolution
``reject``, which
rejects a document only where the issue's readings would give it
different results: a document
that never reaches the gap is read as every reading reads it. Where that
depends on data seen only at run time, ``reject`` refuses the construct
that could make them differ. The table below gives what each issue's
``reject`` refuses. A refusal when the document is read is ``reject``,
and a failure while decoding or encoding is ``runtime-error``.
``excluded-value``, ``missing-terminator``, ``spline-outside`` and
``undefined-arithmetic`` have no ``reject``, and their default is
``runtime-error``, an exception the user approved for each: only a value
a packet holds or a program gives relies on them, never the document
(see `reading-undefined-97`_, `reading-undefined-101`_,
`reading-undefined-96`_ and `reading-undefined-47`_).

A resolution may also be ``tcsxtce-<major>``, which takes the resolution
that tcs-xtce's major version ``<major>`` took by default. Defaults
change only with a major version, so a mission that names one keeps the
readings it was built with as later versions change their defaults while
XTCE is clarified. ``all:tcsxtce-<major>`` does so for every issue that
version had; issues added later keep their defaults, and a later item
for an issue overrides it, as in ``all:tcsxtce-0,overlap:reject``.
``tcsxtce-0`` gives the defaults of every version before 1.0, which
read some issues another way by default; 1.0 made ``reject`` the
default of every issue that has one, and the table below notes each issue whose default
differed before it. ``tcsxtce-1`` gives 1.0's defaults. Only a major
version may be named: a minor number, a version newer than the one
running, and, for one issue, a version older than the issue are errors
that say so.

The generated code has the resolutions built in, and its header comment
names those that aren't the defaults and those a ``tcsxtce-<major>``
chose, each of those followed by the resolution it gave, as in
``valid-range:tcsxtce-0 (runtime-error)``. The run-time codec takes the
same values: in Rust,
``Mission::read_from_with`` or ``Mission::from_documents_with`` with
``Resolutions::parse``, or ``Options::resolve`` with
``Mission::read_from_opts``; in C, ``xtce_dyn_mission_read_resolved`` or
``xtce_dyn_mission_read_opts``; in C++,
``tcsxtce::Mission::make(docs, resolve)``; in
Python, ``Mission(docs, resolve_open=[...])``.

No resolution, default or not, goes against a clear statement of XTCE
or of the Element Description that the other documents don't
contradict: each reads a point that is undefined or ambiguous, or where
the documents contradict each other. No resolution copies another
implementation's departure from a clear statement of XTCE: each reads a
point XTCE leaves open. ``--match-implementation`` copies those, on
request (`Matching other implementations: --match-implementation`_).

The issues, each with its resolutions, the default first:

.. list-table:: The open issues and their resolutions
   :header-rows: 1
   :widths: 18 18 64

   * - Issue
     - Resolution
     - Meaning
   * - ``absent-compare``
     - ``reject``
     - A comparison of a value that may be absent with a constant or
       with another value of the packet is refused as unsupported, as
       XTCE doesn't say what it gives (`undefined 34`_).
   * -
     - ``absent-lowest``
     - An absent value is below any value and equal to another absent one,
       as C++'s ``std::optional`` compares. It was the default before 1.0
       for a comparison with a constant; ``tcsxtce-0`` takes it there,
       and refuses a comparison with another value, as tcs-xtce 0 did.
       Source: tcs-xtce's own.
   * -
     - ``false``
     - A comparison with an absent value is false, ``!=`` too, as SQL's
       ``NULL`` compares. Source: tcs-xtce's own.
   * - ``absent-initial``
     - ``reject``
     - A container or meta-command holding a parameter with a starting
       value, its own ``initialValue``, its type's, or its members' or
       elements', in an entry the packet may leave out, such as one whose
       ``IncludeCondition`` doesn't hold, is refused as unsupported, with
       those derived from it (`undefined 37`_).
   * -
     - ``absent``
     - A packet that leaves such a parameter out gives it no value, and no
       alarm level; the run-time codec's ``Store`` keeps the value it had.
       It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
       tcs-xtce's own. ``initial-value`` and ``last-value`` readings are
       planned (see `reading-undefined-37`_).
   * - ``absolute-path``
     - ``reject``
     - An absolute path that names something is refused as unsupported,
       as XTCE doesn't say whether its first name is a root SpaceSystem's
       or one's within the root, and the two never name the same thing
       (`undefined 101`_).
   * -
     - ``root-named``
     - The first name after ``/`` is the name of a root SpaceSystem, the
       top element of one of the documents read. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``root-implied``
     - ``/`` is the root of the document the reference is in, and the
       first name after it is a SpaceSystem's within that root, as ``/``
       is the top directory of a Unix file system. Source: the Element
       Description's "Unix-like" paths (3.3.3.1).
   * - ``abstract-packet``
     - ``reject``
     - An abstract container or meta-command is no packet: the generated
       code has none for it, the run-time codec refuses to pack one, and
       decoding a packet whose deepest match is abstract fails with
       ``NoMatch`` (`contradictory 61`_). No document is refused, as the
       readings differ only in what a program asks of it. ``tcsxtce-0``
       takes it.
   * -
     - ``pack``
     - An abstract container or meta-command is a packet of its own
       entries, encoded and decoded as a concrete one is. Source: the
       Green Book, 4.3.4.9.5.3, p. 4-154.
   * - ``aggregate-array``
     - ``reject``
     - An aggregate's member of an array type is refused as unsupported
       (`contradictory 77`_). ``tcsxtce-0`` takes it.
   * -
     - ``allow``
     - It is laid out packed, with no alignment or padding, as any
       member, as ``--match-implementation aggregate-array:yamcs`` lays
       it out too. Source: the Green Book, 4.3.2.4.11.2, p. 4-110.
   * - ``alarm-bounds``
     - ``reject``
     - An alarm range of the outside form with a bound is rejected; an inside
       range's bounds are read alike.
   * -
     - ``bound-in-alarm``
     - Outside, an alarm range's inclusive bound is in alarm, its exclusive one
       normal, as the Element Description's example has it (`ambiguous 13`_). It
       was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``bound-normal``
     - The bounds are the normal values', as Yamcs reads them: an
       inclusive bound is normal, an exclusive one in alarm.
   * - ``alarm-context-count``
     - ``reject``
     - An alarm with more than one definition (``ContextAlarm`` or
       ``DefaultAlarm``), one of them with ``minViolations`` or
       ``minConformance`` above 1, is refused as unsupported, as whether
       a run of samples crosses a change of context is read both ways
       (`contradictory 83`_).
   * -
     - ``one-count``
     - One count of samples in a row per parameter, shared by every
       definition. Source: the Green Book, 4.3.2.3.3.1 (p. 4-49). It was
       the default before 1.0; ``tcsxtce-0`` takes it.
   * - ``alarm-disabled``
     - ``reject``
     - A disabled context alarm followed by another context alarm, or in a type
       with a ``DefaultAlarm``, is rejected.
   * -
     - ``chosen``
     - A disabled context alarm disables the parameter's alarm when its match is
       the one that holds, as an empty definition (`ambiguous 14`_). It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``reached``
     - It disables it whenever no earlier context's match holds, whether
       or not its own does: no later context, nor the default, applies.
   * - ``alarm-kinds``
     - ``reject``
     - An alarm with ranges of more than one kind, of
       ``StaticAlarmRanges``, ``ChangeAlarmRanges``,
       ``ChangePerSecondAlarmRanges`` and ``AlarmMultiRanges``, or with
       ranges, labels or patterns and also ``AlarmConditions`` or a
       ``CustomAlarm``, is refused as unsupported (`undefined 41`_).
   * -
     - ``most-severe``
     - The alarm's level is the most severe that any of its kinds gives.
       It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
       tcs-xtce's own, as XTCE gives that rule within
       ``AlarmConditions`` and within ``AlarmMultiRanges``.
   * - ``alarm-level-change``
     - ``reject``
     - An alarm with ``minViolations`` or ``minConformance`` above 1 that
       can raise more than one level is refused as unsupported
       (`undefined 44`_).
   * -
     - ``immediate``
     - Once the alarm is raised, each sample in alarm sets its level at
       once, higher or lower, without counting ``minViolations`` again;
       ``minConformance`` counts only on the way back to normal. It
       was the default before 1.0; ``tcsxtce-0`` takes it. Source:
       tcs-xtce's own.
   * - ``alarm-match``
     - ``reject``
     - A string alarm's ``matchPattern`` that matches some string in part
       and not as a whole is refused as unsupported, as XTCE doesn't say
       which a pattern must match (`undefined 40`_).
   * -
     - ``whole``
     - The whole string must match. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as XML Schema
       reads a pattern.
   * -
     - ``search``
     - A part of the string may match, as Python's ``re.search`` finds
       one. Source: the Green Book's example, 4.3.2.4.2.9.4 (p. 4-74).
   * - ``alarm-nesting``
     - ``reject``
     - Static alarm ranges must nest, as the XTCE 1.2 and 1.3 schemas say: with
       ``rangeForm="outside"`` each less severe range within each more severe
       one, with ``inside`` each more severe range within each less severe one.
       Ranges that don't are refused as unsupported.
   * -
     - ``most-severe``
     - Static alarm ranges aren't checked, and a value is at the most severe
       level whose range it violates, as XTCE 1.1 says (`undefined 45`_). It was
       the default before 1.0; ``tcsxtce-0`` takes it.
   * - ``alarm-own-array``
     - ``reject``
     - An alarm of a value in an array that reads an element of that
       array by index is refused as unsupported (`undefined 82`_). It is
       the only resolution, as no reasonable reading exists (see
       `reading-undefined-82`_).
   * - ``alarm-pattern``
     - ``reject``
     - A string alarm's ``matchPattern`` that uses what the syntax read
       for it doesn't have -- backreferences, lookarounds and other
       assertions, POSIX and Unicode classes, a class inside a class,
       class operations, and flags other than ``(?i)`` at the start -- is
       refused as unsupported, naming what was found, as XTCE doesn't say
       which regular expressions these are (`undefined 40`_). It is the
       only resolution for now.
   * - ``alarm-reevaluation``
     - ``reject``
     - An alarm whose ``AlarmConditions`` or ``ContextMatch`` reads
       another parameter that comes in a packet without the alarm's own
       is refused as unsupported, as XTCE doesn't say whether such an
       alarm is evaluated again when that parameter is updated
       (`incomplete 17`_).
   * -
     - ``own-update``
     - The alarm is evaluated when its own parameter is updated, with the
       latest value of each parameter it reads, as XTCE says of a
       ``CustomAlarm``. In a packet that holds them all, this is the
       packet's values. Source: the XTCE 1.3 schema, by analogy.
   * -
     - ``any-named``
     - The alarm is evaluated again on each update of a parameter it
       reads, too. Not implemented: it needs a processor (see
       `reading-incomplete-17`_).
   * -
     - ``same-packet``
     - The alarm is evaluated only with values of the packet its own
       value comes in, when that packet is decoded. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * - ``algorithm-loop``
     - ``reject``
     - An algorithm whose output triggers, directly or through other
       algorithms, the algorithm itself is refused as unsupported where a
       packet triggers it, naming every link of the loop
       (`undefined 130`_).
   * -
     - ``once-per-update``
     - Each algorithm runs at most once for each update from outside the
       algorithms. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own.
   * - ``algorithm-names``
     - ``reject``
     - An algorithm whose name another element defines too is refused as an
       issue: give each a name of its own.
   * -
     - ``share``
     - Every definition of an algorithm's name is one algorithm, whose one
       function serves them all (`ambiguous 15`_). It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * - ``algorithm-output``
     - ``reject``
     - An algorithm whose output parameter isn't of a float type is refused
       as unsupported (`undefined 48`_).
   * -
     - ``double``
     - Every output is the double the algorithm computes. It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``typed``
     - An output takes its parameter's type: an integer or enumeration the
       double rounded as ``calibrated-rounding`` says, a run-time error outside
       the type's range or labels, a boolean true unless 0; other types are
       refused.
   * - ``algorithm-output-value``
     - ``reject``
     - An algorithm whose output parameter's raw and engineering values
       differ, as a calibrated integer's or float's do, and an
       enumeration's under ``algorithm-output:typed``, is refused as
       unsupported (`undefined 100`_).
   * -
     - ``engineering``
     - The double an algorithm computes is the output's engineering value;
       an enumerated output under ``typed`` is refused, as no number is a
       label. It was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``raw``
     - The double is the output's raw value, which its type's calibrator
       makes the engineering value, a run-time error where it gives none.
       Source: tcs-xtce's own, as decoding calibrates a raw value.
   * - ``algorithm-scope``
     - ``reject``
     - Algorithms of one name in two SpaceSystems are refused as unsupported
       (`ambiguous 16`_).
   * -
     - ``mission``
     - They are one algorithm, known by the name alone.
   * -
     - ``space-system``
     - They are one algorithm in each SpaceSystem, known by the
       qualified name.
   * - ``alias-refs``
     - ``reject``
     - No reference names an item through an alias, as the Element
       Description says; a name with ``:`` names nothing, an issue
       (`contradictory 70`_).
   * -
     - ``namespace``
     - A reference's last name with ``:``, which XTCE 1.3 reserves for
       alias namespaces, is ``namespace:alias``, split at the last ``:``,
       and names the item in that SpaceSystem that has that alias in that
       namespace, as an ``AliasSet`` gives it: ``ops:v2:T1`` is alias
       ``T1`` of namespace ``ops:v2``. A path before it, and the upward
       search for a name alone, work as for names. An alias with ``/``
       or ``:`` can't be named this way. Two items of the kind referred
       to with the same alias are refused as ambiguous. Arguments, named
       within their meta-command, aren't named through aliases.
   * - ``argument-calibrated``
     - ``reject``
     - A comparison on an argument whose raw value isn't its value -- one with a
       calibrator, an enumeration, a boolean held as text, a time -- is
       rejected.
   * -
     - ``as-telemetry``
     - A comparison reads an argument's raw value with
       ``useCalibratedValue="false"`` and its calibrated value otherwise, as for
       a parameter, as the schema says (`contradictory 38`_). It was the default
       before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``reversed-for-commands``
     - A comparison reads an argument's calibrated value with
       ``useCalibratedValue="false"`` and its raw value otherwise, as the
       Element Description (3.4.3.2.6) says of command parameters.
       Parameters, and an algorithm's inputs, are read as before. A
       comparison on an enumeration argument whose value is a label, such
       as ``ON``, is refused when read, as the raw value is an integer.
   * - ``argument-no-value``
     - ``reject``
     - A concrete meta-command that sends an argument with no starting
       value, its own ``initialValue`` or its type's, that no
       ``ArgumentAssignment`` or ``==`` criterion fixes, is refused as
       unsupported, with those derived from it (`undefined 37`_).
   * -
     - ``zero``
     - The generated code and the run-time codec send such an argument
       as zero (or empty) until the application sets it. It was the
       default before 1.0; ``tcsxtce-0`` takes it, though the run-time
       codec then refuses to pack the argument with ``Unset`` until it is
       set, as tcs-xtce 0's did. Source: tcs-xtce's own, as XTCE never says
       what such an argument is sent as. A ``runtime-error`` reading is
       planned (see `reading-undefined-37`_).
   * - ``array-order``
     - ``reject``
     - An array of more than one dimension is rejected, as the schema
       lays its elements out row by row and the Element Description lets
       the parties agree on column by column (`contradictory 50`_).
   * -
     - ``row-major``
     - The last dimension changes fastest. Source: the schema. It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``column-major``
     - The first dimension changes fastest, for every array of the
       mission. Source: the Green Book, 4.3.4.8.9.1 (p. 4-146), "by
       agreement".
   * - ``assignment-initial``
     - ``reject``
     - A meta-command whose ``ArgumentAssignment`` gives an argument of
       its base another value than the argument's ``initialValue``, its
       own or its type's, is refused as unsupported, with those derived
       from it (`undefined 37`_).
   * -
     - ``assignment-wins``
     - The assignment fixes the value, which the meta-command sends; the
       ``initialValue`` is only where the argument starts. It was the
       default before 1.0; ``tcsxtce-0`` takes it, though the run-time
       codec then refuses to pack the ``initialValue`` against the
       assignment, as tcs-xtce 0's did. Source: tcs-xtce's own.
   * - ``auto-invert-count``
     - ``reject``
     - A fixed frame stream with an ``AutoInvert`` is refused as
       unsupported, as XTCE doesn't say what ``badFramesToAutoInvert``
       counts (`ambiguous 114`_).
   * -
     - ``bits-searched``
     - Search inverts the bits after that many frames' worth of bits
       without finding the sync pattern. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: the schema's note on searching
       "for some number of bits".
   * -
     - ``failed-verify``
     - The bits are inverted after that many failed attempts to verify a
       pattern found, since the stream last locked or was inverted.
       Source: the attribute's name, which counts bad frames.
   * - ``auto-invert-lock-loss``
     - ``reject``
     - A fixed frame stream with an ``AutoInvert`` is refused as
       unsupported, as XTCE doesn't say whether losing the lock undoes
       the inversion (`ambiguous 114`_).
   * -
     - ``keep``
     - The inversion stays after the lock is lost. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``revert``
     - Losing the lock undoes the inversion. Source: tcs-xtce's own.
   * - ``base-assignments``
     - ``reject``
     - A ``BaseMetaCommand`` with no ``ArgumentAssignmentList`` is refused
       as unsupported (`contradictory 24`_).
   * -
     - ``optional``
     - It is taken: the derived meta-command assigns none of its bases'
       arguments. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the schema's ``BaseMetaCommandType``, whose
       ``ArgumentAssignmentList`` has ``minOccurs="0"``.
   * - ``base-type-merge``
     - ``reject``
     - A type is rejected where it inherits from its ``baseType`` differently
       under the two readings: both are worked out and compared.
   * -
     - ``table-rules``
     - A type inherits from its ``baseType`` as the Element Description's Tables
       4-1 and 4-2 say (`contradictory 9`_; see `Supported XTCE`_). It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``replace-or-merge``
     - As Yamcs reads it, and as the schema's "any of which may be
       redefined" has it for attributes: what a type gives replaces its
       base type's, whole, but for a data encoding of the same kind as its
       base type's, whose attributes and child elements it gives replace
       the base type's one by one, and an empty enumeration list, which
       inherits the base type's. A data encoding where the base type has
       none is allowed.
   * - ``bcd-bits``
     - ``reject``
     - BCD and packed BCD whose size isn't a multiple of 4 bits are refused
       as unsupported (`undefined 11`_). It is the only resolution, as a
       reading would cost too much (see `reading-undefined-11`_). Source:
       tcs-xtce's own, as no document gives such a size a layout.
   * - ``bcd-size``
     - ``reject``
     - Every BCD and packed BCD encoding is refused as unsupported, whole
       bytes too, as no document lays out either (`undefined 11`_).
   * -
     - ``nibbles``
     - A size of 4\ *n* bits: packed BCD holds *n* digits, two to a
       byte, and BCD a digit in the low 4 bits of each byte, after a digit
       in its first 4 bits, the most significant, where the size isn't
       whole bytes. A size that isn't a
       multiple of 4 is still refused (``bcd-bits``).
   * - ``binary-partial``
     - ``reject``
     - Binary data of a fixed size that isn't whole bytes, a string held
       as such data included, is refused as unsupported, as XTCE doesn't
       say how its bits map to the bytes of its value (`undefined 5`_).
   * -
     - ``right-aligned``
     - It is held right-aligned, as a number is: the first byte has zeros
       above the bits that don't make a whole byte. A string held as such
       data is still refused, a limitation of tcs-xtce's own. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own,
       agreeing with the schema's rule for a binary ``initialValue``,
       "Extra bits are truncated from the MSB (leftmost)".
   * - ``binary-span``
     - ``reject``
     - Binary data of a fixed size that isn't whole bytes is refused as
       unsupported where anything but criteria follows it in its packet,
       the packet's last entry is placed from its end, it is in
       transformed data, or a container's ``SizeInBits`` covers it, as
       XTCE doesn't say whether it occupies the rest of its last byte
       (`incomplete 6`_). Data that ends its packet is taken.
   * -
     - ``exact-bits``
     - It occupies its ``SizeInBits`` exactly, and the next entry follows
       at once. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the schema's ``SizeInBits``, "Number of bits this value
       occupies on the stream", and ``LocationInContainerInBitsType``.
   * -
     - ``whole-bytes``
     - It occupies its ``SizeInBits`` rounded up to whole bytes, its own
       bits first, then padding: zeros when encoding, unused bits when
       decoding, which ``unused-bits`` governs. Source: tcs-xtce's own.
   * - ``bit-order-scope``
     - ``reject``
     - A ``leastSignificantBitFirst`` value of more than a byte that is
       whole bytes, whose bytes aren't least significant first, a
       string's size tag of that kind included, is refused as
       unsupported (`ambiguous 2`_).
   * -
     - ``per-byte``
     - Its bits are reversed within each byte, the bytes in the order
       ``byteOrder`` gives, as the Element Description's example shows.
       It was the default before 1.0; ``tcsxtce-0`` takes it. Source: the
       Element Description, 4.3.2.2.5.4, p. 4-26, "Within each byte in
       this construction, the bits are ordered from low-bit first to
       high-bit".
   * -
     - ``whole-value``
     - The whole value's bits are reversed: its least significant bit is
       sent first, as one string, whatever ``byteOrder`` says, as
       ``partial-bit-order:whole-value`` does for a value that isn't whole
       bytes. Source: the Element Description, 4.3.2.2.5.4, p. 4-26, "The
       bit ordering applies to the entire construction".
   * - ``bitwise-signed``
     - ``reject``
     - A bitwise operator (``<<``, ``>>``, ``&``, ``|``, ``xor`` or
       ``~``) with an operand that may be negative is refused as
       unsupported, as the schema says to use them only on unsigned
       operands (`undefined 47`_). Only a constant, a raw value whose
       encoding is unsigned, and what operators keep of their operands'
       signs are known before a packet is read.
   * -
     - ``twos-complement``
     - The operands, truncated to integers, are taken as 64-bit two's
       complement integers. It was the default before 1.0; ``tcsxtce-0``
       takes it. Source: tcs-xtce's own.
   * - ``block-names``
     - ``reject``
     - A ``BlockMetaCommand`` with the name of a meta-command in its
       SpaceSystem is rejected, as XTCE may give them one set of names
       (`ambiguous 19`_).
   * -
     - ``separate``
     - Their names are kept apart; a step or reference with the name
       means the meta-command.
   * - ``block-nesting``
     - ``reject``
     - A ``BlockMetaCommand``'s step that names another
       ``BlockMetaCommand`` is refused as unsupported (`undefined 60`_).
       A block that reaches itself so is refused as a loop under every
       resolution.
   * -
     - ``expand``
     - The step is replaced by that block's steps, in order. Source:
       tcs-xtce's own, as the schema says only that a step is "a
       MetaCommand with associated arguments".
   * - ``block-packets``
     - ``reject``
     - A ``BlockMetaCommand`` of more than one step is refused as
       unsupported (`ambiguous 110`_).
   * -
     - ``per-step``
     - Each step is a packet of its own, sent in order. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: the schema's
       "ordered grouping of MetaCommands" (``BlockMetaCommandType``).
   * -
     - ``joined``
     - The steps' packets, in order and with nothing between them, are
       one packet. Source: the Element Description's "sent as one unit"
       (4.4.5.4.3, p. 4-180).
   * - ``block-step-abstract``
     - ``reject``
     - A ``BlockMetaCommand``'s step that names an abstract meta-command is
       refused as unsupported (`undefined 60`_). It is the only
       resolution, as no reading is reasonable: an abstract meta-command
       isn't instantiated, so it can't be sent (see
       `reading-undefined-60`_).
   * - ``block-step-override``
     - ``reject``
     - A ``BlockMetaCommand``'s step that gives a value to an argument an
       ``ArgumentAssignment`` fixes is refused as unsupported
       (`undefined 60`_).
   * -
     - ``step``
     - The step's value takes the assignment's place. Source: tcs-xtce's
       own, as neither the schema nor the Element Description says.
   * - ``block-step-values``
     - ``reject``
     - A ``BlockMetaCommand``'s step that leaves an argument's value to an
       ``ArgumentAssignment`` or an ``initialValue`` is refused as
       unsupported (`undefined 60`_).
   * -
     - ``any-source``
     - An argument's value comes from the step, an ``ArgumentAssignment``
       or its ``initialValue``. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: the Element Description
       (4.4.5.4.3, p. 4-180), whose values "may be specified".
   * -
     - ``step-only``
     - The step gives every argument its value; one it leaves out is an
       issue. Source: the schema's ``BlockMetaCommandType``, whose values
       are "fully specified".
   * - ``boolean-strings``
     - ``reject``
     - A boolean held as a string without a ``oneStringValue`` or a
       ``zeroStringValue`` is rejected, and so is a value written ``True`` or
       ``False`` of a boolean type that gives no string for it.
   * -
     - ``capitalized``
     - A boolean held as a string without ``oneStringValue`` or
       ``zeroStringValue`` is ``True`` or ``False``, as every version of the
       schema says (`contradictory 39`_). It was the default before 1.0;
       ``tcsxtce-0`` takes it.
   * -
     - ``lowercase``
     - It is ``true`` or ``false``, as the Element Description says.
   * - ``boolean-value``
     - ``reject``
     - Every boolean type, a parameter's or an argument's, is refused as
       unsupported (`ambiguous 22`_).
   * -
     - ``boolean``
     - A boolean's engineering value is true for raw 1 and false for raw
       0. It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
       the Element Description, 3.4.3.2.6, p. 3-9, "For Boolean,
       xsd:boolean is used".
   * -
     - ``string``
     - A boolean's engineering value is the text of its
       ``oneStringValue`` for raw 1 and of its ``zeroStringValue`` for raw
       0, in the run-time codec; the generators refuse it. Source: the
       schema's ``oneStringValue``, "Enumeration string representing the
       1 value".
   * - ``boolean-values``
     - ``reject``
     - A boolean value written in a document that is an ``xs:boolean``
       and not one of the type's strings, or the other way round, or that
       the two give different values, is refused as unsupported
       (`ambiguous 8`_).
   * -
     - ``either``
     - Either form is taken, the type's own strings first. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
       own, which takes both the schema's ``xs:boolean`` and its
       ``initialValue``'s strings.
   * - ``calendar-units``
     - ``reject``
     - A time encoded in ``days``, ``months`` or ``years``, alarm ranges
       in them, or an ``xs:duration`` with years, months or days, is
       rejected, as XTCE leaves their length to the system, warning of
       leap seconds and leap days (`incomplete 4`_).
   * -
     - ``mean``
     - A day of 86,400 seconds, and the Gregorian calendar's mean month,
       2,629,746 seconds, and year, 365.2425 days. Source: tcs-xtce's
       own. It was the default before 1.0; ``tcsxtce-0`` takes it.
   * - ``calibrated-rounding``
     - ``reject``
     - A type that may have to make a value that isn't whole into an
       integer is rejected, as the readings round it apart (2.5 is 3, 3, 2
       and 2 under ``half-up``, ``half-away``, ``half-even`` and
       ``toward-zero``, though 2 under ``half-up`` without a calibrator):
       an integer type with a calibrator, and a float or time type held in
       an integer encoding, with a calibrator or without one. So
       are an algorithm's integer and enumerated outputs under
       ``--resolve-open algorithm-output:typed``.
   * -
     - ``half-up``
     - A value through a calibrator is rounded half up, and a float without
       one truncated, as Yamcs does (`undefined 14`_; see "Rounding to an
       integer" under `Supported XTCE`_), except that a value that rounds
       below 0 for an unsigned integer, decoded or encoded, is refused with
       ``OutOfRange``, as under the other readings: there tcs-xtce departs
       from Yamcs. tcs-xtce 0.8.1 and earlier made it 0. It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * -
     - ``half-away``
     - Every one is rounded half away from zero, as tcs-xtce did before.
   * -
     - ``half-even``
     - Every one is rounded half to even, IEEE 754's default rounding
       (roundTiesToEven, IEEE 754-2019, 4.3.3). Source: IEEE 754.
   * -
     - ``toward-zero``
     - Every one is truncated towards zero, as C converts a float to an
       integer (ISO C, 6.3.1.4). Source: ISO C.
   * - ``calibrated-self``
     - ``reject``
     - A ``MathOperationCalibrator`` whose ``ParameterInstanceRefOperand``
       names the calibrated value of the parameter it calibrates is
       rejected (`ambiguous 23`_).
   * -
     - ``circular``
     - It is refused as a loop: the operand is the value the calibrator
       computes, which would then depend on itself. Source: the XTCE 1.3
       schema, ``ParameterInstanceRefType`` (line 1035).
   * - ``calibration-precision``
     - ``reject``
     - A document that uses an elementary function -- a power, a logarithm, a
       trigonometric function -- is refused as unsupported, naming the element
       (`undefined 22`_).
   * -
     - ``libm``
     - An elementary function -- a power, a logarithm, a trigonometric or
       hyperbolic function -- is computed by the ``libm`` crate, alike on every
       target and in every language (`undefined 22`_). It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * -
     - ``correctly-rounded``
     - It is computed correctly rounded, by CORE-MATH, whose C the
       runtime builds only with its ``coremath-c`` feature: Rust's
       ``tcsxtce``, C's ``libtcsxtce`` and Python's ``tcsxtce`` (built
       with maturin's ``--features coremath-c``), and ``tcsxtce-parse``
       for the run-time codec. Code that needs it fails to build, link or
       import without it.
   * - ``calibrator-this``
     - ``reject``
     - A ``MathOperationCalibrator`` that uses a ``ThisParameterOperand``
       is refused as unsupported (`ambiguous 5`_).
   * -
     - ``raw``
     - The operand is the raw value, the calibrator's input, the only
       reasonable reading: the calibrated value would be circular, as the
       calibrator computes it. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as the schema's
       "the calibrator's value only" names neither value.
   * - ``change-rate-span``
     - ``reject``
     - A ``ChangeAlarmRanges`` of a change per second is refused as
       unsupported, as the schema waits for ``spanOfInterestInSamples``
       and the Element Description ignores it (`contradictory 71`_). The
       Element Description's reading isn't offered: it needs spans in
       seconds, which tcs-xtce doesn't implement, so it would cost too
       much (see `reading-contradictory-71`_).
   * -
     - ``samples``
     - The change is taken since the sample ``spanOfInterestInSamples``
       before. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the schema.
   * - ``change-rate-text``
     - ``reject``
     - ``ChangePerSecondAlarmRanges`` on a time held as text is refused as
       unsupported (`undefined 19`_). It is the only resolution, as a reading
       would cost too much (see `reading-undefined-19`_).
   * - ``change-sample-span``
     - ``reject``
     - A ``ChangeAlarmRanges`` of a change per sample whose
       ``spanOfInterestInSamples`` is above 1 is refused as unsupported
       (`contradictory 88`_).
   * -
     - ``total``
     - Each sample is judged by its change since the one
       ``spanOfInterestInSamples`` before it. It was the default before
       1.0; ``tcsxtce-0`` takes it. Source: the schema's
       ``ChangeAlarmRangesType``.
   * -
     - ``per-sample``
     - Each sample is judged by its change since the one
       ``spanOfInterestInSamples`` before it, divided by
       ``spanOfInterestInSamples``. Source: the schema's
       ``ChangeAlarmRangesType``, read as a change per sample.
   * -
     - ``decimate``
     - Only one sample in every ``spanOfInterestInSamples`` is judged,
       against the one that many before it; those between are given what
       ``change-unjudged`` gives. Source: the Element Description
       (4.3.2.3.7.3.4, p. 4-61).
   * - ``change-sign``
     - ``reject``
     - A ``ChangeAlarmRanges`` range that isn't symmetric about zero is
       refused as unsupported (`contradictory 27`_).
   * -
     - ``signed``
     - The signed change is compared with the ranges as given. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: the Element
       Description's examples (4.3.2.3.7.4, p. 4-61, and 4.3.2.3.7.5,
       p. 4-62).
   * -
     - ``absolute``
     - The change's absolute value is compared with the ranges; a range
       with a negative bound that isn't symmetric about zero is refused
       as unsupported. Source: the schema's ``ChangeAlarmRangesType``.
   * - ``change-too-few``
     - ``reject``
     - Every ``ChangeAlarmRanges`` and ``ChangePerSecondAlarmRanges`` is
       refused as unsupported, as each meets samples with too few before
       them (`incomplete 18`_).
   * -
     - ``normal``
     - The change ranges raise nothing on a sample with too few before
       it. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the schema's ``ChangeAlarmRangesType``, which waits for
       the samples before it triggers.
   * -
     - ``no-level``
     - A sample with too few before it has no level, as an absent value
       has none; it is recorded, but not counted. Source: tcs-xtce's own.
   * - ``change-unjudged``
     - ``reject``
     - Under ``change-sample-span:decimate``, every
       ``ChangeAlarmRanges`` of a change per sample whose
       ``spanOfInterestInSamples`` is above 1 is refused as unsupported,
       as each meets samples between those it judges
       (`incomplete 19`_).
   * -
     - ``normal``
     - The change ranges raise nothing on a sample between those judged.
       Source: tcs-xtce's own, as ``change-too-few:normal`` reads the
       schema's waiting.
   * -
     - ``no-level``
     - A sample between those judged has no level, as an absent value
       has none; it is recorded, but not counted. Source: tcs-xtce's own.
   * -
     - ``carry-previous``
     - A sample between those judged has the level last reported; it is
       recorded, but not counted. Source: tcs-xtce's own.
   * - ``charset-byte-order``
     - ``reject``
     - A character set such as ``UTF-16LE`` whose byte order contradicts
       ``byteOrder``, or its default, ``mostSignificantByteFirst``, where
       it is absent, is refused as unsupported (`contradictory 1`_).
   * -
     - ``charset-wins``
     - Such a character set keeps its own byte order, with a warning.
       Source: the schema's annotations of the character sets. It was the
       default before 1.0; ``tcsxtce-0`` takes it, without the warning
       where ``byteOrder`` is absent.
   * -
     - ``attribute-wins``
     - ``byteOrder`` wins, or its default where it is absent, with a
       warning. Source: the schema's ``byteOrder``.
   * -
     - ``written-wins``
     - A ``byteOrder`` written in the document wins, and the character
       set's own order wins over the default, with a warning. Source:
       tcs-xtce's own.
   * - ``check-after-transform``
     - ``reject``
     - A check on a field in a transformed container whose size on the
       wire varies, whose bits may start after the container, is refused
       as unsupported (`undefined 32`_). It is the only resolution, as a
       reading would cost too much (see `reading-undefined-32`_).
   * - ``check-criteria``
     - ``reject``
     - A criterion on a checksum field is refused as unsupported, as XTCE
       doesn't say whether it reads the value received or the one the check
       computes (`undefined 31`_).
   * -
     - ``computed``
     - It reads the value the check computes, once the check is verified on
       decoding and written on encoding.
   * - ``check-field``
     - ``reject``
     - A checksum field that isn't an uncalibrated unsigned binary integer,
       big or little endian in whole bytes, most significant bit first, is
       refused as unsupported, as XTCE doesn't say how a check is held in
       another (`undefined 75`_).
   * -
     - ``raw-bits``
     - The check is the field's raw bits, an unsigned integer of its size
       in its byte order; its calibrator, signedness, BCD and kind are left
       aside, and the field's value is those bits.
   * - ``check-into-transform``
     - ``reject``
     - A check from outside a transformed container, on a field inside
       it, whose bits run or may run into the container is refused as
       unsupported (`undefined 74`_). It is the only resolution (see
       `reading-undefined-74`_ for why).
   * - ``check-location``
     - ``reject``
     - A container's ``CRC``, ``Checksum``, ``XOR`` or ``Parity`` with no
       ``parameterRef`` is refused as unsupported, as XTCE doesn't say
       which field holds its value (`undefined 104`_).
   * -
     - ``ignore``
     - The packet is read and written without the check, which is
       neither computed nor verified, with a warning. Source: the XTCE 1.3
       schema's note that ``parameterRef`` is optional because some
       implementations don't use XTCE to make or verify such fields. It
       was the default before 1.0, though tcs-xtce 0 gave no warning;
       ``tcsxtce-0`` takes it, with the warning.
   * - ``check-order``
     - ``reject``
     - A container one of whose checks has bits that hold another's
       field is refused as unsupported, as XTCE doesn't say in which
       order several checks are computed (`undefined 140`_), unless the
       held check comes first both in the document and in the packet.
   * -
     - ``document-order``
     - The checks are computed in the order the ``ErrorDetectCorrect``
       lists them. Source: tcs-xtce's own.
   * -
     - ``field-order``
     - The checks are computed in the order of their fields in the
       packet. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own.
   * -
     - ``as-received``
     - Each check is computed over the data as it is sent, those whose
       fields others hold first. Source: tcs-xtce's own.
   * - ``check-size``
     - ``reject``
     - A CRC's or checksum's field larger or smaller than its value is
       refused as unsupported (`undefined 26`_).
   * -
     - ``low-bits``
     - The field holds the value's low bits: a smaller value with zeros
       above it, which decoding needs to be zero, a larger one cut to the
       field's size, as CRC tools hold a truncated CRC. It was the default before 1.0, for a smaller
       value; ``tcsxtce-0`` takes it for a smaller value, and refuses a
       larger one, as tcs-xtce 0 did. Source: tcs-xtce's own.
   * - ``check-span``
     - ``reject``
     - An error check with ``reference="start"`` whose field may have bits
       after it in what the check covers, or with ``reference="end"``
       whose field isn't surely the last ``bitsFromReference`` bits, is
       refused as unsupported (`undefined 25`_). Padding to a packet's
       last byte counts as bits after the field.
   * -
     - ``exclude-field``
     - The bits to the end of the container, less the field's own: with
       ``reference="start"`` from ``bitsFromReference`` after the start,
       and with ``reference="end"`` from the start. Source: the Element
       Description's parity (660.1-G-2, 4.3.2.2.5.3, p. 4-25), its
       ``reference="end"`` taken to mean the whole container.
   * -
     - ``to-field``
     - With ``reference="start"``, the bits from ``bitsFromReference``
       after the start up to the field; with ``reference="end"``, from the
       start to ``bitsFromReference`` bits before the end. Source:
       tcs-xtce's own. It was the default before 1.0; ``tcsxtce-0`` takes
       it.
   * - ``checksum-input``
     - ``reject``
     - A checksum's or transform's algorithm given a checksum field of the
       packet as an input is refused as unsupported, as XTCE doesn't say
       whether the input is the checksum received or the one about to be
       computed (`undefined 88`_).
   * -
     - ``received``
     - The input is the checksum received when decoding; encoding the
       packet fails with ``Missing``, naming the field. Source: tcs-xtce's
       own.
   * - ``command-base-check-transform``
     - ``reject``
     - An ``ErrorDetectCorrect`` check or transform algorithms in a base
       container of a container a command includes, repeats or extends
       is refused as unsupported (`undefined 81`_), a check in a
       ``BaseMetaCommand``'s container that a meta-command's extends too. It is the only
       resolution, as a reading would cost too much (see
       `reading-undefined-81`_).
   * - ``command-base-other``
     - ``reject``
     - A ``CommandContainer`` of a meta-command with a
       ``BaseMetaCommand`` that extends a container other than its
       ``BaseMetaCommand``'s is refused as unsupported, as XTCE's
       documents disagree on whether it is allowed, and don't say
       whether the ``BaseMetaCommand``'s container is then included too
       (`contradictory 80`_).
   * -
     - ``named``
     - The container it names is its only base; the
       ``BaseMetaCommand``'s container isn't included (see
       `reading-contradictory-80`_). Source: the schema's type of
       ``BaseContainer``, which takes any container, and tcs-xtce's own
       for what it includes.
   * - ``command-calibrator``
     - ``reject``
     - The calibrator of an argument type, or of a parameter type in a
       ``CommandMetaData``, is refused as unsupported
       (`contradictory 57`_), unless it is its own inverse on a value
       held as an integer: a polynomial ``x``, or ``a - x`` on an
       integer value.
   * -
     - ``invert``
     - It maps the raw value to the engineering value, and encoding
       inverts it. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the schema's ``CalibratorType``.
   * -
     - ``direct``
     - It maps the engineering value to the raw value: encoding evaluates
       it, and decoding inverts it. A time argument's is refused as
       unsupported. Source: the Element Description (4.4.2.1, p. 4-160).
   * - ``command-container-base``
     - ``reject``
     - A ``CommandContainer`` without a ``BaseContainer`` in a meta- command
       with a ``BaseMetaCommand`` is rejected.
   * -
     - ``no-extend``
     - A ``CommandContainer`` without a ``BaseContainer`` doesn't extend its
       ``BaseMetaCommand``'s container, as the Element Description says
       (`contradictory 25`_; see `Supported XTCE`_). It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * -
     - ``extend``
     - It does, as Yamcs reads it.
   * - ``command-container-extend``
     - ``reject``
     - A ``CommandContainerSet`` container that extends a meta-command's
       ``CommandContainer`` is refused as unsupported
       (`contradictory 23`_).
   * -
     - ``own-arguments``
     - A command that includes or extends it holds that
       ``CommandContainer`` first, its argument entries taken as the
       command's own arguments of the same names (see
       `reading-contradictory-23`_). Source: the Element Description
       (4.4.6.2, p. 4-181), which calls it legal.
   * - ``command-criteria``
     - ``reject``
     - A ``RestrictionCriteria`` in commanding with a criterion other than
       an ``==`` comparison of a value with a constant is refused as
       unsupported (`undefined 38`_).
   * -
     - ``checked``
     - Such a criterion leaves the value a field, which the application
       sets and decoding and encoding check. It was the default before
       1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as the Element
       Description (4.4.5.2.4.8, p. 4-168) has the system work out a value
       that makes it true.
   * - ``command-next-container``
     - ``reject``
     - A ``NextContainer`` in a ``CommandContainer``'s ``RestrictionCriteria``
       is refused as unsupported (`contradictory 18`_). It is the only
       resolution, as a reading would cost too much (see
       `reading-contradictory-18`_).
   * - ``compare-kinds``
     - ``reject``
     - A comparison of two values of different kinds is refused as
       unsupported (`undefined 79`_). It is the only resolution, as no
       reading is reasonable: XTCE assumes both are of one type and gives
       no conversion between kinds.
   * - ``compare-range``
     - ``reject``
     - A comparison's integer value outside what its field's encoding
       holds is refused as unsupported, as the annotations of the value
       itself say (`contradictory 11`_).
   * -
     - ``truncate``
     - It is cut to the field's least significant bits, read as the
       field's encoding reads them, as the ``ComparisonType`` annotation
       says: ``300`` against an 8-bit unsigned field is ``44``, ``200``
       against an 8-bit two's complement one ``-56``. The cut value must
       still be in the ``ValidRange``. Values of BCD fields, and
       calibrated values compared as calibrated, aren't cut.
   * - ``compare-whole``
     - ``reject``
     - A criterion on a whole array or aggregate is refused as unsupported,
       as XTCE gives no form for a value to compare it with (`undefined
       77`_).
   * -
     - ``json-equal``
     - ``==`` and ``!=`` with a value written as a JSON ``initialValue`` is:
       equal when every element and member is.
   * - ``complement``
     - ``reject``
     - A MathOperation's ``~`` is refused as unsupported, as the schema
       calls it a bitwise not whose result "can only be 0 or 1"
       (`contradictory 30`_).
   * -
     - ``bitwise``
     - ``~`` gives the 64-bit two's complement of its operand, truncated
       to an integer. It was the default before 1.0; ``tcsxtce-0`` takes
       it. Source: the schema, "Bitwise not operation".
   * -
     - ``logical``
     - ``~`` gives 1 for 0 and 0 otherwise, as ``!`` does. Source: the
       schema, "The result of this can only be 0 or 1".
   * - ``container-segment-bits``
     - ``reject``
     - ``ContainerSegmentRefEntry`` segments of a container that add up to
       more than the container, though less than two copies of it, are
       refused as unsupported, as XTCE doesn't say which of them holds
       fewer bits than its ``sizeInBits`` (`ambiguous 20`_; see
       `reading-ambiguous-20`_).
   * -
     - ``first-bits``
     - The segments are laid from the container's start, in the order
       of their ``order`` attributes or else the order they come, and the
       last is short. It takes only the bits of the container it holds,
       as the user decided. Source: 660.1-G-2 4.3.4.8.6, which cuts a
       segment's size back at the container's end.
   * -
     - ``last-bits``
     - The segments are counted back from the container's end, and the
       first is short, taking only the bits of the container it holds.
       Source: 660.1-G-2 4.3.4.8.6, which cuts a segment's size back at
       the container's end.
   * - ``context-alarms``
     - ``reject``
     - An alarm with a ``ContextAlarm`` and a ``DefaultAlarm``, or with
       two ``ContextAlarm`` elements whose ``ContextMatch`` may hold at
       once, is rejected, as the readings may give it different levels
       (`contradictory 82`_).
   * -
     - ``first-active``
     - The first context whose ``ContextMatch`` holds gives the level,
       else the default. Source: the Green Book, 4.3.2.3.2 (p. 4-46),
       and the schema's "in list order". It was the default before 1.0;
       ``tcsxtce-0`` takes it.
   * -
     - ``most-severe``
     - The most severe level of all contexts whose ``ContextMatch``
       holds, else the default's. Source: the Green Book, 4.3.2.3.4 (p.
       4-53).
   * -
     - ``fall-through``
     - The first context whose ``ContextMatch`` holds and that raises a
       level gives it; when none does, the default. Source: the Green
       Book, 4.3.2.3.4 (p. 4-53).
   * - ``context-no-match``
     - ``reject``
     - An encoding with context calibrators and no ``DefaultCalibrator``
       is refused as unsupported, unless its contexts always match: one
       compares a value that is never absent with a constant by ``==``,
       another with the same constant by ``!=`` (`undefined 94`_).
   * -
     - ``raw``
     - Where no context matches, the engineering value is the raw value,
       as for a type with no calibrator. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``runtime-error``
     - Where no context matches, decoding and encoding refuse the value
       with ``Calibration``. Source: tcs-xtce's own.
   * - ``crc-direction``
     - ``reject``
     - A CRC with both a ``direction`` and ``reflectData="true"`` is rejected;
       with only one of them, the readings agree.
   * -
     - ``cancel``
     - A CRC's ``direction="leastSignificantBitFirst"`` reflects the data too,
       so with ``reflectData`` the two cancel (`undefined 51`_). It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``reflect-once``
     - The two are two ways to say the same thing: either reflects the
       data, and both together reflect it once.
   * -
     - ``direction-wins``
     - A ``direction`` written in the document decides alone whether the
       data is reflected, and ``reflectData`` is used only without one;
       the schema's default ``direction`` doesn't count as written.
   * - ``derived-match``
     - ``reject``
     - A container or meta-command derived from one, whose criteria may
       hold together with those of one derived from the same one before
       it, is rejected (`undefined 24`_, `undefined 36`_); criteria that
       leave some one value nothing it can be in both, such as ``== 1``
       and ``== 2`` or ``> 10`` and ``<= 10``, can't.
   * -
     - ``first``
     - The first in document order whose criteria hold. Source:
       tcs-xtce's own, as XTCE leaves the order to the implementer. It
       was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``runtime-error``
     - Decoding fails with ``Ambiguous`` where the criteria of more than
       one hold, and otherwise reads as ``first``. Source: tcs-xtce's
       own.
   * -
     - ``most-derived``
     - The one reached through the most derivations whose criteria, and
       those on the way to it, hold, each tried with its own entries
       decoded; decoding fails with ``Ambiguous`` where two are equally
       deep. Source: tcs-xtce's own, the most specific subtype the
       criteria identify (XTCE 1.3, 6.1.2.3.1, p. 9).
   * - ``double-overflow``
     - ``reject``
     - A finite number written as an ``xs:double`` beyond the largest
       64-bit float (about 1.8E308), such as ``1E400``, is refused
       (`undefined 99`_); ``INF``, ``-INF`` and ``NaN`` are read.
   * -
     - ``infinity``
     - It is read as the infinity of its sign. It was the default before
       1.0; ``tcsxtce-0`` takes it. Source: XML Schema 1.1 Part 2, 3.3.5,
       and IEEE 754-2019, 7.4.
   * - ``dynamic-match``
     - ``reject``
     - A ``ContainerRefEntry`` to an abstract container that others derive
       from is refused as unsupported, as XTCE's documents disagree on
       what it includes (`contradictory 22`_).
   * -
     - ``first``
     - It includes the abstract container's entries, then those of the
       first concrete container derived from it, in document order, whose
       criteria hold, or the abstract container's alone where none does.
       Source: the Green Book, 4.3.4.8.5.2 (p. 4-143) and 5.5 (p. 5-15),
       for what is included; taking the first is tcs-xtce's own.
   * -
     - ``overlay``
     - It includes the abstract container's entries, then those of every
       concrete container derived from it whose criteria hold, each from
       where the first starts, laid over one another, the packet going on
       after the one that ends furthest; or the abstract container's
       alone where none does. Encoding fails with ``BadOverlay`` where
       their bits differ. Source: the Green Book, 4.3.4.8.5.2 c) (p.
       4-143) and 5.5 (pp. 5-15 and 5-16); refusing bits that differ is
       tcs-xtce's own.
   * - ``encoding-check``
     - ``reject``
     - A CRC, checksum or XOR ``ErrorDetectCorrect`` in a data encoding is
       refused as unsupported (`undefined 63`_). It is the only resolution, as
       no reasonable reading exists (see `reading-undefined-63`_).
   * - ``encoding-kind``
     - ``reject``
     - A type with a data encoding of another kind, such as an integer type with
       a ``FloatDataEncoding``, is refused as unsupported (`undefined 65`_). It
       is the only resolution, as no reasonable reading exists (see
       `reading-undefined-65`_).
   * - ``encoding-parity``
     - ``reject``
     - A ``Parity`` ``ErrorDetectCorrect`` in a data encoding is refused as
       unsupported (`contradictory 14`_). It is the only resolution, as a
       reading would cost too much (see `reading-contradictory-14`_).
   * - ``end-not-last``
     - ``reject``
     - In a packet whose size varies, an entry located from its end must
       be its last (`undefined 28`_).
   * -
     - ``fit``
     - Entries after it in the same entry list may follow it: the packet
       ends the location's distance after it, and they must fit in that
       distance, or decoding and encoding fail with ``BadSize``; bits
       they leave are zeros. Entries of a container derived from that
       one still may not follow it. Under an ``IncludeCondition`` it
       must still be last.
   * - ``end-self-sized``
     - ``reject``
     - An entry whose size only decoding it tells, such as a terminated
       string, located from its container's end is refused, as nothing
       gives its start (`undefined 28`_).
   * -
     - ``after-previous``
     - It starts after the entry before it, as with no location, and must
       have ended by the place its location gives: decoding then moves
       there, failing with ``BadPosition`` if it ended after it, and
       encoding writes zeros up to it (in a packet whose size varies, the
       fewest that end the packet on a byte boundary, then the location's
       distance).
   * - ``end-unsized-container``
     - ``reject``
     - An entry located from the end of an included container without a
       ``SizeInBits`` whose entries' sizes vary is refused, as that
       container has no end but its entries' (`undefined 28`_).
   * -
     - ``packet-end``
     - Its container's end is taken as the end of the packet, which then
       follows the rules for an entry located from a packet's end: the
       entry must be the packet's last.
   * - ``enum-calibrator``
     - ``reject``
     - A calibrator on an enumerated or boolean type is refused as unsupported
       (`undefined 16`_). It is the only resolution, as a reading would cost too
       much (see `reading-undefined-16`_).
   * - ``enum-number``
     - ``reject``
     - A value of an enumerated type written as a number is rejected, unless it
       is a label whose own value is that number.
   * -
     - ``label-first``
     - A value of an enumerated type, written in a comparison, an assignment or
       an ``initialValue``, is one of its labels, or else an integer, one of its
       values (`contradictory 10`_). A label that is itself a number wins over a
       value. It was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``label``
     - It must be a label, as the schema and the Element Description's
       text say; a number that is no label is refused.
   * -
     - ``value-first``
     - A number is a value, even where a label is that number, as an
       example in the Element Description (5.6.2) has it; anything else
       is a label.
   * - ``enum-order``
     - ``reject``
     - ``<``, ``<=``, ``>`` and ``>=`` with a label that stands for more
       than one raw value are refused (`undefined 50`_).
   * -
     - ``first-value``
     - Such a label orders as the ``value`` of its first ``Enumeration``
       in the list.
   * - ``enum-overlap``
     - ``reject``
     - ``Enumeration`` ranges that overlap are refused as unsupported, as
       the schema's "cannot be duplicated" may mean (`undefined 20`_).
   * -
     - ``first``
     - A raw value in more than one range has the label listed first: each
       range keeps only the values no earlier one has, so a label's value,
       which encoding it writes, is its lowest value of its own. A
       ``value`` given twice is still refused, and so is a label left
       with no values.
   * - ``excluded-value``
     - ``runtime-error``
     - Encoding fails with ``Excluded`` if a value is given for a field
       that is left out of the packet: one of an entry whose
       ``IncludeCondition`` doesn't hold, a parameter an
       ``IndirectParameterRefEntry`` didn't choose, or an entry of a
       container derived from an included abstract one that wasn't
       chosen (`undefined 97`_). There is no ``reject``, as only such a
       value relies on the point (see `reading-undefined-97`_). Source:
       tcs-xtce's own.
   * -
     - ``ignore``
     - Such a value is dropped, and the packet is written without it.
       Source: tcs-xtce's own.
   * - ``external-algorithms``
     - ``reject``
     - Definitions of one name whose ``ExternalAlgorithmSet`` differs,
       and an external algorithm given for two names, are refused as an
       issue (`ambiguous 17`_).
   * -
     - ``name``
     - An algorithm is known by its name; its ``ExternalAlgorithmSet``
       is ignored.
   * - ``fixed-value-check``
     - ``reject``
     - A ``FixedValueEntry`` is refused as unsupported, as XTCE doesn't say
       whether decoding checks it (`undefined 10`_).
   * -
     - ``ignore``
     - Decoding reads its bits and ignores them. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``check``
     - Decoding refuses a packet whose bits differ from its value with
       ``InvalidValue``. Source: tcs-xtce's own.
   * - ``fixed-value-short``
     - ``reject``
     - A ``FixedValueEntry`` whose ``binaryValue`` has fewer bits than its
       ``sizeInBits`` is refused as unsupported, as Yamcs refuses it (`ambiguous
       3`_).
   * -
     - ``zero-extend``
     - A ``FixedValueEntry`` whose ``binaryValue`` has fewer bits than its
       ``sizeInBits`` gets leading zeros (`ambiguous 3`_). It was the default
       before 1.0; ``tcsxtce-0`` takes it.
   * - ``float-compare``
     - ``reject``
     - A float compared as its field holds it, with a value that field's float
       encoding doesn't hold exactly, is rejected.
   * -
     - ``double``
     - A float is compared with the value written as doubles, so a 32-bit float
       never equals ``0.1`` (`undefined 49`_). It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * -
     - ``encoded``
     - The value written is first rounded to what the field's float
       encoding holds, as the schema's "truncated" to its size may mean,
       so a 32-bit float that holds ``0.1`` equals it. This is for a value
       compared as its field holds it: a raw value, or one without a
       calibrator. A value the encoding can't hold is refused.
   * - ``float-format-size``
     - ``reject``
     - A float format's size that none of XTCE's documents lays out, such as a
       16-bit ``MILSTD_1750A``, is refused as unsupported (`contradictory 6`_).
       It is the only resolution, as no reasonable reading exists (see
       `reading-contradictory-6`_).
   * - ``float-overflow``
     - ``reject``
     - A finite value that an IEEE 754 encoding narrower than a double
       would hold as an infinity is refused with ``OutOfRange`` when it
       is encoded (`undefined 98`_). No document is refused, as any such
       encoding may meet such a value.
   * -
     - ``ieee-overflow``
     - It is encoded as the infinity of its sign, as IEEE 754 rounds it.
       It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
       IEEE 754.
   * - ``float-size``
     - ``reject``
     - A ``FloatDataEncoding`` of a size the 1.3 schema says is only valid
       for other formats -- a 16-bit ``IEEE754_1985`` or ``TI``, an 80-bit
       ``IEEE754``, a 128-bit ``IBM`` -- is refused as unsupported, as the
       Element Description lists every size for every format
       (`contradictory 6`_).
   * -
     - ``any-listed-size``
     - Such a size is taken, as the Element Description lists it, and laid
       out as tcs-xtce lays out its format at that size.
   * - ``float-type-size``
     - ``reject``
     - A float type whose written ``sizeInBits`` is narrower than what it
       may have to hold -- than a float encoding, than an integer
       encoding without a calibrator whose values it can't all hold
       exactly, or below 64 with a calibrator or held as text -- is
       refused as unsupported (`ambiguous 25`_). A size left unwritten
       never is.
   * -
     - ``encoding-size``
     - The size is a hint, and the encoding or calibration decides. It
       was the default before 1.0; ``tcsxtce-0`` takes it. Source: the
       XTCE schema.
   * -
     - ``type-size``
     - The written size is real: a 32-bit type's value is rounded to a
       32-bit float's precision, and one beyond its range is refused with
       ``OutOfRange`` when it is decoded or encoded. Source: the Element
       Description.
   * - ``foreign-command-container``
     - ``reject``
     - A ``CommandContainer`` of a meta-command without a
       ``BaseMetaCommand`` that extends another meta-command's is refused
       as unsupported, as XTCE doesn't say whose arguments that container
       holds (`undefined 73`_).
   * -
     - ``own-arguments``
     - They are the extending meta-command's arguments of the same names;
       one it hasn't is an issue (see `reading-undefined-73`_).
   * - ``forward-condition``
     - ``reject``
     - A criterion, ``IncludeCondition`` or ``IndirectParameterRefEntry`` on
       a value the telemetry packet decodes after it, or a command's
       ``IncludeCondition`` on an argument whose entry comes after it, is
       refused as unsupported (`contradictory 79`_). For an
       ``IndirectParameterRefEntry`` or a lookup's criteria it is the only
       reading, as the value isn't known when the condition is. For a
       telemetry ``IncludeCondition`` it is the only one implemented:
       ``history``, the parameter's value from the last packet that held
       it, is planned (see `Not implemented`_).
   * -
     - ``decode-then-test``
     - A derived container's ``RestrictionCriteria`` on its own entries
       are tested once those are decoded; where they don't hold, the next
       derived container is tried from the same place (`contradictory
       17`_). Source: the Green Book, 5.8.3 (p. 5-29) and its example in
       4.3.4.9.3 (p. 4-151). A command's ``IncludeCondition`` on a later
       argument stays refused.
   * -
     - ``given-value``
     - A command's ``IncludeCondition`` on an argument whose entry comes
       after it in the command tests, when the command is built, the value
       the program gives that argument; decoding such a command fails with
       ``Undecodable``, as the argument isn't read yet (see
       `reading-contradictory-79`_). Telemetry's conditions and criteria
       are read as under ``reject``. Source: the Green Book's example in
       5.8.4 (p. 5-29), whose condition compares a value that comes later.
   * - ``hook-input-order``
     - ``reject``
     - An input of a checksum's or transform's algorithm that the packet
       decodes after the algorithm runs, a parameter's value as an
       input of a stream's ``InvertAlgorithm`` or ``DecodingAlgorithm``,
       or a ``MathOperationCalibrator``'s operand naming a value decoded
       after the one calibrated, is refused as unsupported (`undefined 85`_). It is the only
       resolution, as no reading is reasonable (see
       `reading-undefined-85`_).
   * - ``idle-pattern``
     - ``reject``
     - A packet that may have bits no entry occupies, where its container
       or one it is derived from has an ``idlePattern`` other than 0, is
       rejected.
   * -
     - ``whole-container``
     - An ``idlePattern`` is the pattern of a whole container sent when
       there is no telemetry, which a packet codec never makes, and is
       ignored; unallocated bits are zero (`contradictory 21`_). It was
       the default before 1.0; ``tcsxtce-0`` takes it. Source: the Green
       Book, 4.3.4.4 (p. 4-135).
   * - ``included-assignment``
     - ``reject``
     - A value an argument assignment fixes in a conditional or repeated copy of
       an included container is rejected.
   * -
     - ``checked``
     - A value that an argument assignment or an ``==`` restriction criterion
       fixes in a container another meta-command includes is written by the
       codec in a plain copy, and is a field, which decoding and encoding check,
       in a conditional or repeated one (`undefined 39`_). It was the default
       before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``fixed``
     - It is written by the codec, and checked when decoding, in every
       copy, and is never a field: the generated code has no member for
       it and the run-time codec no slot, whose lookup says what fixes
       it; a value whose size or count it gives has the size it gives.
   * - ``indirect-boolean``
     - ``reject``
     - An ``IndirectParameterRefEntry`` chosen by a boolean is refused as
       unsupported, as XTCE doesn't say how a boolean names a parameter
       (`undefined 33`_).
   * -
     - ``string``
     - The boolean's ``oneStringValue`` or ``zeroStringValue`` is the
       parameter's name, or its alias with ``aliasNameSpace``.
   * - ``indirect-checksum``
     - ``reject``
     - An ``IndirectParameterRefEntry`` that chooses a checksum field is
       refused as unsupported (`undefined 76`_). It is the only resolution,
       as no reading is reasonable: the check would cover a packet whose
       layout only the selector gives.
   * - ``inherited-size``
     - ``reject``
     - A ``SizeInBits`` on a concrete container that others derive from
       is refused as unsupported, as it may size its own packet alone or
       its packet and theirs (`ambiguous 9`_).
   * -
     - ``shared``
     - Its packet and theirs share the size: its own is padded to it when
       no derived container matches, and theirs are padded to it too.
   * - ``initial-array-count``
     - ``reject``
     - An ``initialValue`` of an array whose count another value gives is
       rejected, as XTCE doesn't say what count it has
       (`undefined 62`_).
   * -
     - ``current``
     - It is cut, or filled out with its element type's ``initialValue``,
       to the count that value has when the initial values are set; or
       kept whole where encoding computes the count from its length (see
       `reading-undefined-62`_).
   * - ``initial-binary-short``
     - ``reject``
     - A binary ``initialValue`` shorter than its size is rejected, as
       XTCE doesn't say what fills it out (`incomplete 2`_).
   * -
     - ``pad``
     - It is padded with zeros at the front, as tcs-xtce did before.
   * - ``initial-binary-size``
     - ``reject``
     - An ``initialValue`` of binary data whose size another value gives
       is rejected, as XTCE says only that extra bits are truncated from
       the most significant end (`incomplete 1`_).
   * -
     - ``current``
     - It is fitted to the size that value has when the initial values
       are set, its own ``initialValue``, keeping its last bytes; or kept
       whole where encoding computes the size from its length (see
       `reading-incomplete-1`_).
   * - ``instance-past``
     - ``reject``
     - A ``ParameterInstanceRef`` of a negative ``instance`` is refused as
       unsupported where ``from-latest`` and ``from-instance-zero`` pick
       different values (`undefined 90`_); under ``instance-zero:last``
       they agree.
   * -
     - ``from-latest``
     - It is an earlier value of the parameter in the same packet, counted
       back from the latest; outside a packet, in a meta-command's
       verifiers and conditions, it is reported as written. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
       own.
   * -
     - ``from-instance-zero``
     - It is an earlier value of the parameter in the same packet, counted
       back from instance 0, wherever ``instance-zero`` puts it; a packet
       without one that far back is refused. Source: tcs-xtce's own.
   * - ``instance-zero``
     - ``reject``
     - A ``ParameterInstanceRef`` of instance 0 to a value the packet holds more
       than once before it is rejected.
   * -
     - ``last``
     - A ``ParameterInstanceRef``'s instance 0 is the value decoded last
       (`contradictory 28`_). It was the default before 1.0;
       ``tcsxtce-0`` takes it.
   * -
     - ``first-in-packet``
     - It is the first in the packet, as the schema has it.
   * - ``integer-prefix``
     - ``reject``
     - An integer constant written with a ``0x``, ``0o`` or ``0b`` prefix
       is refused as unsupported, as XTCE 1.3 says an integer "is base 10
       form" and XTCE 1.1 and 1.2 allowed the prefixes
       (`contradictory 46`_).
   * -
     - ``prefixed``
     - The prefix gives the integer's base: 16, 8 or 2. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: the XTCE 1.1
       and 1.2 schemas' ``ComparisonType``, and the Element Description,
       3.4.3.2.6.
   * - ``interlock-scope``
     - ``reject``
     - A meta-command that inherits an ``Interlock`` without
       ``scopeToSpaceSystem`` from a base meta-command in another
       SpaceSystem is rejected, as which SpaceSystem "contains this
       MetaCommand" there XTCE doesn't say (`undefined 58`_).
   * -
     - ``defining``
     - The base's SpaceSystem, which gives the ``Interlock``.
   * -
     - ``issuing``
     - The derived meta-command's SpaceSystem, whose sending sets it.
   * - ``json-dimensions``
     - ``reject``
     - The JSON ``initialValue`` of an array of several dimensions is
       rejected, as XTCE doesn't say whether it is arrays inside arrays
       or one array of every element (`ambiguous 18`_).
   * -
     - ``nested``
     - It is arrays inside arrays, the first dimension outermost, as
       Yamcs reads it.
   * - ``json-initial``
     - ``reject``
     - A form of an array's or an aggregate's JSON ``initialValue`` that
       Yamcs reads and a strict reading of JSON refuses is rejected
       (`undefined 53`_): a boolean written as one of its type's strings,
       a number that spells one of an enumeration's labels, or an array
       of another size than its fixed one. ``--match-implementation
       json-initial:yamcs`` reads it as Yamcs does.
   * -
     - ``strict``
     - It is refused as an issue in the document: each element and
       member is the JSON value of its kind, and an array gives one value
       for each element. Source: tcs-xtce's own, from the schema's "JSON
       syntax".
   * - ``last-array-entry``
     - ``reject``
     - A command's array entry with ``lastEntryForThisArrayInstance``
       true is rejected, as XTCE doesn't say what it means
       (`undefined 68`_).
   * - ``message-container``
     - ``reject``
     - A message whose container has a ``BaseContainer`` that lays out
       values or has ``RestrictionCriteria`` is refused as unsupported
       (`contradictory 60`_).
   * -
     - ``with-base``
     - The message is a packet derived from its container, with its bases'
       entries and criteria. Source: the schema, ``MessageType``'s
       ``ContainerRef``. It was the default before 1.0; ``tcsxtce-0`` takes
       it.
   * - ``message-match-layout``
     - ``reject``
     - A message whose criteria compare a parameter that the containers
       of the messages told apart with it don't all lay out at one place
       in a container they share is refused as unsupported
       (`incomplete 21`_).
   * -
     - ``each-candidate``
     - Each message's criteria are tested in its own container. It was
       the default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
       own.
   * -
     - ``shared-base``
     - The parameter must be laid out in a base the containers share.
       Source: the Element Description's "items of interest in a
       BaseContainer" (4.3.5, p. 4-155).
   * - ``meta-command-ref``
     - ``reject``
     - A ``MetaCommandRef`` whose meta-command makes a reference by path
       that would name something else, or nothing, from the referring
       SpaceSystem than from its own is refused as unsupported
       (`undefined 61`_).
   * -
     - ``alias``
     - It gives the meta-command a second name; the meta-command is
       compiled once, where it is defined, its references read from
       there. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own, as the Element Description's "acts as if
       the MetaCommand being referenced is in the MetaCommandSet"
       (4.4.5.4.2, p. 4-180) doesn't say whether it is a copy.
   * - ``min-conformance``
     - ``reject``
     - An alarm without a ``minConformance`` whose ``minViolations`` is more
       than 1 is rejected.
   * -
     - ``one``
     - An alarm without a ``minConformance`` leaves its alarm state after 1
       sample out of alarm, the XTCE 1.3 schema's default (`contradictory 26`_).
       It was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``min-violations``
     - It leaves it after as many as its ``minViolations``, as the
       schema's annotation says, and as XTCE 1.2, which has no default,
       has it.
   * - ``missing-terminator``
     - ``runtime-error``
     - Decoding fails with ``Unterminated`` where a ``Variable`` string
       whose size a ``DynamicValue`` or ``DiscreteLookupList`` gives holds
       no terminator within that size, and encoding fails with
       ``TooLong`` for a value that leaves no room for one (`undefined
       102`_). There is no ``reject``, as only such a packet or value
       relies on the point (see `reading-undefined-102`_). Source:
       tcs-xtce's own.
   * -
     - ``fill-allocation``
     - The string runs to the end of its size, and a value that fills it
       is written without a terminator. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * - ``mixed-bit-order``
     - ``reject``
     - A packet in which fields of different ``bitOrder`` may share an
       octet is refused as unsupported (`undefined 2`_).
   * -
     - ``share-octet``
     - They may share one, whose bits are numbered one way for all of
       them, from its most significant, the first sent. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as no
       document says how an octet holding fields of both bit orders is
       numbered.
   * - ``modulo-sign``
     - ``reject``
     - A ``%`` whose operands may be of different signs is refused as
       unsupported, as the schema leaves the sign of its result open
       (`contradictory 30`_). Only a constant, a raw value whose encoding
       is unsigned, and what operators keep of their operands' signs are
       known before a packet is read.
   * -
     - ``floored``
     - The result takes the sign of the divisor. It was the default before
       1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as a modulo
       is in mathematics.
   * -
     - ``truncated``
     - The result takes the sign of the dividend, as C's ``fmod`` gives
       it. Source: tcs-xtce's own, as a remainder is in C.
   * - ``multi-range-inside``
     - ``reject``
     - An ``AlarmMultiRanges`` with a range of the outside form whose
       middle, between its minimum and maximum, holds a value its type can
       have that no other range covers is rejected (`ambiguous 26`_).
   * -
     - ``normal-inside``
     - That middle is normal, where no other range raises it. Source: the
       schema's note on ``rangeForm``.
   * -
     - ``unspecified-inside``
     - That middle is in no range, at the level ``multi-range-outside``
       chooses. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the schema's note on ``AlarmMultiRanges``.
   * - ``multi-range-outside``
     - ``reject``
     - An ``AlarmMultiRanges`` that leaves a value its type can hold in no range
       is rejected: for an integer, any value its encoding holds; for a float,
       any value.
   * -
     - ``watch``
     - A value in no range of an ``AlarmMultiRanges``, which the schema says is
       "non-normal", is at watch (`undefined 43`_). It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * -
     - ``warning``, ``distress``, ``critical``, ``severe``
     - It is at that level. Normal isn't offered, as the schema says
       such a value isn't normal.
   * - ``name-characters``
     - ``reject``
     - A name with a character other than a letter of either case, a
       digit, ``_``, ``-`` or ``\`` is rejected, as the schema allows it
       and the specification's text doesn't (`contradictory 32`_).
   * -
     - ``permissive``
     - A name may hold any character but ``.``, ``[``, ``]``, ``:``,
       ``/`` and white space. Source: the schema, ``NameType``. It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * - ``name-scope``
     - ``reject``
     - A name found only in an enclosing SpaceSystem is rejected.
   * -
     - ``upward``
     - An unqualified name is looked up in its SpaceSystem, then in each
       enclosing one, as the Element Description says (`contradictory 29`_). It
       was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``local``
     - It is looked up in its SpaceSystem alone, as the schema says.
   * - ``negative-size``
     - ``reject``
     - A binary ``SizeInBits`` of ``-1`` is refused as unsupported, so
       that ``--skip-unsupported`` skips the packets that use it
       (`undefined 52`_).
   * -
     - ``rest-of-packet``
     - It is read as Yamcs reads it: binary data takes the rest of the
       packet and must be its last entry; transformed data is offered
       the rest, and its decoding algorithm says how much it takes.
   * - ``next-self-sized``
     - ``reject``
     - An entry located from the next entry whose size only decoding it
       tells, such as a terminated string, is refused where that next
       entry is placed from its container's start or end, as its start
       can't be found from its end (`undefined 55`_). Before an entry
       placed from the one before it, the distance is the gap between
       them under either reading.
   * -
     - ``after-previous``
     - It is read after the entry before it, and must end the location's
       bits before the next entry starts, or decoding and encoding fail
       with ``BadPosition``.
   * - ``no-encoding``
     - ``reject``
     - A type without a data encoding that a container or command lays out is
       refused as unsupported (`incomplete 3`_). It is the only resolution, as
       no reasonable reading exists (see `reading-incomplete-3`_).
   * - ``no-value-yet-alarm``
     - ``reject``
     - Another parameter's ``AlarmConditions`` or ``CustomAlarm`` given
       a value withheld under ``validity-effect:withhold`` or
       ``withhold-calibration``, a value that isn't there, is refused as
       unsupported (`undefined 129`_).
   * -
     - ``not-evaluated``, ``false``, ``true``, ``wait``
     - Not implemented yet (see `reading-undefined-129`_).
   * - ``no-value-yet-constraint``
     - ``reject``
     - A parameter that a ``TransmissionConstraint``'s condition reads
       before any value of it has come
       (`undefined 129`_). tcs-xtce evaluates no such condition yet,
       so nothing is refused.
   * -
     - ``not-evaluated``, ``false``, ``true``, ``wait``
     - Not implemented: they need a processor (see
       `reading-undefined-129`_).
   * - ``no-value-yet-criterion``
     - ``reject``
     - A custom criterion, in an alarm context or a
       ``ValidityCondition``, given a value withheld under
       ``validity-effect:withhold`` or ``withhold-calibration``, a value
       that isn't there, is refused as unsupported (`undefined 129`_).
   * -
     - ``not-evaluated``, ``false``, ``true``, ``wait``
     - Not implemented yet (see `reading-undefined-129`_).
   * - ``no-value-yet-input``
     - ``reject``
     - A parameter that an algorithm reads as an input, a periodic
       trigger's algorithm too, before any value of it has come
       (`undefined 129`_). tcs-xtce evaluates no such input yet,
       so nothing is refused.
   * -
     - ``not-evaluated``, ``false``, ``true``, ``wait``
     - Not implemented: they need a processor (see
       `reading-undefined-129`_).
   * - ``no-value-yet-significance``
     - ``reject``
     - A parameter that a ``ContextSignificance``'s condition reads
       before any value of it has come
       (`undefined 129`_). tcs-xtce evaluates no such condition yet,
       so nothing is refused.
   * -
     - ``not-evaluated``, ``false``, ``true``, ``wait``
     - Not implemented: they need a processor (see
       `reading-undefined-129`_).
   * - ``no-value-yet-time``
     - ``reject``
     - A parameter that a ``TimeAssociation`` names for its time, read
       before any value of it has come
       (`undefined 129`_). tcs-xtce evaluates no such time yet,
       so nothing is refused.
   * -
     - ``not-evaluated``, ``false``, ``true``, ``wait``
     - Not implemented: they need a processor (see
       `reading-undefined-129`_).
   * - ``non-abstract-base``
     - ``reject``
     - A sequence container that isn't abstract and that another
       container derives from is refused as unsupported, with every
       container derived from it, as a packet the derived container's
       criteria match could be either (`ambiguous 24`_).
   * -
     - ``derived``
     - Such a packet is the derived container. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``base``
     - Every packet the base's criteria match is the base; decoding
       doesn't try the containers derived from it. Source: tcs-xtce's
       own.
   * -
     - ``both``
     - Such a packet is the derived container and, as the run-time
       codec's ``Mission::also`` lists, each base it derives from that
       isn't abstract. Source: Yamcs.
   * - ``nul-width``
     - ``reject``
     - A fixed-size UTF-16 or UTF-32 string that
       ``string-fixed-padding:strip-nul`` ends at its first NUL is refused
       as unsupported, as XTCE's NUL, ``00``, may there be a zero byte or
       a whole zero character (`ambiguous 108`_).
   * -
     - ``whole-character``
     - The NUL is a whole zero code unit, two bytes in UTF-16 and four in
       UTF-32, aligned to the code units, both ways. ``tcsxtce-0`` takes
       it. Source: tcs-xtce's own.

   * - ``number-format-exponent``
     - ``reject``
     - An integer or float type whose ``NumberFormat`` has a
       ``scientific`` or ``engineering`` notation is refused as
       unsupported, as XTCE leaves its form to the locale (`undefined
       125`_).
   * -
     - ``e-notation``
     - The digits, ``E`` and the power of ten, as ``1.23E4``, the
       digits before the point grouped and limited as in normal
       notation. Source: Java's ``DecimalFormat``.
   * - ``number-format-negative``
     - ``reject``
     - An integer or float type whose ``NumberFormat`` has a
       ``numberBase`` other than ``Decimal``, and whose values can be
       negative, is refused as unsupported, as XTCE doesn't say how a
       negative value is shown in such a base (`incomplete 11`_).
   * -
     - ``sign-magnitude``
     - The negative prefix and suffix around the digits of the value's
       magnitude. Source: the schema, which describes the prefix and
       suffix for every base.
   * -
     - ``twos-complement``
     - The digits of the value's two's complement at the size of the
       type's integer encoding (see ``number-format-twos-affixes`` and
       ``number-format-twos-size``). Source: common practice.
   * - ``number-format-no-integer``
     - ``reject``
     - An integer or float type whose ``NumberFormat`` has a
       ``minimumIntegerDigits`` of 0, and whose values can have a zero
       integer part, is refused as unsupported, as XTCE doesn't say
       whether a digit shows (`incomplete 14`_).
   * -
     - ``bare-fraction``
     - No integer digit, as ``.5``, and ``0`` for zero. Source:
       tcs-xtce's own.
   * - ``number-format-overflow``
     - ``reject``
     - An integer or float type whose values can have more integer
       digits than its ``NumberFormat``'s ``maximumIntegerDigits`` is
       refused as unsupported, as XTCE doesn't say what is shown then
       (`incomplete 13`_).
   * -
     - ``value-error``
     - The document is read, and such a value is refused with
       ``Unformattable`` where it is shown. Source: tcs-xtce's own.
   * -
     - ``all-digits``
     - Every integer digit is shown. Source: tcs-xtce's own.
   * - ``number-format-rounding``
     - ``reject``
     - An integer or float type whose values can have more fraction
       digits than its ``NumberFormat``'s ``maximumFractionDigits`` is
       refused as unsupported, as XTCE doesn't say how the rest are
       dropped (`incomplete 11`_).
   * -
     - ``half-even``
     - Rounded to the nearest, a tie to an even last digit. Source:
       Java's ``DecimalFormat``, whose default it is.
   * -
     - ``half-up``
     - Rounded to the nearest, a tie towards positive infinity, as
       ``calibrated-rounding:half-up`` rounds. Source: tcs-xtce's own.
   * -
     - ``truncate``
     - The digits beyond are dropped, rounding towards zero. Source:
       tcs-xtce's own.
   * - ``number-format-symbols``
     - ``reject``
     - An integer or float type whose text can show a fraction,
       grouped digits, or a ``numberBase`` other than ``Decimal`` is
       refused as unsupported, and a NaN or an infinity with
       ``Unformattable``, as XTCE leaves their characters to the locale
       or doesn't give them (`undefined 124`_).
   * -
     - ``period-comma-lower``
     - A period before the fraction, a comma between groups of three,
       zeros added in front included, ``NaN``, ``INF`` and ``-INF``
       without prefix or suffix, ``a`` to ``f``, and no mark of the
       base. Source: tcs-xtce's own.
   * - ``number-format-twos-affixes``
     - ``reject``
     - Under ``number-format-negative:twos-complement``, an integer or
       float type whose values can be negative is refused as
       unsupported where its ``NumberFormat`` has a prefix or suffix, as
       XTCE doesn't say which a two's complement, or a positive value
       beside one, shows (`incomplete 15`_).
   * -
     - ``digits-only``
     - The two's complement's digits alone, and a positive value's
       prefix and suffix. Source: tcs-xtce's own.
   * - ``number-format-twos-size``
     - ``reject``
     - Under ``number-format-negative:twos-complement``, a calibrated,
       float or text type whose values can be negative is refused as
       unsupported, as nothing gives the size of its two's complement
       (`incomplete 16`_).
   * -
     - ``type-size``
     - The type's own ``sizeInBits``; a type that doesn't write one is
       refused. Source: tcs-xtce's own.
   * - ``number-format-unbounded``
     - ``reject``
     - An integer or float type whose ``NumberFormat`` has no
       ``maximumFractionDigits``, and whose values can have a fraction,
       is refused as unsupported, as XTCE doesn't say which digits
       "fully characterize the value" (`ambiguous 103`_).
   * -
     - ``shortest``
     - The fewest digits that read back as the same float, a single
       precision value's own. Source: tcs-xtce's own.
   * - ``number-format-zero``
     - ``reject``
     - An integer or float type whose values can be zero is refused as
       unsupported where its ``NumberFormat`` has a positive prefix or
       suffix, as XTCE leaves zero's to the implementation (`undefined
       126`_).
   * -
     - ``by-sign``
     - Zero takes the positive prefix and suffix, and negative zero the
       negative ones, as ``-0``. Source: tcs-xtce's own.
   * - ``number-text``
     - ``reject``
     - An integer or float type with a ``StringDataEncoding`` is refused
       as unsupported, as XTCE doesn't say what form its text takes
       (`undefined 19`_).
   * -
     - ``decimal-text``
     - Its text is in the lexical form of XML Schema 1.0's ``xs:integer``
       or ``xs:double``, read exactly, and written in their canonical form
       (see `reading-undefined-19`_); text of any other form fails decoding
       with ``InvalidValue``.
   * - ``offset-from-value``
     - ``reject``
     - An ``xs:dateTime`` value, such as an ``initialValue``, of a time
       whose ``ReferenceTime`` is an ``OffsetFrom`` is refused as
       unsupported, as XTCE doesn't say how it combines with the other
       time's value, known only at run time (`undefined 15`_). It is the
       only resolution for now.
   * - ``operand-kind``
     - ``reject``
     - A ``MathOperation`` operand that is a string, binary data, an array or an
       aggregate is refused as unsupported (`undefined 56`_). It is the only
       resolution, as no reasonable reading exists (see
       `reading-undefined-56`_).
   * - ``order-kinds``
     - ``reject``
     - ``<``, ``<=``, ``>`` and ``>=`` on a boolean, a string, binary data or
       a boolean's raw text are refused as unsupported, as XTCE gives them
       no order (`undefined 78`_).
   * -
     - ``natural``
     - False before true; strings, and a boolean's raw text, by Unicode code
       point; binary data as unsigned bytes, a shorter one first when it
       is the start of the other.
   * - ``overlap``
     - ``reject``
     - A packet in which a location may place an entry back over bits already
       placed is rejected, worked out from positions that don't depend on the
       data, and assumed where they do.
   * -
     - ``overwrite``
     - An entry placed back over bits already placed overwrites them when
       encoding, and reads them again when decoding (`undefined 8`_). It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``runtime-error``
     - Placing an entry before the end of the one before it fails with
       ``BadPosition``.
   * - ``parameter-set-ref``
     - ``reject``
     - A reference that would find a parameter only by way of a
       ``ParameterSet``'s ``ParameterRef``, or a ``ParameterRef`` whose
       name is had already in its SpaceSystem, is refused as unsupported,
       as XTCE doesn't say how a name finds the parameter it includes
       (`undefined 69`_).
   * -
     - ``also-here``
     - The parameter is found under its own name in the ``ParameterRef``'s
       SpaceSystem too, as one declared there would be; it stays one
       parameter (see `reading-undefined-69`_). Source, by analogy: the
       Element Description's ``MetaCommandRef``, 4.4.5.4.2.
   * -
     - ``ignore``
     - A ``ParameterRef`` has no effect on names; its reference must name
       a parameter. It was the default before 1.0; ``tcsxtce-0`` takes it.
   * - ``parameter-to-set-inheritance``
     - ``reject``
     - A meta-command that gives parameters to set, and whose base
       meta-commands give some too, is rejected, as the specification
       and the Element Description combine them differently
       (`contradictory 75`_).
   * -
     - ``base-first-all``
     - The base's come first and the derived command's are appended to
       them, all kept, as the specification and the schemas say.
   * -
     - ``own-first-replace``
     - The derived command's come first, each replacing a base's for the
       same parameter, as the Element Description's Table 4-20 says.
   * - ``partial-bit-order``
     - ``reject``
     - A ``leastSignificantBitFirst`` value of more than a byte that isn't
       whole bytes, or a string's size tag of that kind, is refused as
       unsupported, as XTCE doesn't say how it is laid out (`undefined
       3`_).
   * -
     - ``whole-value``
     - The value's bits are sent least significant first, as one string,
       whatever ``byteOrder`` says.
   * -
     - ``octet-groups``
     - The field is split into groups of 8 bits from its start, the last
       shorter, each sent least significant bit first; under
       ``mostSignificantByteFirst`` the first group is the most
       significant, and under ``leastSignificantByteFirst`` the least,
       which lays a value out as ``whole-value`` does.
   * - ``partial-bit-order-binary``
     - ``reject``
     - Binary data of more than a byte that isn't whole bytes, with ``bitOrder``
       ``leastSignificantBitFirst``, is refused as unsupported (`undefined 3`_).
       It is the only resolution, as no reasonable reading exists (see
       `reading-undefined-3`_).
   * - ``partial-byte-order``
     - ``reject``
     - A ``leastSignificantByteFirst`` value of more than a byte that isn't
       whole bytes is refused, as XTCE doesn't say how it is laid out
       (`undefined 3`_).
   * -
     - ``padded-bytes-reversed``
     - It is read as space_packet_parser reads it: its own bits, at its
       location, as a big-endian bit string, then its bytes, padded to
       whole bytes at the most significant end, reversed. A 13-bit field
       holding ``0 0001 0010 0011`` is ``0x2301``, so a value may need more
       bits than the field; encoding fails with ``OutOfRange`` for a value
       no bits read as. Values of up to 128 bits. space_packet_parser
       ignores ``bitOrder``, which XTCE defines, so a
       ``leastSignificantBitFirst`` one is refused unless
       ``--match-implementation bit-order:spp`` is given too.
   * -
     - ``lsb-first-fill``
     - It is laid out as C bit fields are on a little-endian machine: each
       octet's bits numbered from its least significant end, the value's
       bits filling them from its least significant bit up, so a 12-bit
       field holding ``0xABC`` is ``BC 0A``. Its ``bitOrder`` must be absent
       or ``leastSignificantBitFirst``; an explicit
       ``mostSignificantBitFirst`` is refused, and so is a
       ``leastSignificantBitFirst`` one unless ``partial-bit-order`` is
       ``reject``, as it lays one out otherwise. Such values share octets
       only with each other (see `reading-undefined-3`_). Values of up to
       64 bits.
   * - ``path-scope``
     - ``reject``
     - A relative path that names nothing from the SpaceSystem the
       reference is in, but something from one that encloses it, is
       refused as unsupported (`undefined 91`_).
   * -
     - ``exact``
     - It names only what it points to from the SpaceSystem the reference
       is in. Source: the Element Description, 3.3.1 b. It was the default
       before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``upward``
     - It is looked for from the SpaceSystem the reference is in, then
       from each enclosing one in turn, as ``name-scope:upward`` looks for
       an unqualified name. Source: Yamcs.
   * - ``polynomial-terms``
     - ``reject``
     - A ``PolynomialCalibrator`` with two or more ``Term`` elements of one
       ``exponent`` is refused as unsupported (`contradictory 86`_).
       Every reading takes a term's power from its ``exponent``, whatever
       its place.
   * -
     - ``accumulate``
     - Every term counts, so the coefficients of one exponent add. It was
       the default before 1.0; ``tcsxtce-0`` takes it. Source:
       space_packet_parser 6.2.0.
   * -
     - ``override``
     - A later term of an exponent replaces an earlier one, so only the
       last counts. Source: Yamcs 5.14.2, COSMOS (OpenC3) 7.6.0.
   * - ``progress-stage``
     - ``reject``
     - An ``Interlock`` with a ``verificationProgressPercentage`` and a
       ``verificationToWaitFor`` other than ``queued`` or ``executing`` is
       refused as unsupported (`contradictory 67`_).
   * -
     - ``as-given``
     - It is reported as given, with a warning. It was the default before
       1.0; ``tcsxtce-0`` takes it. Source: the Element Description
       (4.4.5.3.5.4, p. 4-174).
   * - ``range-form``
     - ``reject``
     - An alarm range without a ``rangeForm`` is rejected.
   * -
     - ``outside``
     - An alarm range without a ``rangeForm`` is of the outside form, as the
       schema has it (`contradictory 33`_). It was the default before
       1.0; ``tcsxtce-0`` takes it.
   * -
     - ``inside``
     - It is of the inside form, as the Element Description has it.
   * - ``raw-text``
     - ``reject``
     - A comparison of the raw value of a number held as text is refused as
       unsupported (`undefined 19`_).
   * -
     - ``number``
     - The raw value is the number the text spells, read as the calibrated
       value is, and the comparison's value is read as the calibrated
       value's is. Source: tcs-xtce's own, as no document says what the
       raw value of a number held as text is.
   * - ``remainder-reflect``
     - ``reject``
     - A CRC of 2 bits or more with ``reflectRemainder="true"`` is refused
       as unsupported, as reversing its remainder's bits and swapping its
       bytes give different checksums (`ambiguous 109`_).
   * -
     - ``bit-reflect``
     - The remainder's bits are reversed before the final XOR, as in the
       usual model of CRCs. It was the default before 1.0; ``tcsxtce-0``
       takes it. Source: ``CRCType``'s annotation.
   * -
     - ``byte-swap``
     - The remainder's bytes are put in the other order before the final
       XOR; a CRC that isn't a whole number of bytes is refused as
       unsupported. Source: the ``reflectRemainder`` attribute's
       annotation.
   * - ``repeat-count``
     - ``reject``
     - Every ``RepeatEntry`` is rejected, as the readings differ by one on every
       count.
   * -
     - ``count-all``
     - A ``RepeatEntry`` ``Count`` is the number of entries (`contradictory
       15`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``count-extra``
     - It is the number of repeats after the first, so 0 is one entry.
   * - ``repeat-encode``
     - ``reject``
     - An entry with a ``RepeatEntry`` whose count can be above 1, a fixed
       count above 1 or one another value gives, is rejected, as XTCE
       doesn't say whether encoding takes a value for each copy or one
       value for them all (`ambiguous 107`_). A fixed count of 1 is
       accepted. Decoding is the same under every reading.
   * -
     - ``each-copy``
     - Encoding takes a list with a value for each copy; where another
       value gives the count, encoding works it out from the list's
       length. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own.
   * -
     - ``same-value``
     - Encoding takes a list of one value, written into every copy; where
       another value gives the count, the program gives that value (see
       `reading-ambiguous-107`_). Source: tcs-xtce's own.
   * - ``repeat-initial``
     - ``reject``
     - An entry with a ``RepeatEntry`` whose parameter or argument has an
       ``initialValue``, or a repeated ``ContainerRefEntry`` whose
       container holds one, is rejected, as XTCE doesn't say what the
       copies start with (`undefined 64`_).
   * -
     - ``each``
     - Every copy starts with the ``initialValue``, or a container's copy
       with those of its values; where another value gives the count, as
       many as ``initial-array-count`` says (see
       `reading-undefined-64`_).
   * - ``repeated-check``
     - ``reject``
     - An ``ErrorDetectCorrect`` check in a repeated container, of it, a
       base container of it or a container it includes, is refused as
       unsupported, as XTCE doesn't say what it covers (`undefined 31`_).
   * -
     - ``each-copy``
     - Each copy is checked on its own: the container's and its bases'
       checks cover the copy, an included container's that container.
   * - ``repeated-check-field``
     - ``reject``
     - A checksum field with a ``RepeatEntry`` is refused as unsupported
       (`undefined 31`_). It is the only resolution, as no reasonable
       reading exists (see `reading-undefined-31`_).
   * - ``restriction-pattern``
     - ``reject``
     - A string type's ``restrictionPattern`` is refused as unsupported,
       so that ``--skip-unsupported`` skips the packets that use it, as
       XTCE gives it no syntax and doesn't say whether it matches the
       whole string (`undefined 18`_).
   * -
     - ``whole``
     - It is a regular expression of the syntax string alarms' are read
       with (see `reading-undefined-40`_), and must match the whole
       string: decoding and encoding refuse a value that doesn't with
       ``OutOfRange``, and an ``initialValue`` that doesn't is refused.
   * -
     - ``search``
     - The same, but a match anywhere in the string is enough, as with
       Python's ``re.search``: ``^`` anchors it at the start, and ``$`` at
       the end or before a newline that ends the string.
   * - ``segment-order``
     - ``reject``
     - A value split into two or more segments is rejected.
   * -
     - ``msb-first``
     - A value's segment of lowest ``order``, or without ``order`` its first in
       the document, holds its most significant bits (`contradictory 20`_). It
       was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``lsb-first``
     - It holds its least significant bits.
   * - ``segment-repeat-order``
     - ``reject``
     - A parameter's segment entry with an ``order`` that a
       ``RepeatEntry`` repeats a fixed number of times, more than once, is
       refused as unsupported (`undefined 87`_).
   * -
     - ``count-up``
     - The repeats are the parts numbered up from the ``order``. Source:
       tcs-xtce's own. It was the default before 1.0; ``tcsxtce-0`` takes
       it.
   * -
     - ``same``
     - Every repeat is the part the ``order`` numbers, the repeats one
       after another in packet order. Source: tcs-xtce's own.
   * - ``segmented-check``
     - ``reject``
     - A check whose field is split into ``ParameterSegmentRefEntry``
       segments is refused as unsupported, as XTCE doesn't say which of
       the field's places the bits it covers run up to (`undefined 83`_).
   * -
     - ``first-segment``
     - It covers the bits up to the field's first segment, and the value
       goes in the segments as any segmented value does (see
       `reading-undefined-83`_).
   * - ``self-name``
     - ``reject``
     - An unqualified SpaceSystem reference that only the name of a
       SpaceSystem the search looks in matches, such as ``T`` inside the
       root ``T``, is rejected (`undefined 86`_), and so is a relative
       path whose first step only the SpaceSystem it is written in
       matches, such as ``T/P`` inside ``T``, where the readings differ.
       ``tcsxtce-0`` refuses either as tcs-xtce 0 did: the reference as
       unresolved, an issue in the document, and the path as
       ``path-scope`` says.
   * -
     - ``includes-self``
     - Each SpaceSystem searched counts itself as a node of the tree, so
       the reference names it, and a path's first step may name it.
       Source: the Green Book, 3.3.1 a) (p. 3-2).
   * - ``sending-inheritance``
     - ``reject``
     - A meta-command whose base gives a ``TransmissionConstraintList``,
       an ``Interlock`` or ``ParametersToSuspendAlarmsOnSet`` is refused
       as unsupported (`undefined 57`_). Significances, verifiers and
       parameters to set have issues of their own.
   * -
     - ``inherit``
     - Its transmission constraints come first, then each base's; its
       ``Interlock`` replaces its bases', or is its nearest base's; its
       alarm suspensions come first, each replacing a base's for the same
       parameter. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: the Element Description's Table 4-20 (4.4.5.2.3.4, pp.
       4-164 and 4-165).
   * -
     - ``base-first``
     - As ``inherit``, but each base's transmission constraints come
       first, the furthest base's first, then its own. Source: the
       schema's ``TransmissionConstraintListType`` (XTCE 1.3, line 2394;
       1.2, line 2320; 1.1, line 1013).
   * - ``short-flag``
     - ``reject``
     - A ``VariableFrameStream``'s flag of fewer than 2 bits is refused as
       unsupported (`undefined 29`_). It is the only resolution, as no
       reasonable reading exists (see `reading-undefined-29`_).
   * - ``signed-one-bit``
     - ``reject``
     - A 1-bit signed integer is refused as unsupported (`undefined 21`_).
   * -
     - ``twos``
     - A 1-bit two's complement integer holds 0 or -1, as wider ones' sign
       bit would give; 1-bit sign-magnitude and ones' complement integers
       are still refused, as each would hold only 0.
   * -
     - ``arithmetic``
     - Each encoding's own arithmetic: two's complement holds 0 or -1, as
       under ``twos``; sign-magnitude and ones' complement read either bit
       as 0 (+0 and -0), and encode 0 as a 0 bit, refusing any other value
       with ``OutOfRange``.
   * - ``significance-inheritance``
     - ``reject``
     - A meta-command with more than one ``DefaultSignificance`` on its
       chain of base meta-commands, its own included, is refused as
       unsupported, with those derived from it (`contradictory 74`_).
   * -
     - ``override``
     - The nearest ``DefaultSignificance``, the command's own, else its
       nearest base's, overrides the others: ``default_significances``
       gives it alone. It was the default before 1.0, as
       ``default_significance`` read it; ``tcsxtce-0`` takes it. Source:
       the Element Description's Table 4-20.
   * -
     - ``additive``
     - Every ``DefaultSignificance`` on the chain holds:
       ``default_significances`` gives each, the command's own first.
       Source: the specification's text (6.1.3.2.5), "MetaCommands will
       also inherit any Significance defined in the Base MetaCommand".
   * - ``size-absent``
     - ``reject``
     - A size, count or index from a value with an ``IncludeCondition`` is
       refused as unsupported, as XTCE doesn't say what it is when the
       value is absent (`undefined 72`_).
   * -
     - ``runtime-error``
     - Decoding and encoding fail with ``Missing`` when the value is
       absent.
   * - ``size-range``
     - ``reject``
     - A string type's ``SizeRangeInCharacters`` is rejected, as XTCE's
       documents read it as a length in characters, a length in bits or
       a range of character codes (`contradictory 8`_).
   * -
     - ``characters``
     - It is the least and most characters (Unicode code points, not
       bytes) a value may have: decoding and encoding both refuse one
       with fewer or more with ``OutOfRange``, and an ``initialValue``
       outside it is refused.
   * - ``size-tag-byte-order``
     - ``reject``
     - A string with ``byteOrder`` ``leastSignificantByteFirst`` whose
       size tag is more than a byte is refused as unsupported
       (`undefined 4`_).
   * -
     - ``most-significant-first``
     - The size tag is laid out most significant byte first, whatever
       ``byteOrder`` says. It was the default before 1.0; ``tcsxtce-0``
       takes it. Source: tcs-xtce's own.
   * -
     - ``as-declared``
     - The size tag is laid out as ``byteOrder`` says, as an unsigned
       integer of the string encoding's ``bitOrder`` and ``byteOrder``;
       one not whole bytes, most significant bit first, is refused as
       unsupported. Source: the schema's ``DataEncodingType``, whose
       ``byteOrder`` "Describes the endianness of the encoded value".
   * - ``size-tag-unit``
     - ``reject``
     - A string with a ``LeadingSize``, in any character set, is refused
       as unsupported, as a tag counting bytes, one counting bits and one
       counting characters differ in every one (`undefined 12`_).
   * -
     - ``bytes``
     - The size tag counts the string's bytes, those of a byte order mark
       among them. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own.
   * -
     - ``bits``
     - The size tag counts the string's bits, those of a byte order mark
       among them; decoding fails with ``InvalidValue`` where it isn't
       whole bytes.
   * -
     - ``characters``
     - The size tag counts the string's characters, a byte order mark not
       among them, as it is no character of the text; a character of two
       UTF-16 code units counts once.
   * - ``size-value``
     - ``reject``
     - A size, count or index from a float or an enumeration is refused
       as unsupported, as XTCE doesn't say what a size that isn't a whole
       number is (`undefined 71`_).
   * -
     - ``whole-number``
     - The float's value, or the enumeration's integer value, adjusted,
       gives the size; decoding and encoding fail with ``BadSize`` unless
       it is a whole number from 0 to the size's largest.
   * - ``space-system-at-risk``
     - ``reject``
     - A meta-command that inherits a ``Significance`` without
       ``spaceSystemAtRisk`` from a base meta-command in another
       SpaceSystem is rejected, as which SpaceSystem is "the current
       SpaceSystem" there XTCE doesn't say (`undefined 54`_).
   * -
     - ``defining``
     - The base's SpaceSystem, which defines the significance.
   * -
     - ``issuing``
     - The derived meta-command's SpaceSystem, whose issuance it is.
   * - ``spline-extrapolate``
     - ``reject``
     - A spline calibrator with ``extrapolate`` true and a segment at an
       end that isn't flat (order 0) is refused as unsupported
       (`incomplete 8`_).
   * -
     - ``end-segment``
     - Below the first point and above the last, the interpolation of the
       segment at that end is extended. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: the schema's "the closest outside
       point and the associated interpolation".
   * -
     - ``clamp``
     - Below the first point and above the last, the value is that end
       point's calibrated value. Source: tcs-xtce's own.
   * - ``spline-order``
     - ``reject``
     - A spline calibrator with a segment of order above 1, or whose
       points' orders differ, is refused as unsupported (`ambiguous 6`_).
   * -
     - ``per-segment``
     - Each segment is the polynomial of its order through its first
       point and those after it (or as many before it as the end of the
       points needs), and a point's own ``order`` covers the segment that
       starts at it. It was the default before 1.0; ``tcsxtce-0`` takes
       it. Source: tcs-xtce's own.
   * - ``spline-outside``
     - ``runtime-error``
     - Decoding fails with ``Calibration`` for a raw value outside the
       points of a spline whose ``extrapolate`` is false, and so does
       encoding one (`undefined 96`_). There is no ``reject``, as only
       such a value relies on the point (see `reading-undefined-96`_).
       Source: tcs-xtce's own.
   * -
     - ``clamp``
     - Such a raw value takes the calibrated value of the nearer end
       point. Source: tcs-xtce's own.
   * - ``spline-point-order``
     - ``reject``
     - A spline calibrator whose points aren't in increasing order of raw
       value, as the document gives them, is refused as unsupported
       (`undefined 118`_).
   * -
     - ``sort``
     - The points are sorted by raw value, each point's ``order`` moving
       with it; two at one raw value are refused as unsupported. It was
       the default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
       own.
   * -
     - ``step``
     - The points are sorted so, and of two at one raw value the later in
       the document applies from that value on, in a spline of order 0 or
       1 throughout, not at an end where a value outside the points is
       given. Source: tcs-xtce's own.
   * - ``stack-result``
     - ``reject``
     - A ``MathOperation``, of a calibrator or an algorithm, that leaves
       more than one value on its stack is refused as unsupported
       (`undefined 131`_). One that leaves none, or whose operator finds
       too few operands, is an issue in the document.
   * -
     - ``top``
     - The value on top of the stack is the result, the others ignored.
       Source: tcs-xtce's own.
   * - ``starting-index``
     - ``reject``
     - An array type with a dimension whose ``StartingIndex`` isn't a
       ``FixedValue`` of 0 is refused as unsupported (`ambiguous 7`_).
   * -
     - ``offset``
     - The dimension holds ``EndingIndex`` - ``StartingIndex`` + 1
       elements, indexed from ``StartingIndex``. It was the default before
       1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, after the
       schema's word ``StartingIndex``.
   * - ``stream-sources``
     - ``reject``
     - A stream fed from two places, through a ``StreamRef`` or a
       ``CustomStream``, is refused as unsupported, with the streams it
       feeds (`undefined 84`_). It is the only resolution, as no reading
       is reasonable (see `reading-undefined-84`_).
   * - ``string-bit-order``
     - ``reject``
     - A string or binary encoding whose ``bitOrder`` is
       ``leastSignificantBitFirst`` is refused as unsupported, as XTCE
       describes ``bitOrder`` only for numbers (`undefined 4`_).
   * -
     - ``per-byte``
     - Each byte is least significant bit first, and a string's size tag
       is an integer in that bit order, laid out as ``bit-order-scope`` or
       ``partial-bit-order`` says. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own, applying the
       Element Description's ``bitOrder`` (4.3.2.2.5.2, p. 4-24) to each
       byte as a number.
   * - ``string-escapes``
     - ``reject``
     - A string ``initialValue`` may have C's simple escapes and ``\0``;
       octal, hexadecimal and universal-character escapes are refused as
       unsupported (`undefined 23`_, `contradictory 41`_).
   * -
     - ``full-escapes``
     - It may have all of C's escapes, read as C reads them: ``\ooo`` (one
       to three octal digits) and ``\x`` (every hexadecimal digit that
       follows) each give one code unit of the string's character set, so
       ``\xC3\xA9`` is é in UTF-8 and Ã© in ISO-8859-1, and code units in a
       row must be text in that set; ``\u`` with four hexadecimal digits
       and ``\U`` with eight give a character.
   * - ``string-fixed-padding``
     - ``reject``
     - A fixed-size string with neither a ``TerminationChar`` nor a
       ``LeadingSize`` is refused as unsupported, as XTCE doesn't say
       whether it ends at a NUL character (`contradictory 73`_).
   * -
     - ``keep-padding``
     - The string is its whole field, zero bytes too, as the Element
       Description (4.3.2.2.5.5.4) says, and as Yamcs and
       space_packet_parser read it; encoding refuses a string that doesn't
       fill the field with ``OutOfRange``. ``tcsxtce-0`` takes it, though
       tcs-xtce 0 wrote a shorter string followed by zeros.
   * -
     - ``strip-nul``
     - It ends at its first NUL character, a zero byte in UTF-8 and the
       single-byte sets (in UTF-16 and UTF-32 see ``nul-width``), or at
       the field's end, as the schema's
       default ``TerminationChar``, ``00``, would make it; a shorter
       string is written followed by a NUL character and zeros to the
       field's end.
   * - ``string-size-includes``
     - ``reject``
     - A string with a ``LeadingSize`` or a ``TerminationChar`` is refused
       as unsupported, as its fixed size or ``maxSizeInBits`` may count
       them or not (`undefined 12`_).
   * -
     - ``counted-in``
     - The size tag and the terminator count in the fixed size, in
       ``maxSizeInBits`` and in a size another value gives, which is the
       string's whole allocation. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``counted-apart``
     - A fixed size and ``maxSizeInBits`` count the characters alone: the
       size tag takes bits of its own just before them, and the terminator
       just after them, a fixed-size string's terminator following it even
       where it fills its size. A terminated or tagged string whose size a
       ``DynamicValue`` or ``DiscreteLookupList`` gives is refused, as that
       size is its whole allocation, which leaves nothing outside it; this
       is a refusal only, as no reading fits both (use ``counted-in``).
   * - ``string-sizes``
     - ``reject``
     - A fixed string with both a ``LeadingSize`` and a fixed size is refused as
       unsupported, as the Element Description says (`contradictory 7`_).
   * -
     - ``tag-or-terminator``
     - A fixed string with both a ``LeadingSize`` and a ``TerminationChar`` is
       sized by its tag, and a ``Variable`` string with a ``DynamicValue`` or
       ``DiscreteLookupList`` as well as a tag or terminator takes the whole
       allocation that value gives, its characters ended by the tag or
       terminator within it, as the schema allows (`contradictory 7`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
   * - ``subset-initial``
     - ``reject``
     - An entry whose ``DimensionList`` gives part of an array, where the
       parameter or argument has an ``initialValue``, is rejected, as XTCE
       doesn't say which elements the part starts with
       (`undefined 66`_).
   * -
     - ``indices``
     - The part starts with the ``initialValue``'s elements at its
       indices; where another value gives its size, as many as
       ``initial-array-count`` says (see `reading-undefined-66`_).
   * - ``sync-check``
     - ``reject``
     - A fixed frame stream's ``SyncStrategy`` with a
       ``checkToLockGoodFrames`` above 1, or a ``verifyToLockGoodFrames``
       above 0 (4 by default), is refused as unsupported
       (`ambiguous 10`_).
   * -
     - ``consecutive``
     - Verify and Check lock after ``verifyToLockGoodFrames`` and
       ``checkToLockGoodFrames`` good markers in a row, the marker Search
       found counting toward Verify's; a miss in either goes back to
       Search. It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own, after the attributes' names.
   * - ``system-alias-path``
     - ``reject``
     - A reference whose path uses a SpaceSystem's alias as a step is
       rejected, as XTCE doesn't say whether a step may be one
       (`undefined 70`_).
   * -
     - ``not-visible``
     - Such a step names nothing, so the reference is unresolved, an
       issue in the document. Source: the Green Book, 3.4.2.5, its note
       (p. 3-5).
   * - ``telemetry-command-container``
     - ``reject``
     - A telemetry ``ContainerRefEntry`` or ``BaseContainer`` that names a
       meta-command's ``CommandContainer`` is refused as unsupported
       (`contradictory 23`_). It is the only resolution, as no reasonable
       reading exists (see `reading-contradictory-23`_).
   * - ``time-no-encoding``
     - ``reject``
     - A time type without an ``Encoding`` that a packet lays out is refused as
       unsupported (`contradictory 12`_); one no packet lays out is taken,
       as a local value. No reading lays one out (see
       `reading-contradictory-12`_). It was the default before 1.0;
       ``tcsxtce-0`` takes it.
   * -
     - ``invalid``
     - Every time type without an ``Encoding`` is an issue in the
       document, used or not. Source: the schema, ``BaseTimeDataType``'s
       annotation.
   * - ``time-operand``
     - ``reject``
     - An absolute time as an operand of a ``MathOperation`` or
       ``MathOperationCalibrator`` is rejected, as XTCE gives no number
       for a point in time (`undefined 56`_).
   * -
     - ``type-epoch``
     - Its seconds since its own type's reference time, its ``Epoch`` or
       ``OffsetFrom``, as its value is given elsewhere.
   * - ``time-scale-order``
     - ``reject``
     - A time held as bytes that transform algorithms make into seconds,
       with units, a ``scale`` or an ``offset``, is refused as
       unsupported, as XTCE doesn't say whether they apply to what the
       algorithm gives (`undefined 15`_).
   * -
     - ``after-transform``
     - The algorithm's value is taken in the units, then multiplied by
       the ``scale`` and the ``offset`` added; a ``scale`` of 0 is
       refused.
   * - ``time-text-scale``
     - ``reject``
     - A time held as text, or as binary data without a transform, with units, a
       ``scale`` or an ``offset``, is refused as unsupported (`undefined 15`_,
       `undefined 19`_). It is the only resolution, as no reasonable reading
       exists (see `reading-undefined-15`_).
   * - ``time-zone``
     - ``reject``
     - An ``xs:dateTime`` without a time zone, of a time counted from a ``TAI``,
       ``J2000`` or ``GPS`` epoch, is refused as unsupported (`undefined 17`_).
   * -
     - ``utc``
     - It is read as a time of UTC, as one without a zone is for a ``UNIX``
       epoch or an epoch given as a date. Source: tcs-xtce's own; the Element
       Description only recommends a zone (3.4.3.2.6, p. 3-9).
   * - ``transform-bit-order``
     - ``reject``
     - Transformed binary data whose ``bitOrder`` is
       ``leastSignificantBitFirst`` is refused as unsupported (`undefined 30`_).
       It is the only resolution, as a reading would cost too much (see
       `reading-undefined-30`_).
   * - ``transform-bits``
     - ``reject``
     - Transformed binary data that isn't whole bytes is refused as unsupported
       (`undefined 30`_). It is the only resolution, as a reading would cost too
       much (see `reading-undefined-30`_).
   * - ``transform-check``
     - ``reject``
     - An ``ErrorDetectCorrect`` check of a transformed container, or of one it
       includes, is refused as unsupported (`undefined 27`_).
   * -
     - ``before``
     - An ``ErrorDetectCorrect`` check of a transformed container, or of one it
       includes, covers its bytes before the transform, its entries (`undefined
       27`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
   * - ``transform-size``
     - ``reject``
     - A transformed container whose ``SizeInBits`` isn't whole bytes,
       or an included or repeated one without one, is refused as
       unsupported (`undefined 30`_). It is the only resolution, as a
       reading would cost too much (see `reading-undefined-30`_).
   * - ``transform-start``
     - ``reject``
     - Transformed data that may not start on a byte boundary is refused
       as unsupported (`undefined 30`_). It is the only resolution, as a
       reading would cost too much (see `reading-undefined-30`_).
   * - ``trigger-abstract-container``
     - ``reject``
     - An algorithm whose ``OnContainerUpdateTrigger`` names a container
       that the packet's container derives from is refused as unsupported
       where nothing else triggers it in that packet (`ambiguous 105`_).
   * -
     - ``derived-too``
     - Every container derived from the one named triggers it. It was the
       default before 1.0; ``tcsxtce-0`` takes it. Source: the Element
       Description, by analogy with a Service's containers.
   * -
     - ``exact``
     - Only the container named triggers it, which an abstract one never
       is. Source: tcs-xtce's own.
   * - ``trigger-container``
     - ``reject``
     - A ``CustomAlgorithm`` with a ``triggerContainer`` is refused as
       unsupported where a packet triggers it (`ambiguous 106`_). It is the
       only resolution, as no reading is reasonable (see
       `reading-ambiguous-106`_).
   * - ``trigger-none``
     - ``reject``
     - A ``CustomAlgorithm`` without a ``TriggerSet`` is refused as
       unsupported in a packet that holds one of its inputs
       (`undefined 127`_).
   * -
     - ``never``
     - No packet runs it. It was the default before 1.0; ``tcsxtce-0``
       takes it. Source: tcs-xtce's own.
   * -
     - ``any-input``
     - A packet that holds one of its inputs runs it, as one that holds a
       parameter of an ``OnParameterUpdateTrigger`` does, and
       ``trigger-update`` applies. Source: tcs-xtce's own.
   * - ``trigger-update``
     - ``reject``
     - An algorithm that a packet triggers only by holding a parameter of
       one of its ``OnParameterUpdateTrigger`` elements is refused as
       unsupported, as XTCE doesn't say whether a value equal to the last
       one is an update (`ambiguous 104`_).
   * -
     - ``every-sample``
     - Every value the packet holds is an update. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``changed-value``
     - Only a value that differs from the last is. Not implemented: it
       needs a processor (see `reading-ambiguous-104`_).
   * - ``undefined-arithmetic``
     - ``runtime-error``
     - A value one of whose operations is undefined, such as ``/`` by 0,
       fails with ``Undefined``: decoding a field whose calibrator has
       one, or a ``MathAlgorithm``'s output (`undefined 47`_). There is
       no ``reject``, as only such a value relies on the point (see
       `reading-undefined-47`_). Source: tcs-xtce's own.
   * -
     - ``float-result``
     - The operation gives what IEEE 754 arithmetic gives, such as an
       infinity or NaN, and the value carries on. It was the default
       before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * - ``unlisted-enum``
     - ``reject``
     - An enumerated type whose encoding can hold a value that no label lists is
       rejected, and so is a boolean type held in an integer of more than
       one bit, which can hold a raw value other than 0 and 1.
   * -
     - ``runtime-error``
     - Decoding and encoding refuse an enumerated value that no label lists,
       and decoding a boolean's raw value other than 0 and 1, with
       ``InvalidValue`` (`undefined 13`_). It was the default before 1.0;
       ``tcsxtce-0`` takes it.
   * -
     - ``accept``
     - Both take an enumerated value that no label lists: the generated
       code keeps the raw value, and the run-time codec's Python ``decode``
       gives its number. The run-time codec keeps a boolean's raw value
       other than 0 and 1 as that integer, and encodes it back unchanged;
       the generators refuse a boolean held in more than one bit.
   * - ``unlisted-enum-alarm``
     - ``reject``
     - Under ``unlisted-enum:accept``, an alarm on an enumerated type whose
       integer encoding can hold a raw value that no label lists is
       rejected.
   * -
     - ``default-level``
     - Such a value is at the alarm's ``defaultAlarmLevel`` (`undefined
       46`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
       Source: tcs-xtce's own, as the schema's ``defaultAlarmLevel`` is
       for values no alarm matches.
   * -
     - ``watch``, ``warning``, ``distress``, ``critical``, ``severe``
     - It is at that level; labels no ``EnumerationAlarm`` names keep the
       ``defaultAlarmLevel``. Normal isn't offered, as the schema makes
       such a value an alarm case. Source: the schema's
       ``EnumerationAlarmType``.
   * - ``unused-bits``
     - ``reject``
     - A packet that may have bits no entry occupies is rejected: padding to a
       size, a gap a location may leave, space left after a string within
       the size another value gives it, and bits after the last entry in its
       byte. Where that depends on the data, it is assumed.
   * -
     - ``unchecked``
     - Decoding doesn't look at bits that no entry occupies (`undefined 6`_),
       the bits that end a container on an octet boundary too (`undefined
       7`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``must-be-zero``
     - Decoding fails with ``Unused`` unless padding, gaps that locations
       leave, space left after a string within the size another value gives
       it and the bits after the last entry in its byte are zero, as
       CCSDS's spare bits are. Data a transform algorithm makes is not
       checked.
   * - ``utf-byte-order``
     - ``reject``
     - A ``UTF-16`` or ``UTF-32`` string with a ``leastSignificantByteFirst``
       ``byteOrder`` is rejected; big endian, both write it alike.
   * -
     - ``follow-byte-order``
     - ``UTF-16`` and ``UTF-32`` are written in ``byteOrder``'s order, after a
       byte order mark that says so (`contradictory 1`_). It was the default
       before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``always-big-endian``
     - They are written big endian after the mark, whatever ``byteOrder``
       says, as Java, and so Yamcs, writes ``UTF-16``. Either way they are
       read in the order the mark gives.
   * - ``valid-range``
     - ``reject``
     - A type whose encoding can hold a value outside its ``ValidRange`` is
       rejected: worked out for an integer, and for a float held as an integer
       without a calibrator; a float encoding, which holds NaN, and a calibrated
       float always are.
   * -
     - ``runtime-error``
     - Decoding refuses a value outside its type's ``ValidRange`` (an argument's
       ``ValidRangeSet``) with ``OutOfRange`` (`contradictory 34`_). It was the
       default before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``accept``
     - Decoding takes it; encoding still refuses it.
   * - ``valid-range-domain``
     - ``reject``
     - A type with a calibrator and a ``ValidRange`` (an argument type's
       ``ValidRangeSet``) is rejected, as the documents apply the range to
       the calibrated value and to the raw value (`contradictory 35`_).
   * -
     - ``calibrated``
     - The range applies to the calibrated value; a calibrated type
       whose range has ``validRangeAppliesToCalibrated="false"`` is
       refused, as the range would never be checked. Source: the schema.
       It was the default before 1.0; ``tcsxtce-0`` takes it, but leaves
       such a range unchecked, as tcs-xtce 0 did.
   * -
     - ``raw``
     - The range applies to the raw value, whatever
       ``validRangeAppliesToCalibrated`` says; encoding checks the raw
       value as its encoding rounds it. Source: the Green Book, 4.3.2.4.4.2
       (p. 4-86) and 4.3.2.4.6.2 (p. 4-94).
   * - ``valid-range-inheritance``
     - ``reject``
     - An integer or float argument type with a ``ValidRangeSet``, whose
       base type has one with ranges, is rejected, as its ranges replace
       its base type's by one reading, come before them by another and
       bound them by a third (`contradictory 81`_).
   * -
     - ``intersect``
     - Its ranges further bound its base type's: a value is valid where it
       lies in one of its ranges and in one of its base type's; a type
       none of whose ranges overlaps any of its base type's is refused as
       invalid, and one whose ranges apply to calibrated values where its
       base type's apply to raw ones, or the other way, as unsupported,
       as under ``prepend``. Source: the XTCE 1.1 schema, the annotation of
       ``IntegerArgumentType``'s and ``FloatArgumentType``'s
       ``ValidRangeSet`` (lines 903 and 925), "Used to further bound
       argument values inside the ValidRange for the overall Data
       Type".
   * -
     - ``override``
     - Its ranges replace its base type's. Source: the Green Book, Table
       4-2 (p. 4-19), through 4.4.4.2 (p. 4-161). It was the default
       before 1.0; ``tcsxtce-0`` takes it.
   * -
     - ``prepend``
     - Its ranges come before its base type's, and a value in any of them
       is valid; a type whose ranges apply to calibrated values where its
       base type's apply to raw ones, or the other way, is refused as
       unsupported, as one set's ranges would be checked against the
       other kind of value. Source: the Green Book, 4.4.4.2 (p. 4-161).
   * - ``validity-effect``
     - ``reject``
     - A ``ValidityCondition`` on a parameter that feeds its own alarm,
       an algorithm, another parameter's alarm context or
       ``ValidityCondition``, or a context calibrator's match is refused
       as unsupported (`undefined 119`_).
   * -
     - ``mark-only``
     - A value whose condition doesn't hold is reported invalid, and
       nothing else changes: its alarm is evaluated and counted. Source:
       the schema, which says only that the parameter isn't valid.
   * -
     - ``no-alarm``
     - Such a value also has no alarm level, and the alarm monitor
       neither counts nor records it. It was the default before 1.0;
       ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
   * -
     - ``withhold``
     - As ``no-alarm``, and the value is absent to the algorithms, alarm
       contexts and other ``ValidityCondition`` elements that read it.
       Source: tcs-xtce's own.
   * -
     - ``withhold-calibration``
     - As ``withhold``, and absent to context calibrators' matches too.
       Source: tcs-xtce's own.
   * - ``verifier-inheritance``
     - ``reject``
     - A meta-command that gives Complete verifiers, or Execution
       verifiers, as its base meta-command does too, is rejected, as
       XTCE's documents combine them three ways (`contradictory 66`_).
       A stage of one verifier is the meta-command's own in every
       reading.
   * -
     - ``base-first-all``
     - Its own come after its base's, for both, as the schema says.
   * -
     - ``base-first-complete``
     - Its own Complete verifiers come after its base's, and its own
       Execution verifiers replace its base's, as the specification
       says.
   * -
     - ``own-first-complete``
     - Its own Complete verifiers come first, and a base's of the same
       name is dropped; its own Execution verifiers replace its base's,
       as the Element Description's Table 4-20 says.
   * - ``wide-calibration``
     - ``reject``
     - A calibrated integer type wider than 64 bits is refused as
       unsupported, as calibration is in 64-bit floating point, which
       can't hold all its values (`undefined 22`_).
   * -
     - ``double``
     - It is calibrated in 64-bit floating point all the same, and the
       result rounded as ``calibrated-rounding`` says; decoding and encoding
       refuse a value outside the type's range with ``OutOfRange``.
   * - ``withheld-input``
     - ``reject``
     - An algorithm given a value that ``validity-effect:withhold`` or
       ``withhold-calibration`` may withhold is refused as unsupported
       (`undefined 119`_).
   * -
     - ``absent``
     - It runs without the value, as when the packet doesn't hold it.
       Source: tcs-xtce's own.
   * -
     - ``skip``
     - It doesn't run, and its outputs have no value. Source: tcs-xtce's
       own.
   * - ``xinclude``
     - ``reject``
     - An ``xi:include`` is refused as unsupported, as XTCE doesn't say
       which of XInclude's features apply (`incomplete 5`_).
   * -
     - ``xml``
     - XInclude 1.0's ``parse="xml"`` of a local file, standing for a
       SpaceSystem; the rest of XInclude is refused (see `Including
       documents: XInclude`_). Source: the Element Description, 4.2.4
       and 4.2.5 (p. 4-3); the XTCE 1.3 schema, lines 151 and 172;
       XInclude 1.0.

Matching other implementations: --match-implementation
------------------------------------------------------

Yamcs and space_packet_parser depart from some clear statements of XTCE
and the Element Description, and documents written for them rely on it
(`Documents written for other implementations`_).
``--match-implementation DEPARTURE:IMPLEMENTATION[,...]`` copies such a
departure, as that implementation makes it. It may be given more than
once, and with several items; an implementation's departures are
listed, and so copied, one by one, as a document written for it may
rely on only some. Without it, tcs-xtce follows XTCE.

It is apart from ``--resolve-open``, which reads what XTCE leaves open:
a departure goes against what XTCE says. A tag given to both, as
``partial-byte-order`` may be (``--resolve-open
partial-byte-order:padded-bytes-reversed`` reads `undefined 3`_ as
space_packet_parser does, and ``--match-implementation
partial-byte-order:yamcs`` copies Yamcs's departure from XTCE for every
little-endian value; ``--resolve-open partial-byte-order:lsb-first-fill``
gives the departure's layout, but only where ``bitOrder`` allows it), is an
error, as is a departure given two implementations
that depart differently.

.. list-table:: The departures --match-implementation copies
   :header-rows: 1
   :widths: 20 16 64

   * - Departure
     - Implementation
     - What tcs-xtce does
   * - ``element-namespace``
     - ``yamcs``
     - Reads every element by its name alone, whatever namespace it is
       in. Without it, an element outside XTCE 1.3's namespace,
       ``http://www.omg.org/spec/XTCE/20250214``, is an error that names
       it, where it is, and the namespace it is in; for XTCE 1.1's or
       1.2's, it says that ``tcs-xtcee`` converts the document to XTCE
       1.3.
   * - ``bit-order``
     - ``yamcs``, ``spp``
     - Ignores ``bitOrder``, as both implementations do: a value is read
       as though it were most significant bit first. Yamcs reads a
       little-endian value least significant bit first within each byte
       all the same (its ``BitBuffer.getBitsLE``), as a C bit field on a
       little-endian machine, which ``partial-byte-order:yamcs`` copies.
   * - ``partial-byte-order``
     - ``yamcs``
     - Lays out a ``leastSignificantByteFirst`` value as a C bit field on
       a little-endian machine: its bit ``i`` is bit ``p + i`` of the
       packet, counted from the least significant end of each byte,
       ignoring ``bitOrder``. Values of at most 64 bits. Anything else
       is placed from a byte's most significant end, so such a value may
       share a byte only with others laid out so: a packet where it may
       share one with another field, padding, a gap or a fixed value is
       refused as unsupported, naming both, even though Yamcs may take
       it, as either's bits could overwrite the other's (a 12-bit
       ``0xABC`` and then a 4-bit ``5`` would be ``BC 05``, the ``A``
       lost). tcs-xtce never copies behaviour that silently loses data.
       Each run of such values must start and end on a byte boundary
       where it meets anything else. Bits no entry occupies, a gap or
       the end of a packet part way through a byte, are left alone
       under ``--resolve-open unused-bits:unchecked``; under
       ``unused-bits:must-be-zero`` a packet with both is refused, as
       the bits checked may be such a value's.
   * - ``utf-byte-order``
     - ``yamcs``
     - Reads and writes ``UTF-16`` and ``UTF-32`` as Java does: ``UTF-16``
       written big endian after a byte order mark, ``UTF-32`` big endian
       without one, and either read in the order a mark gives, or big
       endian without one.
   * -
     - ``spp``
     - Writes ``UTF-16`` and ``UTF-32`` without a byte order mark, in
       ``byteOrder``'s order, and reads them so.
   * - ``container-size``
     - ``yamcs``
     - Leaves a command container's ``SizeInBits`` out: the command is as
       long as its entries.
   * - ``system-parameters``
     - ``yamcs``
     - A verifier's or a significance's reference to a name under
       ``/yamcs/`` that the documents don't define is taken as one of
       Yamcs's own system parameters, such as ``/yamcs/cmd/arg/apid``
       (a command's argument, as Yamcs publishes it), and reported by
       its name alone, with no type, so its values aren't checked.
       Without it, the reference is unresolved, as XTCE defines only the
       documents' parameters.
   * - ``aggregate-array``
     - ``yamcs``
     - Lays out an aggregate's member of an array type, packed, with no
       alignment or padding, as Yamcs does, and as ``--resolve-open
       aggregate-array:allow`` does too. Without either, such a member is
       refused as unsupported, as ``MemberType``'s documentation says it
       is "not supported" (`contradictory 77`_).
   * - ``member-reference``
     - ``yamcs``
     - In a command, an ``ArgumentInstanceRef`` that gives the count of an
       array in an aggregate, naming a member of an aggregate around the
       array, is read as that member of each value of the aggregate, as
       Yamcs does since 5.11.9 (with ``aggregate-array:yamcs``, or
       ``--resolve-open aggregate-array:allow``, as only an array member
       has such a count): the aggregates are searched
       innermost first, and a member found is used even if an argument
       has the same name. A member given must match its array's length;
       one left out (``None``, or its ``has_`` flag false in C) is filled
       in from it, as Yamcs does. A count from the member's raw value
       (``useCalibratedValue="false"``), or of an array of more than one
       dimension, is refused, as Yamcs refuses it; so is one from a member
       after the array, which decoding can't know before it reads the
       array, though Yamcs, which only encodes, reads it (see
       `Limitations`_). In telemetry a reference is never a member, as in
       Yamcs. Without it, the reference names an argument, as XTCE says,
       and one naming a member but no argument of the command is refused,
       naming this option.
   * - ``verifier-inheritance``
     - ``yamcs``
     - Takes a verifier's stage, as Yamcs does, to be its ``name``, or
       its element's stage where it has no name, and keeps at most one
       verifier of each: going from the root of the meta-command's
       inheritance down, and through each meta-command's verifiers in
       the order given, a verifier is kept only if none of its stage was
       kept before. So a base's verifier takes the place of a derived
       meta-command's, and of several Complete verifiers with no names
       only the first is kept, as Yamcs's code does
       (``XtceStaxReader.readVerifier`` and
       ``CommandVerificationHandler.collectCmdVerifiers``, checked at
       Yamcs 5.14.2). Yamcs's documentation says otherwise, but its code
       does this. Yamcs's other parts of that step, verifiers that need
       command attributes and verifiers changed when the command is sent,
       are Yamcs's own and not copied. Without it, verifiers are combined
       as ``--resolve-open verifier-inheritance`` says
       (`reading-contradictory-66`_); the two can't both be given.
   * - ``json-initial``
     - ``yamcs``
     - In an array's or an aggregate's JSON ``initialValue``, reads a
       string that is a boolean type's ``oneStringValue`` or
       ``zeroStringValue``, exactly or else ignoring case, as that value;
       a number whose digits spell one of an enumeration's labels as that
       label; and an array given another number of elements than a fixed
       dimension has. Yamcs keeps such an array and refuses to send it;
       here it starts empty, so that encoding it before the program sets
       it fails (with ``BadSize`` in the generated code; the run-time
       codec's ``Store`` holds its elements unset). Checked in Yamcs's
       ``BooleanDataType.convertType``, ``EnumeratedDataType.convertType``,
       ``ArrayDataType.toArray`` and
       ``ArgumentTypeProcessor.checkAndGetArrayValue``, at Yamcs
       5.14.3-SNAPSHOT (commit 36b935a, December 2026). Yamcs's other
       leniencies there are not copied: it reads the JSON leniently (with
       Gson), takes a number written as a string, ignores an aggregate
       type's ``initialValue``, and takes a label it doesn't check.
       Without it, ``--resolve-open json-initial`` says what becomes of
       these forms (`reading-undefined-53`_); the two can't both be
       given.

The generated code's header names the departures copied. The run-time
codec takes the same values: in Rust, ``Resolutions::match_implementations``
on the ``Resolutions`` it is read with; in C,
``xtce_dyn_mission_read_match``; in C++, ``tcsxtce::Mission::make(docs,
resolve, dynamic, matched)``; in Python, ``Mission(docs,
match_implementation=[...])``.

Structure and behaviour: --allow-behaviour
------------------------------------------

An XTCE document says two things about a mission's data: its
*structure*, how the data is laid out in packets, and its *behaviour*,
what is done with the values once they are decoded. The names are
UML's, for the two halves of a model: what a thing is made of, and what
it does. A program that only lays out or takes apart packets, such as a
test tool or a recorder, needs the structure alone, and may be built
without the code that evaluates behaviour, by leaving out the
``behaviour`` Cargo feature of ``tcsxtce-parse``, and of ``tcs-xtce``
for the command line. It is on by default.

A build without it refuses a document that has behaviour, naming the
document, line and column of each element that holds it, unless
``--allow-behaviour`` allows its kind. These elements hold behaviour,
with the kind each is:

.. list-table::
   :header-rows: 1
   :widths: 25 75

   * - Kind
     - Elements
   * - ``alarms``
     - ``ContextAlarmList``, ``DefaultAlarm``,
       ``ParametersToSuspendAlarmsOnSet``
   * - ``algorithms``
     - ``AlgorithmSet``, and an algorithm written anywhere else:
       ``CustomAlgorithm``, ``DecodingAlgorithm``, ``EncodingAlgorithm``,
       ``FromBinaryTransformAlgorithm``, ``InputAlgorithm``,
       ``InvertAlgorithm``, ``MathAlgorithm``,
       ``ToBinaryTransformAlgorithm``
   * - ``calibrators``
     - ``ContextCalibratorList``, ``DefaultCalibrator``
   * - ``verifiers``
     - ``VerifierSet``

An element inside one of these, such as a ``ContextCalibrator``'s
``Calibrator``, is covered by the one around it. ``ValidityCondition``,
``Interlock``, ``TransmissionConstraint`` and significance aren't
refused, though an algorithm written in one is.

``--allow-behaviour`` takes a comma-separated list of kinds, or ``all``,
and may be given more than once; the kinds of every one given are
allowed. A build with the ``behaviour`` feature evaluates every kind,
whatever it says. The run-time codec takes the same choice, in Rust as
``Options::allow_behaviour``, which ``Allowed::parse`` reads from the
option's values.

A refusal names the setting that relaxes it in the terms of the caller:
the command line's option, such as ``--allow-behaviour alarms``; in
Rust, the library's setting, such as ``Options::allow_behaviour =
Allowed::parse(["alarms"])``; in C, the argument, such as the
``resolve`` argument's ``"xinclude:xml"``; in Python, ``Mission``'s
argument, such as ``resolve_open=["xinclude:xml"]``. The same holds for
``--resolve-open``, ``--match-implementation`` and ``--leap-seconds``.
A Rust program also gets the setting as a value, without reading the
text: each ``Issue``'s ``settings()`` gives a ``Setting`` (such as
``Setting::AllowBehaviour``, with its kind) and whether it relaxes the
refusal or is the reading that led to it; ``Issue::render``, and each
error's ``render``, give the text in any front end's terms. In Python,
each ``Issue`` has ``settings``, a list of tuples. A message about a
packet decoded or encoded while a program runs names settings in the
Rust library's terms, whichever front end reads it.

Documents written for other implementations
-------------------------------------------

Yamcs and space_packet_parser read some of XTCE otherwise than XTCE and
the Element Description say, and documents written for them rely on it.
`Issues with other XTCE implementations
<xtce-implementation-issues.html>`__ lists each departure, and the XTCE
statement or issue it bears on.
Where XTCE leaves a point open, tcs-xtce can take Yamcs's reading of it::

   --resolve-open=alarm-bounds:bound-normal,base-type-merge:replace-or-merge
   --resolve-open=utf-byte-order:always-big-endian,command-container-base:extend
   --resolve-open=fixed-value-short:reject,negative-size:rest-of-packet
   --resolve-open=calibrated-rounding:half-up,path-scope:upward

and space_packet_parser's with
``partial-byte-order:padded-bytes-reversed,charset-byte-order:attribute-wins``.
Where either departs from a clear statement of XTCE, as both do in ignoring
``bitOrder``, tcs-xtce copies it only with ``--match-implementation``:
for Yamcs, every departure it copies::

   --match-implementation=element-namespace:yamcs,bit-order:yamcs
   --match-implementation=partial-byte-order:yamcs,utf-byte-order:yamcs
   --match-implementation=container-size:yamcs

and for space_packet_parser,
``bit-order:spp,utf-byte-order:spp``. Nor does
it copy what that page lists as their errors, or refuse what they
refuse that tcs-xtce supports, such as integers of more than 64 bits,
``BCD``, byte order lists and strings off a byte boundary. XTCE Tools
(xtcetools) and OpenC3 COSMOS also read XTCE; tcs-xtce hasn't been
compared with them.

The tables below give, for each departure that page lists, how tcs-xtce
reads a document written for that tool. Each departure is named as the
page names it.

.. list-table:: How tcs-xtce reads Yamcs's departures
   :header-rows: 1
   :widths: 35 65

   * - Departure (`Yamcs <xtce-implementation-issues.html#yamcs>`__)
     - What tcs-xtce does
   * - Elements are matched by their names alone
     - Requires XTCE 1.3's namespace; copies this with
       ``--match-implementation element-namespace:yamcs``.
   * - ``bitOrder`` is never read
     - Follows the Element Description; copies this with
       ``--match-implementation bit-order:yamcs``.
   * - ``byteOrder`` only on integers and floats, and no byte order list
     - Reads byte order lists.
   * - Little-endian fields laid out as C bit fields
     - Copies this with ``--match-implementation partial-byte-order:yamcs``.
   * - Fields of both byte orders in one byte overwrite each other
     - Doesn't copy this. Under ``--match-implementation
       partial-byte-order:yamcs``, refuses a packet where they may
       share a byte.
   * - Strings and binary on byte boundaries; a size tag's byte order
     - Places strings and binary anywhere, and doesn't copy the size
       tag's order. Yamcs reads binary data of a fixed ``SizeInBits``
       that isn't whole bytes as its ``SizeInBits``/8 whole bytes alone,
       rounded down; tcs-xtce doesn't copy that, as it loses the value's
       last bits. ``--resolve-open binary-span:whole-bytes`` or
       ``binary-span:exact-bits`` are the readings to use for such data
       (`reading-incomplete-6`_).
   * - Character sets and byte order marks
     - Takes Yamcs's reading of the open point, which of the mark and
       ``byteOrder`` wins (`contradictory 1`_), with ``--resolve-open
       utf-byte-order:always-big-endian``, which writes ``UTF-32`` big endian
       too, with its mark. Always writes the mark and refuses a string
       without one, and refuses a character set the schema doesn't list.
       Copies Java's marks with ``--match-implementation
       utf-byte-order:yamcs``.
   * - A container's ``BinaryEncoding``
     - Pads the command to its container's ``SizeInBits``; copies this
       with ``--match-implementation container-size:yamcs``.
   * - ``FixedValueEntry``
     - Takes Yamcs's refusal of a value with fewer bits than its size, a
       reading of `ambiguous 3`_, with ``--resolve-open
       fixed-value-short:reject``.
   * - Sizes and formats
     - Supports integers of more than 64 bits, ``BCD`` and
       ``packedBCD``, and doesn't copy the 48-bit MIL-STD-1750A read.
   * - ``RelativeTimeParameterType`` is skipped
     - Supports relative times.
   * - Booleans held as strings
     - Refuses any string but the two the schema gives (`its reading
       <#reading-undefined-13>`__ of `undefined 13`_).
   * - Rounding to an integer
     - Does the same by default (`undefined 14`_).
   * - The size of a string
     - Reads it the same way: the size tag and terminator are inside
       ``maxSizeInBits`` (`undefined 12`_).
   * - Inheriting through ``baseType``
     - Takes Yamcs's reading, the schema's side of `contradictory 9`_,
       with ``--resolve-open base-type-merge:replace-or-merge``.
   * - Instance 0
     - Neither of the ``instance-zero`` resolutions copies both of
       Yamcs's readings (`contradictory 28`_).
   * - Relative paths searched upward
     - Takes Yamcs's reading of `undefined 91`_ with ``--resolve-open
       path-scope:upward``.
   * - A meta-command always extends its base's container
     - Takes Yamcs's reading of the first of the points of
       `contradictory 25`_, a ``CommandContainer`` without a
       ``BaseContainer`` extending its base's, with ``--resolve-open
       command-container-base:extend``.
   * - Alarm range bounds and ``rangeForm``
     - Takes Yamcs's reading of the bounds (`ambiguous 13`_) with
       ``--resolve-open alarm-bounds:bound-normal``.
   * - Extensions
     - `Extensions to XTCE in other implementations
       <xtce-extensions.html#yamcs>`__ says what tcs-xtce does with
       each.

.. list-table:: How tcs-xtce reads space_packet_parser's departures
   :header-rows: 1
   :widths: 35 65

   * - Departure (`space_packet_parser
       <xtce-implementation-issues.html#space-packet-parser>`__)
     - What tcs-xtce does
   * - ``bitOrder`` is ignored
     - Follows the Element Description; copies this with
       ``--match-implementation bit-order:spp``.
   * - Little-endian values reversed as bit strings
     - Takes this reading of `undefined 3`_ with ``--resolve-open
       partial-byte-order:padded-bytes-reversed``, for most significant bit
       first values, since space_packet_parser ignores ``bitOrder``, or for
       every value with ``--match-implementation bit-order:spp`` too. With them
       and ``--resolve-open charset-byte-order:attribute-wins``
       (`contradictory 1`_), tcs-xtce gives the values
       space_packet_parser gave for every packet of ``tests/interop``.
   * - No byte order mark
     - Copies this with ``--match-implementation utf-byte-order:spp``.

``make samples-check`` reads the public documents that page lists, and
``tests/external/expected.txt`` records what tcs-xtce makes of each, with
Yamcs's readings above, ``--match-implementation
verifier-inheritance:yamcs``, which copies Yamcs's code, and, for the
other issues, ``all:tcsxtce-0``.

.. list-table:: What tcs-xtce makes of the public documents' departures
   :header-rows: 1
   :widths: 35 65

   * - Departure (`Public documents
       <xtce-implementation-issues.html#public-documents>`__)
     - What tcs-xtce does
   * - Binary data of size ``-1``
     - Refuses the packets that use it as unsupported, unless
       ``--resolve-open negative-size:rest-of-packet``, which reads it as Yamcs
       does but for ``Yamcs:EmbeddedTc``.
   * - ``yamcs/strings-cmd.xml``
     - Refuses both commands as unsupported.
   * - ``yamcs-examples/pus20.xml``
     - Doesn't compile the document alone, and
       ``tests/external/missions.txt`` leaves it out of the PUS mission,
       which it would otherwise leave uncompiled.
   * - ``yamcs-examples/packet-viewer.xml``, ``yamcs-quickstart/xtce.xml``
     - Compiles neither document.
   * - ``yamcs-cfs/CFE_EVS.xml``
     - Compiles neither the document nor the ``cfs-evs`` mission of
       ``missions.txt``.

How the implementations compare
-------------------------------

A test document with every byte and bit order, at sizes of 1 to 32 bits
starting on and off byte boundaries, decoded with all three, gives for
the values tcs-xtce accepts:

* big endian, most significant bit first: the same values from all
  three;
* little endian, most significant bit first: the same values from
  tcs-xtce and space_packet_parser; Yamcs agrees only for whole bytes on
  a byte boundary;
* ``leastSignificantBitFirst``: tcs-xtce alone follows the Element
  Description, since the others ignore ``bitOrder``.

The documents, packets and the values each implementation gave are in
``tests/interop``, and ``tests/interop/tools`` has the programs that ran
Yamcs and space_packet_parser on them. With ``--resolve-open
partial-byte-order:padded-bytes-reversed``, tcs-xtce gives the values
space_packet_parser gave for every most significant bit first packet, and for
every packet with ``--match-implementation bit-order:spp`` too; with Yamcs's
departures copied, as above, it gives the values Yamcs gave for every packet.


The XML binding
===============

Documents
---------

A ``Document`` holds a root ``SpaceSystemType`` together with an input
buffer and an output buffer.

Rust (``tcsxtce_parse::Document``):

.. list-table:: Rust's Document
   :widths: auto

   * - ``root: SpaceSystemType``
     - The document's data (public field)
   * - ``indent: bool``
     - Pretty-print output (default ``true``)
   * - ``Document::new(root)``
     - Wrap ``root``; both buffers get ``DEFAULT_CAPACITY``
   * - ``Document::with_capacity(root, input, output)``
     - Wrap ``root`` with explicit buffer sizes
   * - ``Document::from_bytes(&[u8]) -> Result<Document>``
     - Parse a document
   * - ``load(&mut self, &[u8]) -> Result<()>``
     - Replace ``root`` by parsing, reusing the input buffer
   * - ``read_from(&mut self, impl Read) -> Result<()>``
     - Same, reading from a stream
   * - ``serialize(&mut self) -> Result<&[u8]>``
     - Write ``root`` into the output buffer; the slice is valid until the document changes
   * - ``write_to(&mut self, impl Write) -> Result<()>``
     - Serialize and write to a stream
   * - ``input()``, ``output() -> &Buffer``
     - The managed buffers

``tcsxtce_parse::to_xml(&value, tag, &mut buf, indent)`` and
``tcsxtce_parse::from_xml::<T>(bytes, tag)`` read and write any generated
type as a stand-alone element.

Errors are ``tcsxtce_parse::Error { message, line, column }``. ``line`` is 1-based,
or 0 when the error is not tied to a position in the input.

Reading with callbacks
~~~~~~~~~~~~~~~~~~~~~~

In Rust the reader is driven by a handler, so a program can build whatever
structure it wants from a document instead of the binding's structs.
``tcsxtce_parse::handler::parse(bytes, &mut h)`` reads a document, checks it
against the schema, and calls the handler ``h`` once for each element it
reads, bottom-up: it reads an element's attributes and children, calling
the handler for each child first, then calls the handler for the element.

.. list-table:: Rust's Handler and parse
   :widths: auto

   * - ``trait Handler``
     - One associated type and one callback for each element type a
       document can hold: ``type ParameterType;`` and ``fn
       parameter_type(&mut self, parts: ParameterTypeParts<Self>) ->
       Result<Self::ParameterType>``, and so on. The associated type is
       what the handler makes of such an element; the callback makes it.
   * - ``ParameterTypeParts<H>``, …
     - What a callback gets: the element's attributes as values, its
       text, and what the handler made of each child element (a choice
       among children is a ``…ChoiceParts<H>`` enum). Parts of elements
       with no complex children aren't generic.
   * - ``Tree``
     - The handler that makes the binding's structs. ``Document`` and
       ``from_xml`` read with it, so ``parse(bytes, &mut Tree)`` gives
       the same ``SpaceSystemType`` as ``Document::from_bytes``.
   * - ``trait Observer``, ``Observing(observer)``
     - Callbacks that see each element as ``Tree`` makes it, each doing
       nothing unless overridden. ``Observing`` is the handler that
       builds the tree and calls them; an observer's error stops reading.
   * - ``tree_parameter_type(parts)``, …, ``trait TreeTypes``
     - The conversions ``Tree`` and ``Observing`` share, from parts to the
       binding's structs, for any handler whose types are those structs.

A handler gives a type for every element type, since Rust has no defaults
for associated types; the generated ``Tree`` implementation is a template
to start from, and an element type a handler has no use for can be ``()``.
An error a callback returns stops reading, and ``parse`` returns it.

Two examples read a document both ways and write it back as XML, in
Rust, C, C++ and Python: `echo-callbacks
<../examples/echo-callbacks/index.html>`__ from the reader's callbacks,
and `echo-tree <../examples/echo-tree/index.html>`__ by walking the tree
it makes. Each checks that what it writes matches the document, so they
test the callbacks and the tree too.

Python reads with an ``Observer``, through ``tcsxtce_parse.handler``:

.. list-table:: Python's parse functions
   :widths: auto

   * - ``parse(data, handler)``, ``parse_file(path, handler)``
     - Read a document, given as ``str`` or bytes-like UTF-8 or UTF-16,
       or the one
       in a file, calling the handler's methods, and give its root
       ``SpaceSystemType``, as ``Document`` reads it
   * - ``METHODS``
     - The names of the methods a handler may have, one for each element
       type, as ``Observer`` names its callbacks: ``parameter_type``,
       ``space_system_type`` and so on

A handler is any object. Its method for an element type is called with
each element of the type as it is made, children before their parents,
as an object of the class the tree uses; a method it lacks is a type it
ignores, and what a method returns is ignored. An exception a method
raises stops reading and is raised from ``parse``. The callbacks, like
the reader, are the Rust: the binding generator writes the glue that
calls a Python method for each of the Rust ``Observer``'s callbacks.

.. code-block:: python

   from tcsxtce_parse.handler import parse_file

   class Parameters:
       def parameter_type(self, p):
           print(p.name, p.parameter_type_ref)

   root = parse_file("sat.xtce", Parameters())

C and C++ (``#include <tcsxtce.h>``, link with ``libtcsxtce-parse``):
a document is read into a tree of C structs, generated from the schema
(see `Generated data structures`_), which the library owns and frees, or
by typed callbacks. Both read with the Rust reader, so errors are Rust's.

.. list-table:: The C reading functions
   :widths: auto

   * - ``xtce_space_system_type* xtce_read(xml, len, obs, ctx, &err)``
     - Read a document into a tree; NULL on failure. ``obs``, an
       ``xtce_observer*`` or NULL, is called with each element as it is
       made, with ``ctx``
   * - ``xtce_space_system_type* xtce_read_file(path, obs, ctx, &err)``
     - Same, from a file
   * - ``int xtce_observe(xml, len, obs, ctx, &err)``
     - Read by callbacks alone; ``XTCE_PARSE_OK``, the status a callback
       stopped reading with, or ``XTCE_PARSE_FAILED``
   * - ``void xtce_tree_free(tree)``
     - Free a tree the library made, and every struct and string in it
   * - ``xtce_xml* xtce_write(tree, indent, &err)``
     - Write a tree, the library's or the program's own, as XML:
       ``x->bytes``, ``x->len``; NULL on failure
   * - ``void xtce_xml_free(xml)``
     - Free what ``xtce_write`` wrote
   * - ``int xtce_tree_equal(a, b, &err)``
     - 1 if two trees hold the same document, 0 if not
   * - ``char* xtce_string_new(s)``, ``void xtce_string_free(s)``
     - A string of the library's, for a tree it frees to hold
   * - ``xtce_schema_version()``, ``xtce_namespace()``,
       ``xtce_root_element()``
     - Schema information

A function that fails fills in the ``xtce_parse_error`` it was given, if
not NULL: ``message``, ``line`` and ``column``, as in Rust.

A tree the library makes is the library's: what a program puts in it must
be the library's too, a string from ``xtce_string_new`` or a part of a
tree it frees no longer. A tree a program makes in its own memory, such as
a zeroed ``xtce_space_system_type`` with ``name`` set, may be written and
compared, but not freed by the library.

The typed callbacks are a struct, ``xtce_observer``, of one function
pointer for each element type a document can hold, named for the type:

.. code-block:: c

   static int on_parameter(void* ctx, const xtce_parameter_type* p) {
           printf("%s\n", p->name);
           return 0;          /* or a positive status, which stops reading */
   }

   xtce_observer obs = {0};
   obs.parameter_type = on_parameter;
   xtce_observe(xml, len, &obs, NULL, &err);

Each callback not NULL is called with each element of its type as the
element is made, children before their parents, as Rust's ``Observer``
is; it may read the element but not keep it.

Threads: any number of threads may read documents at once; a callback is
called on the thread that reads. A tree is plain data, which any number
of threads may read, write as XML or compare at once while none changes
or frees it.

C++23 uses the same functions through the same header, in namespace
``tcsxtce``; each call that can fail gives a ``std::expected`` whose
error is a ``tcsxtce::Error``, with ``message()``, ``line()`` and
``column()`` (``status()`` is ``XTCE_DYN_STATUS_READ``):

.. list-table:: The C++ reading classes
   :widths: auto

   * - ``tcsxtce::Tree``
     - A tree the library made, which frees it; ``*t`` and ``t->`` give
       its root ``xtce_space_system_type``
   * - ``Tree::read(std::string_view, obs = nullptr, ctx = nullptr)``,
       ``Tree::read_file(path, ...)``
     - Read a document into a ``Tree``
   * - ``tcsxtce::write(const xtce_space_system_type&, indent = true)``
     - Write a tree as XML, a ``std::string``

Python (``tcsxtce_parse.Document``):

.. list-table:: Python's Document
   :widths: auto

   * - ``Document(root=None, *, input_capacity=..., output_capacity=..., indent=True)``
     - Wrap ``root`` (an empty ``SpaceSystemType`` by default) and preallocate both buffers
   * - ``root``, ``indent``
     - Attributes
   * - ``Document.from_bytes(data)``, ``Document.from_file(path)``
     - Parse a document
   * - ``load(data)``, ``read_from(stream)``
     - Replace ``root`` by parsing
   * - ``serialize() -> memoryview``
     - View of a copy of the output buffer; use it in a ``with`` block
   * - ``to_bytes() -> bytes``, ``write_to(stream)``
     - Serialize to a copy or a stream
   * - ``input``, ``output``
     - The managed buffers (properties)
   * - ``close()``, ``with Document(...) as doc:``
     - Release the buffers early

``tcsxtce_parse.to_xml`` and ``tcsxtce_parse.from_xml`` work like their
Rust counterparts. Errors are raised as ``tcsxtce.XtceError`` (a
``ValueError``), which ``tcsxtce_parse`` gives too, with ``message`` and
``line`` attributes.

Generated data structures
-------------------------

Every complex type in ``SpaceSystem.xsd`` becomes a record. Type names
match the schema (``SpaceSystemType``, ``IntegerParameterType``, ...).
Field names are the snake_case form of the XML names. Inherited content
(``complexContent`` extensions) is copied into the derived record.

.. list-table:: XSD types in each language
   :header-rows: 1
   :widths: auto

   * - XSD
     - Rust
     - C and C++
     - Python
   * - complex type
     - ``struct``
     - ``struct``, ``xtce_`` and the type's name in snake case
     - ``@dataclass``
   * - ``<choice>``
     - ``enum``
     - ``struct`` of a ``kind`` and a pointer for each alternative
     - dataclass with ``name`` and ``value``
   * - enumeration
     - ``enum``
     - ``int32_t`` typedef and ``XTCE_<TYPE>_<VALUE>`` constants
     - ``str`` ``Enum``
   * - optional element or attribute
     - ``Option<T>``
     - ``T*``, NULL when absent
     - ``Optional[T]``
   * - repeated element
     - ``Vec<T>``
     - ``T*`` and ``size_t <name>_len``
     - ``list[T]``
   * - recursive field
     - ``Box<T>``
     - ``T*``
     - plain reference
   * - string, dates, durations, hexBinary, unions
     - ``String``
     - ``char*``, NUL-terminated UTF-8
     - ``str``
   * - boolean
     - ``bool``
     - ``bool``
     - ``bool``
   * - long, integer / int / unsignedShort
     - ``i64`` / ``i32`` / ``u16``
     - ``int64_t`` / ``int32_t`` / ``uint16_t``
     - ``int``
   * - double
     - ``f64``
     - ``double``
     - ``float``

Choices:

* **Rust**: an ``enum`` with one variant per alternative, for example
  ``EntryListChoice::ParameterRefEntry(ParameterRefEntryType)``.
* **C and C++**: a struct whose ``kind`` is a constant naming the
  alternative it holds, such as ``XTCE_ENTRY_LIST_CHOICE_PARAMETER_REF_ENTRY``,
  and a pointer for each alternative, all NULL but that one's.
* **Python**: a dataclass with ``name`` (the element name) and ``value``,
  plus class-method constructors such as
  ``EntryListChoice.parameter_ref_entry(v)``.

Every record and choice has a default value that is schema-valid where
the schema allows (in C, a zeroed struct is a start, but a required
string or choice must still be set). Every language compares trees
(``xtce_tree_equal`` in C). Each record reads and writes itself as XML
(``XmlElement`` in Rust, ``to_xml``/``from_xml`` in Python); C reads and
writes whole documents. Usually you don't call these directly.

Example (Rust):

.. code-block:: rust

   use tcsxtce_parse::{Document, SpaceSystemType};

   let mut doc = Document::from_bytes(&std::fs::read("sat.xtce")?)?;
   println!("{}", doc.root.name);
   doc.root.short_description = Some("updated".into());
   let bytes: &[u8] = doc.serialize()?;   // view of the managed buffer

Behaviour
---------

* The binding follows XTCE 1.3 strictly. Documents written for older
  versions are rejected wherever the schema changed, and errors give the
  line number.
* Elements are matched by local name; the namespace URI is not checked.
  The parser checks it: an element outside XTCE 1.3's namespace is an
  error unless ``--match-implementation element-namespace:yamcs``
  (`Matching other implementations: --match-implementation`_).
* Pattern, range and ``xs:key`` constraints are not checked. Use
  ``xmllint`` with ``references/catalog.xml`` for full validation. (The
  parser checks the ``xs:key`` constraints: see Name
  references under `Supported XTCE`_.)
* Schema defaults are not filled in, so documents round-trip as written.
* Comments, processing instructions and attributes in other namespaces
  (such as ``xsi:schemaLocation``) are not preserved.
* Doubles are written in their shortest round-trip form (Python ``repr``
  style), identically in every language.


Managed buffers
---------------

Every buffer the libraries serialize into, or parse from, is a managed
buffer:

* It is preallocated when it is created. The default is 64 KiB for
  documents; packet codecs use the size of the largest packet.
* Clearing a buffer resets its length but keeps its allocation, so later
  operations reuse the same memory.
* A buffer grows only when its contents exceed the current allocation.
* It is owned by a ``Document`` or ``Codec`` and is freed with that
  object.

Rust: ``tcsxtce_parse::Buffer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. list-table:: Rust's Buffer
   :widths: auto

   * - ``Buffer::new()``
     - Preallocate ``DEFAULT_CAPACITY`` (65536) bytes
   * - ``Buffer::with_capacity(n)``
     - Preallocate ``n`` bytes
   * - ``clear()``
     - Empty the buffer, keep the allocation
   * - ``reserve(n)``
     - Ensure room for ``n`` more bytes
   * - ``load(&[u8])``
     - Replace the contents
   * - ``load_from(impl Read) -> io::Result<usize>``
     - Replace the contents with a reader's data
   * - ``resize(n)``
     - Set the length, zero filling new bytes
   * - ``push(u8)``, ``extend_from_slice``, ``push_str``
     - Append
   * - ``as_bytes() -> &[u8]``
     - View the contents
   * - ``as_mut_bytes() -> &mut [u8]``
     - Mutable view of the contents
   * - ``len()``, ``is_empty()``, ``capacity()``
     - Sizes

Python: ``tcsxtce_parse.ManagedBuffer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. list-table:: Python's ManagedBuffer
   :widths: auto

   * - ``ManagedBuffer(capacity=DEFAULT_CAPACITY)``
     - Preallocate the Rust runtime's ``Buffer``, which it holds
   * - ``clear()``, ``reserve(n)``
     - As in Rust
   * - ``load(data)``, ``write(data)``
     - Replace or append the contents
   * - ``load_from(stream)``
     - Replace the contents; fills the existing allocation before growing it
   * - ``resize(n)``
     - Set the length, zero filling new bytes
   * - ``view() -> memoryview``
     - View of a copy of the contents, which later changes to the buffer
       leave as it is
   * - ``getvalue() -> bytes``
     - Copy of the contents
   * - ``len(buf)``, ``buf.capacity``
     - Sizes


Building and testing
====================

Building tcs-xtce yourself is for working on it, and for systems the
packages don't install on. To use it, `Installing`_ is quicker.

Requirements
------------

* git, make, ``pkg-config`` and binutils (``strip``, ``ar``);
* ``curl`` and ``xmllint``;
* Python 3.11+, with pip and venv (the Python packages themselves run on
  3.10); setuptools 77 or later, maturin 1.9 or later and twine for
  ``make python-dist``, ``make wheel`` and installing and packaging, which
  build the Python without pip's isolated environment -- where the
  system's are older, ``python3 -m venv --system-site-packages ~/tcs-venv``,
  ``~/tcs-venv/bin/pip install 'setuptools>=77' 'maturin>=1.9' twine``, and
  ``PYTHON=~/tcs-venv/bin/python3`` on each make line;
* a Rust toolchain with ``rustfmt``: the newest stable, which
  ``rust-toolchain.toml`` asks rustup for and ``make test`` holds it to,
  through tcs-helpers' ``rust-current`` -- run ``rustup update stable`` where
  it says a newer one is out. The editor needs 1.92 or later, which
  ``make install-tools`` checks;
* a C11 compiler, a C++23 compiler with ``<expected>`` (GCC 12 or later),
  and fontconfig's headers;
* clang, only for the examples' link-time optimized builds, which
  ``make examples`` makes beside the others where clang is installed, and
  ``make size-report``, which compares their sizes; any clang no newer than the
  LLVM of rustc (``rustc -vV``), since rustc's own linker joins the two;
* ``rst2html`` (python3-docutils) and ``pandoc`` for the pages ``make test``
  checks, the ``docutils`` Python module (in the same package, or
  ``pip install docutils``) for ``make xref-check``, and Doxygen, with Graphviz's ``dot`` for its graphs, for the C
  and C++ program documentation, which ``make test`` makes to check that
  no documentation tool warns;
* a checkout of `tcs-helpers <https://github.com/vomlehn/tcs-helpers>`__,
  0.15.0 or later, beside this one: ``make test``'s page and name checks,
  installing and packaging all use it;
* the network, the first time: crates.io for every cargo build, omg.org
  for the references and the schemas the editor's tests use, and GitHub
  for the public documents ``make samples-check`` reads;
* podman, only for ``make python-versions`` and ``make portable-packages``,
  and gh, only for ``make publish-release``.

``make install-tools`` installs all but the checkout, podman and gh with
apt-get or dnf, and says what it cannot install; ``DRY_RUN=1`` shows the
commands and runs none, and ``PACKAGING=0`` leaves out the packaging
tools. It is ``bin/install-tools``, which a container can run as root too,
and which says only what tcs-xtce needs: how that is installed is the same
for every TCS project, and is tcs-helpers', so clone tcs-helpers first.
tcs-xtce needs nothing of TCSpecial's, and is used with it or on its own.

tcs-helpers holds the packaging scripts and make rules the TCS projects
share. It is used where it is, never installed; ``TCS_HELPERS=<path>``
names a checkout somewhere else, and ``make tcs-helpers`` checks that it
is there and new enough, which the targets that use it do first.

Building
--------

1. Clone tcs-xtce, and tcs-helpers beside it:

   .. code-block:: sh

      git clone https://github.com/vomlehn/tcs-xtce.git
      git clone https://github.com/vomlehn/tcs-helpers.git
      cd tcs-xtce

2. Install what the build needs, or see what that would run first with
   ``DRY_RUN=1``:

   .. code-block:: sh

      make install-tools

3. Build and test everything:

   .. code-block:: sh

      make

   This fetches the XTCE schemas and specifications into
   ``references/`` the first time, generates the bindings, which git
   doesn't keep, builds every language and runs every test. It ends
   without an error when all is well; the first time takes a while.

``make help`` lists every target. The ones used most:

.. code-block:: sh

   make rust | cpp | python   # build one language's libraries
   make editor                # build tcs-xtcee, the XTCE editor
   make test                  # every test and check
   make examples              # build and run the examples
   make samples-check         # check against public XTCE documents
   make fmt                   # format the Rust and Python code
   make html                  # remake the HTML pages of the documents
   make doc-check             # fail where rustdoc, Doxygen or pydoc warns
   make xref-check            # fail on a broken or one-way document link
   make clean                 # remove what was built

If the build stops, `Building tcs-xtce from source
<troubleshooting.html#building-tcs-xtce-from-source>`__ in Troubleshooting
lists the commonest reasons.

``references/Makefile`` reads the OMG specification page
(https://www.omg.org/spec/XTCE/) to find the latest version instead of
using a fixed one. At the time of writing that is XTCE 1.3, schema
namespace ``http://www.omg.org/spec/XTCE/20250214``.

All Rust code must follow standard ``rustfmt`` formatting. Generated Rust
is passed through ``rustfmt``. ``make rust`` runs ``cargo fmt --check``.

Installing what you built
-------------------------

``make install`` builds both packages, described under `From the
packages`_, as you, and then installs the one this system takes with its own installer: the
.deb with ``apt-get`` on Debian and Ubuntu, the RPM with ``dnf``, or
``yum`` where there is no dnf, on Fedora and Red Hat's, and with
``zypper`` on SUSE's, each of which installs what the package depends
on too. Only the installer runs as root, under ``sudo``, which asks for
your password then; ``SUDO=<command>`` names another, and nothing is
used when make runs as root. ``make uninstall`` removes the package with
the same installer:

.. code-block:: sh

   make install                # build the packages, install this system's
   make install DRY_RUN=1      # show what install would do; change nothing
   make uninstall              # remove the package
   make uninstall DRY_RUN=1    # show what uninstall would do

``DRY_RUN=1`` runs the installer's own mode for showing what it would
do -- ``apt-get -s``, ``dnf --assumeno``, ``zypper --dry-run`` -- without
sudo, so that nothing is installed or removed. Which system this is
comes from the ``ID`` and ``ID_LIKE`` of ``/etc/os-release``, not from
which tools are present, since a Debian system may have ``rpm`` too. On
a system it does not know, ``make install`` stops and says so; there,
or to install the other kind, ``PACKAGE_FORMAT=deb`` or
``PACKAGE_FORMAT=rpm`` chooses the kind and ``INSTALLER=<command>`` the
installer, one of ``apt-get``, ``apt``, ``dpkg``, ``dnf``, ``yum``,
``zypper`` and ``rpm``. If the kind the system takes was not built,
because ``dpkg-deb`` or ``rpmbuild`` is missing, it stops, saying which
to install.

``make install-files`` copies the same files into place from the source
tree, without a package, for development: under ``PREFIX``
(``/opt/tcs`` unless given) and ``DESTDIR``, but nothing outside ``PREFIX`` unless ``HOOKS=1`` is given too, which
needs ``PREFIX=/opt/tcs``. ``make uninstall-files``, with the same
variables, removes them. ``make install`` takes neither ``PREFIX`` nor
``DESTDIR``, and stops if given one. The Python packages ``tcsxtce`` and
``tcsxtce_parse`` are installed from their wheels, which ``make wheel``
builds into ``build/wheel`` with maturin, their Rust extension modules
included, so that installing compiles no Rust; as root, as under ``sudo
make install-files``, the wheels are taken as built, and ``make wheel``, as
yourself, comes first. The Rust crates, ``tcs-xtce`` and
``tcsccsds``, come from crates.io and are not installed.

Packages
--------

``make deb`` and ``make rpm`` build the two packages that `From the
packages`_ describes, version ``<version>-1``, into
``build/packages/``. ``make packages`` builds both kinds, the RPMs only
where ``rpmbuild`` is installed and the .debs only where ``dpkg-deb`` is. Each is made from the
tree ``make stage`` installs it into, ``build/stage/<package>/``.
``make portable-packages`` builds them on Ubuntu 22.04, in a container,
so that they install on systems as old as that, as a release's are.

``install-files``, stage and so the packages strip the libraries:
each ``.so`` with ``strip --strip-unneeded``, of all only a debugger needs,
and each ``.a`` with ``strip --strip-debug``, of its debugging
information, keeping the symbols a link needs. The stage is stripped, so
the .deb and the .rpm hold the same files, and ``rpmbuild`` is kept from stripping
again. ``STRIP=0``, as in ``make packages STRIP=0``, keeps everything as
built. The .deb's version is ``<version>-1`` and the RPM's release 1;
``DEB_REVISION`` gives another revision, to both.

The .deb also carries what Debian expects of every package, outside
``/opt/tcs`` as the hooks are: ``/usr/share/doc/tcs-xtce/copyright``, in
Debian's machine-readable format, and ``changelog.Debian.gz``, both made as
the package is built, from ``LICENSE-MIT`` and the version; lintian's
overrides, in ``/usr/share/lintian/overrides/tcs-xtce``; and a trigger that
has dpkg run ``ldconfig`` once the library is installed or removed. The RPM
says the same in its own ``License``, ``%changelog``, ``%post`` and
``%postun``. An example that is a script, starting with ``#!``, is
installed executable.

``make lint-packages`` checks the packages ``make packages`` built with
lintian and rpmlint, and the shell scripts they run or install with
shellcheck: the hook and ``tcs-xtce-links`` as the stage has them, the
.deb's ``prerm`` and the packaging scripts. It skips, in a line, any of the
three that is not installed, and fails on any finding that is not
overridden. What is overridden is intended, and says why: for lintian in
``packaging/deb/tcs-xtce/lintian-overrides``, which the .deb carries, and
for rpmlint in ``packaging/rpm/rpmlint.toml``, which is not shipped.

The Python distribution ``tcsxtce-parse``, which reads XTCE, depends on
``tcsxtce``, the packet runtime generated Python imports. Build them from
the repository and install the wheels:

.. code-block:: sh

   make python-dist
   pip install --find-links dist dist/tcsxtce_parse-*.whl

``make python-dist`` writes the wheels and sdists to ``dist/``. It
generates ``python/tcsxtce_parse/generated.py`` first, which is not in
git, and then installs the wheels in a fresh virtual environment and
checks that ``tcsxtce-parse`` installs no commands and cannot be run as a
module, that it reads the demo mission, into a tree and with typed
callbacks, and writes it back unchanged, and that the Python
the parser generates for the demo mission decodes a packet with the
installed runtime. It downloads nothing. The packages need nothing but
Python 3.10 or later.

Testing
-------

``make test`` runs:

* the unit tests of every language (``cargo test``, ``cpp/tests``,
  ``python -m unittest``); in C and C++, ``make test-cpp`` runs
  ``libtcsxtce-parse``'s tests, of the tree (``c_api_test.c``,
  ``roundtrip_test.cpp``), the typed callbacks (``observe_test.c``, built
  as C and as C++) and the run-time codec (``dyn_test.c``,
  ``dyn_test.cpp``), and the packet runtime's;
* ``make tcsxtce-h-check``: ``tcsxtce.h`` declares exactly what
  ``libtcsxtce-parse``, and so ``libtcsxtce``, defines, as safer_ffi
  declares it;
* the parser's tests (``rust/tcsxtce-parse/tests`` and ``rust/tests``),
  which compile small XTCE documents and check the model and the size
  report, including that malformed documents are reported as unsupported
  rather than crashing the parser;
* ``tests/cross_check.sh``: 21 generated XML documents that together use
  every element and every choice alternative of the schema. Each must
  validate with ``xmllint``. Each must round-trip through Rust, the C
  tree (``cpp/tests/xtce_roundtrip.cpp``) and Python, with byte-identical
  output that also validates.
* ``tests/packet_check.sh``, which checks that:

  * the demo mission validates;
  * every language turns the hand-built packets in
    ``tests/mission/vectors.txt`` into exactly
    ``tests/mission/vectors.expected``: their text, re-encodings, alarm
    levels, validity and algorithm outputs;
  * 3000 random packets give byte-identical results in Rust (generated
    both with and without dynamic allocation), Python, and the C tool
    compiled both as C and as C++;
  * the Rust codecs generated with ``--dynamic-allocations false``
    allocate nothing while decoding, encoding or describing a packet;
  * decoding a re-encoded packet gives the same values and the same
    bytes.

* ``tests/stream_check.sh``: every language finds the frames of the
  demo's streams in ``tests/mission/streams.txt``, exactly
  ``tests/mission/streams.expected``, and the same frames as the others in
  random streams with bit errors, slips, inversions and aborts.
* ``tests/digest_check.sh``: the Rust, C, C++ and Python digest functions
  give the same digest for the demo mission, the examples' XTCE files, the
  schema-covering samples and the documents in ``tests/digest``, which
  cover comments, CDATA, references, line ends, namespaces, unordered
  collections and documents that must be rejected; those also have known
  digests, in ``tests/digest/expected.txt``. Each also digests the sets
  of documents in ``tests/digest/sets.txt``.
* ``tests/float_check.sh``: the Rust, C, C++ and Python runtimes decode
  and encode every float format and size, giving the results the
  formats' standards give for the conversions in
  ``tests/float/known.txt`` (MIL-STD-1750A's own examples among them),
  and the same results as each other for random values from
  ``tests/float_cases.py``.
* ``tests/ccsds_check.sh``: tcsccsds's time codes give the known results
  and the same results in Rust, C, C++ and Python (see `CCSDS time codes
  (tcsccsds)`_).

The ``packet_tool`` programs (``rust/examples``, ``cpp/tests``, built as
``cpp/build/packet_tool`` and ``cpp/build/packet_tool_cxx``, and
``python/tests``) run any vectors file:

.. code-block:: sh

   rust/target/release/examples/packet_tool tests/mission/vectors.txt

``make samples-check`` is not part of ``make test``, because it
downloads files. It checks ``tcs-xtce`` against 60 public XTCE documents:
the test documents and the examples' mission databases of `Yamcs
<https://github.com/yamcs/yamcs>`_ (PUS services, a lander simulation and
more), the mission database of the `Yamcs quickstart
<https://github.com/yamcs/quickstart>`_, the cFS (airliner) mission
databases of `yamcs-cfs <https://github.com/WindhoverLabs/yamcs-cfs>`_,
and the test documents and examples of the `XTCE Toolkit
<https://github.com/CesarCoelho/xtcetools>`_.
``tests/external/sources.txt`` lists them, pinned to commits with a
SHA-256 for each. They are downloaded once into
``tests/external/files/``. ``tests/samples_check.py`` then checks that,
for each document:

* the binding accepts it exactly when ``xmllint`` finds it valid against
  the XTCE 1.3 schema. As the binding doesn't check namespaces, older XTCE
  namespaces and a missing one are read as 1.3; and as it leaves facets
  (patterns and ranges of values) to ``xmllint``, a document that breaks
  only facets may load;
* a document the binding accepts writes back to an equal document;
* the parser, the size report and every emitter produce output or
  report unsupported constructs, and never crash;
* the generated code compiles, without warnings: the C header as C11 and
  as C++, the Rust module against the ``tcs-xtce`` crate, and the Python
  module;
* the Rust, C, C++ and Python runtimes give it the same XTCE digest (or
  all reject it).

``tests/external/missions.txt`` lists missions split across several of
the documents (Yamcs's PUS example and the cFS event service), which are
compiled together as one, with the same checks of the parser's output,
generated code and set digest.

It prints a summary per document, with the constructs it found
unsupported and its digest, which must equal
``tests/external/expected.txt``. A crash, a disagreement with the schema,
a failed round trip, a failed compile or digests that differ always fails
the check. After an intended change, ``python3 -I
tests/samples_check.py rust/target/release/tcs-xtce --update`` rewrites
``expected.txt``; review its diff.

``make test`` also runs the editor's tests (``make test-editor``), and
``make editor-check`` holds the editor to ``xmllint``: see Testing in the
`tcs-xtcee manual <tcs-xtcee.html#testing>`__.


License
=======

tcs-xtce -- the parser, the Rust crate, the C/C++ library and the Python
package -- is licensed under either of the Apache License, Version 2.0
(``LICENSE-APACHE``, or http://www.apache.org/licenses/LICENSE-2.0) or the MIT
license (``LICENSE-MIT``, or http://opensource.org/licenses/MIT), at your
option. The Rust crate and the Python package say so as ``MIT OR
Apache-2.0``.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.


See Also
========

`XTCE, the OMG specification <https://www.omg.org/spec/XTCE/>`__
    The Object Management Group's XML Telemetric and Command Exchange
    standard, which tcs-xtce implements: its latest version, currently 1.3.
    ``make references`` downloads its schema, ``SpaceSystem.xsd``, and its
    specification, ``XTCE.pdf``, from this page.

`CCSDS 660.0-B-2, XML Telemetric and Command Exchange (XTCE)`__
    The CCSDS Blue Book that adopts XTCE 1.2 as a space data systems
    standard.

.. __: https://ccsds.org/Pubs/660x0b2.pdf

`Issues in the XTCE specifications <xtce-issues.html>`__
    Where the OMG XTCE specifications, their schemas and the CCSDS XTCE
    documents are undefined, incomplete, ambiguous or contradictory, with
    every place each issue appears.

`The tcs-xtce manuals <manual.html>`__
    What each of tcs-xtce's manuals covers.

`The tcs-xtcee manual <tcs-xtcee.html>`__
    The graphical editor for XTCE documents.

`tcs-xtce design <https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce-design.html>`__
    How tcs-xtce works inside, and why: the parser, which compiles an
    XTCE document and emits code from it, and the runtimes the code uses.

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

Both need libxml2, which the system's installer installs with them.
Reading XTCE needs OMG's XTCE 1.3 schema too, which OMG doesn't allow
them to carry: see `Finding OMG's schema`_.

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
``tcsccsds``. ``tcs-xtce`` and ``tcsxtce-parse`` build against libxml2,
whose development files and libclang must be installed first
(``libxml2-dev`` and ``libclang-dev``, or ``libxml2-devel`` and
``clang-devel``), and read XTCE only with OMG's schema on the machine
(see `Finding OMG's schema`_).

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

``tcsxtce-parse.pc`` names no other library of tcs-xtce: naming
``libtcsxtce`` too would link a second copy of Rust's standard library
into a static program. It does name libxml2, which ``libtcsxtce-parse``
checks each document against its schema with, as a private requirement,
so ``pkg-config`` needs libxml2's development files (``libxml2-dev`` or
``libxml2-devel``) to answer, and ``--static`` adds ``-lxml2``: a static
program can't be linked without it. A Makefile that doesn't use
``pkg-config`` links the static library with
``$(pkg-config --libs libxml-2.0) -lm -lpthread -ldl`` after it, as the
examples do.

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
       conditions and Algorithms), and what holds a reference that names
       nothing where XTCE doesn't require what it names to exist (see
       `References that name nothing`_), with a warning, instead of
       failing. A loop in the
       documents is never left out: a type, container or meta-command
       that inherits from or includes itself, an aggregate that contains
       itself, or streams that feed one another always fail the run,
       naming what is in the loop. Nor is an issue in the documents,
       which always fails the run (see `Issues in the documents`_).
   * - ``--resolve-open ISSUE:RESOLUTION[,...]``
     - Resolve what XTCE leaves undefined, incomplete, ambiguous or
       contradictory another way than the default, such as
       ``--resolve-open=overlap:runtime-error,unused-bits:must-be-zero``; it may
       be given more than once, the items adding up in the order given, and
       the last resolution of an issue wins; an empty value or item is an
       error (see `Resolving open issues: --resolve-open`_)
   * - ``--match-implementation DEPARTURE:IMPLEMENTATION[,...]``
     - Copy another implementation's departure from XTCE, such as
       ``--match-implementation=element-namespace:yamcs``, which reads
       elements in any namespace or none; it may be given more than once,
       and an empty value or item is an error
       (see `Matching other implementations: --match-implementation`_)
   * - ``--allow-behaviour KIND[,...]``
     - In a build without the ``behaviour`` feature, read documents with
       these kinds of behaviour instead of refusing them: ``alarms``,
       ``algorithms``, ``calibrators``, ``verifiers``, or ``all``; it may
       be given more than once, and an empty value or item is an error
       (see `Structure and behaviour:
       --allow-behaviour`_)
   * - ``--schema-dir DIR``
     - Look for OMG's XTCE schema, which every document is checked against
       before it is read, in ``DIR`` first, as ``xtce-1.3.xsd`` (see
       `Finding OMG's schema`_)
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


Checking documents against OMG's schema
---------------------------------------

Every document is checked against OMG's XTCE 1.3 schema before anything
else is read from it, by the command, the run-time codec, the C and C++
library and the Python package alike: they all read through the
``tcsxtce-parse`` crate, which checks with libxml2's XML Schema
validator (https://gitlab.gnome.org/GNOME/libxml2). A document the
schema doesn't allow is refused, and every place the schema refuses is
listed, the first as the error's place and each after it with its line
and column, in plain words: what was found, where, what the schema
expects and how to put it right, naming elements and attributes as the
document writes them. For example::

   mission.xtce:27:7: attribute name of <Parameter> is "a b", which isn't
   a name: one or more characters, none of them '.', '[', ']', ':', '/',
   a space or a tab, as the XTCE 1.3 schema requires there (its pattern
   [^.\[\]:/ \t]+); correct the value

libxml2 gives a place the schema refuses as a line alone, and the
column is found from the element or attribute libxml2 names there.
Where that element can't be found, as in a document with a DOCTYPE,
which tcs-xtce's own reader doesn't take, the place is given as its line
alone, ``mission.xtce:27: ...``, with no column rather than a guessed
one.

So a document is either valid against the schema, or not read at all:
what tcs-xtce says of a document's meaning is said only of one the
schema allows, with the one deliberate departure below. So a reference with ``:``, which the schema's patterns
refuse, is never read as naming an item through an alias
(`contradictory 70`_, and its reading in the list below).

Where tcs-xtce's own reader refuses the document at an element the
schema refuses too, its words are given for that place instead of the
schema's, since they say more of what was found, such as where a
spelling comes from or which form of XTCE it belongs to; every other
place the schema refuses is listed after it. This refuses documents that earlier versions of
tcs-xtce read, which broke the schema in ways their own reader didn't
check.

What is checked is the document with what it includes put in place
(see `Including documents: XInclude`_), as XInclude has it checked; a
place in an included file is given in that file, with the includes
that reach it. A document that isn't XML libxml2 can read is refused
with tcs-xtce's own reader's reason, as before.

A document with an element outside XTCE 1.3's namespace isn't checked
against the schema: no schema says what such a document may hold.
Reading it refuses it, naming the element (an earlier XTCE version's
document is converted to 1.3 with tcs-xtcee), unless
``--match-implementation element-namespace:yamcs`` reads elements by
their names alone, as Yamcs does; then it is read unchecked.

One departure from the schema's patterns is deliberate: a
``parameterRef`` or ``outputParameterRef`` with an index or a member
after a name of one character, such as ``T[2]``, ``T.m`` or ``S/T[2]``,
is valid, though the pattern of ``ExpandedNameReferenceWithPathType``
(XTCE 1.3 schema, line 5371), read as XML Schema reads a pattern,
refuses it. Everything else in XTCE allows it: the type's annotation
(line 5368), which says arrays and aggregates are possible and that
the name is a ``NameType``, which may be one character; the same
reference without a path, ``ExpandedNameReferenceNoPathType`` (line
5355), whose pattern allows ``T[2]``; the specification's Note on Names
(XTCE 1.3, 6.1, p. 5); and the Element Description (CCSDS 660.1-G-2,
3.3.3.2, p. 3-3). The pattern refuses it only by how it is built: its
group for indexes and members begins with a second name, so a name of
one character can't come before an index or a member. Where the
normative texts conflict, the Element Description breaks the tie, so
tcs-xtce excuses the pattern's refusal of exactly this case, always,
and reads the reference like any other; every other value the pattern
refuses is still refused (`reading-contradictory-89`_). libxml2 2.15.2
accepts these values anyway, through a fault in how it matches such
patterns (it takes ``a[1]x`` too, which the pattern refuses), so the
decision is tcs-xtce's own reader's, not libxml2's: the reader refuses
every reference the pattern refuses but this case.

That is a defect of libxml2's (2.15.2) in matching patterns, not a
reading of the schema: in a group repeated with ``*`` whose content is
a literal followed by a parenthesized group repeated with ``*`` or
``+``, libxml2 skips the literal, so that ``(a(b)*)*`` matches ``b``.
The test ``rust/tcsxtce-parse/tests/schema_patterns.rs`` measures it for
every pattern of the XTCE 1.3 and 1.2 schemas: it checks short strings
made from each pattern with libxml2, as the schema check does, and
holds each verdict against the pattern translated into the ``regex``
crate's finite-automaton engine. The only pattern libxml2 mis-enforces
is ``ExpandedNameReferenceWithPathType``'s, and tcs-xtce's reader
refuses every such reference libxml2 lets through, except a
one-character name before an index or a member, which it takes as valid
(`reading-contradictory-89`_).
The test fails on any other disagreement, and on any reference the
reader would then take.

Nothing is fetched from the network while checking: libxml2 reads each
document without network access, expands no entity and loads no DTD,
and the schema of XML's own namespace, which OMG's schema imports, is
tcs-xtce's own. Checking is safe from several threads at once: each
check collects libxml2's errors for itself, and libxml2 is initialised
once.

Finding OMG's schema
~~~~~~~~~~~~~~~~~~~~

OMG doesn't allow its XTCE schemas to be shipped with tcs-xtce, so each
machine that reads XTCE needs a copy of the XTCE 1.3 schema, downloaded
once from https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd and
saved as ``xtce-1.3.xsd``. tcs-xtce looks for it, in this order:

1. in the directory ``--schema-dir`` names (``Resolutions::set_schema_dir``
   in Rust, the ``schema_dir`` argument of
   ``xtce_dyn_mission_read_schema`` in C and C++, and ``schema_dir=`` in
   Python);
2. in the user's data directory, ``$XDG_DATA_HOME/tcs-xtcee`` or
   ``~/.local/share/tcs-xtcee``, which it shares with the editor,
   tcs-xtcee, which offers to download it there;
3. in ``references/`` of the checkout it was built in, where ``make``
   fetches it for the tests.

To put it in place by hand:

.. code-block:: sh

   mkdir -p ~/.local/share/tcs-xtcee
   curl -fsSL -o ~/.local/share/tcs-xtcee/xtce-1.3.xsd \
       https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd

Where it is nowhere, reading a document is refused with a message that
says where to download it, where to save it, and every place looked.
Each schema is read once, the first time a document of its version is
checked, and kept while the program runs.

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
  points to from the SpaceSystem it appears in. XTCE doesn't say whether
  one that doesn't start with ``.`` or ``..``, such as
  ``cfs-ccsds/cfs-cmd``, and names nothing from there is looked for from
  each enclosing SpaceSystem too (`undefined 91`_). By default
  (``--resolve-open path-scope:upward``) tcs-xtce looks for it from each
  enclosing SpaceSystem in turn, nearest first, to the top of the tree,
  as Yamcs does and documents written for it rely on. This is the
  user's decision, an exception to two rules tcs-xtce otherwise keeps:
  the Element Description (3.3.1 b: "a qualified NameReference refers
  to an item specifically pointed to by the path") reads as naming only
  what the path points to, and another implementation's behaviour is
  otherwise never a default; a note asks the XTCE committee to settle
  the point. ``path-scope:exact`` reads the path as the Element
  Description does, and ``path-scope:reject`` refuses one that only the
  upward search finds. A path that starts with ``.`` or ``..``, or an
  absolute path, names the same under every reading.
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


Reading XTCE 1.2
----------------

The ``tcs-xtce`` command, and the ``tcs_xtce`` Rust library it is built
on, read XTCE 1.2 documents as well as XTCE 1.3 ones. A document is
taken to be of the version its root element's namespace names. An XTCE
1.2 document is:

1. checked against the XTCE 1.2 schema with libxml2, as an XTCE 1.3
   document is checked against its schema, and refused, each problem
   named by its line, if it isn't valid;
2. converted to XTCE 1.3 in memory, by the same rules ``tcs-xtcee
   convert`` uses (see `converting between versions
   <tcs-xtcee.html#converting-between-versions>`__ in the tcs-xtcee
   manual);
3. read as XTCE 1.3, every message naming the line and column of the
   document as it was written, not of the converted text.

Nothing is written back: the document on disk stays as it is.

**XTCE 1.1 isn't read.** A document in XTCE 1.1's namespace,
``http://www.omg.org/space/xtce``, is refused, the message saying that
tcs-xtce reads XTCE 1.2 and 1.3 only; tcs-xtcee refuses to open one too.
Rewrite such a document in XTCE 1.3 by hand.

**Schemas.** XTCE's schemas are OMG's, and tcs-xtce doesn't ship them.
It looks for them where tcs-xtcee keeps them; where one is missing, it
stops, naming the file, where to download it from and where to put it.
``--download-schemas`` has tcs-xtce download it instead.

**What the conversion can't decide.** Where XTCE 1.2's meaning differs
from 1.3's and nothing says which a 1.2 document means, the point is a
``--resolve-open`` issue of its own, its default, ``reject``, refusing
the document and naming the readings that allow it (see `Resolving open
issues: --resolve-open`_, the issues whose names start ``v12-`` or end
``-12``, ``container-order`` and, for a ``Variable`` string with both
a size and an end, ``string-sizes``). Each difference between the
versions, and how it is read, is listed in `the differences
between XTCE versions <xtce-version-differences.html>`__. A refusal also
names ``tcs-xtcee convert FILE --to 1.3``, which converts the document
for good, asking for what it can't decide.

**What XTCE 1.2 settles and XTCE 1.3 leaves open.** A CRC's
``reflectData`` and ``reflectRemainder`` reverse bits in an XTCE 1.2
document, the one meaning XTCE 1.2 gives them, whatever ``--resolve-open
data-reflect`` and ``remainder-reflect`` say; XTCE 1.3 leaves them open
(`reading-ambiguous-11`_, `reading-ambiguous-109`_). XTCE 1.2 gives a
container's CRC no ``parameterRef``, though, so tcs-xtce computes no
XTCE 1.2 CRC: it refuses one, or drops it under ``--resolve-open
check-location:ignore`` (`undefined 104`_), and the reading is ready for
when one is placed. ``tcs-xtcee convert`` keeps the attributes
as they are, so a document converted for good needs
``data-reflect:reflect-bits`` and ``remainder-reflect:bit-reflect`` to be
read as it was meant.

**Descriptive items left out.** Names, descriptions and ancillary data
that XTCE 1.3 has no place for are left out, as they change no value.
tcs-xtce says how many in a note on standard error; ``--list-dropped``
lists each, where it was. Anything that would change a value is refused,
never left out.

**What stays as before.** ``--match-implementation
element-namespace:yamcs`` reads an XTCE 1.2 document's elements by their
names alone, as tcs-xtce did before it read XTCE 1.2, with no
conversion. An ``xi:include`` in an XTCE 1.2 document is refused:
convert the document and what it includes with ``tcs-xtcee convert``.

**The parse libraries read XTCE 1.3 only.** ``tcsxtce-parse``, the
operational library, and its C and Python bridges, ``libtcsxtce-parse``
and ``tcsxtce_parse``, read XTCE 1.3 alone. Given an XTCE 1.2 document,
they refuse it, naming ``tcs-xtce``, which reads it, and ``tcs-xtcee
convert FILE --to 1.3``, which converts it.

**Validation.** The check against the XTCE 1.2 schema is libxml2's,
which reads ``xsi:type``: XTCE 1.2 can give a ``ParameterToSet``'s
``Derivation`` only through it, as a ``TriggeredMathOperationType``
(`undefined 183`_). tcs-xtcee still checks a document with its own
validator, which doesn't read ``xsi:type`` and so refuses such a
``Derivation``.


Issues in the documents
-----------------------

What tcs-xtce reads as going against XTCE's rules is refused as invalid
rather than as unsupported: ``--skip-unsupported`` skips only what
tcs-xtce can't do, never such an issue, and one fails the run with or
without it, as a loop does. tcs-xtce's reading may be what is at fault:
each message says what was found and what XTCE says, so that it can be
judged. These issues are

* a reference that names nothing where a validation rule of the XTCE
  schema requires what it names to exist (see `References that name
  nothing`_ for which these are, and why the rest are unsupported); a
  reference holding white space (a space, a tab or a line break), which
  none of the schema's name reference types allows, refused as the
  document is read; two items of one name where XTCE says names must be
  unique; and a name the schema's ``NameType`` doesn't allow;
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
* a type that doesn't fit what uses it: a ``baseType`` of another kind
  (but for a time type's, unsupported as `References that name
  nothing`_ says), a ``DimensionList`` on a value that isn't an array or
  with the wrong number of dimensions (an index or a subset outside the
  array's indexes, and a member the type doesn't have, are unsupported
  as that section says), ``ChangeAlarmRanges`` or alarm
  ranges on a value that isn't an
  integer or a float, or a size or comparison from an argument outside
  a command, where there are no arguments;
* a contradiction: an ``EndingIndex`` before its ``StartingIndex``, a
  range with two minimums or two maximums, an encoding and a
  ``byteOrder`` that disagree, entries that take more than the
  container's ``SizeInBits``, a transformed container that takes the
  rest of the packet with entries after it, an entry of a repeated
  container located from the end of the packet (under ``--resolve-open
  end-unsized-container:packet-end``), which every copy would place on
  the same bits, a sync pattern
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

References that name nothing
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A document is invalid only where it fails validation against the XTCE
schema, or breaks a validity check that one of the schema's ``appinfo``
annotations states (the XTCE 1.3 schema says at its line 27 that an
appinfo describes a validity check). A ``documentation`` annotation, like
the specification's prose, gives a construct its meaning, but never
makes a document invalid. This is how tcs-xtce judges a reference that
names nothing.

Validation alone never requires what a reference names to exist: the
schema's ``xs:key`` constraints make names unique (see Name references
under `Supported XTCE`_), but it has no ``xs:keyref`` tying a reference
to a key. Five appinfo annotations do require it, the same in the XTCE
1.2 and 1.3 schemas, and a reference they cover that names nothing is an
issue, refused as invalid whatever ``--skip-unsupported`` says:

.. list-table:: References that must name something
   :header-rows: 1
   :widths: auto

   * - Reference
     - The appinfo's rule
     - Schema lines (1.3; 1.2)
   * - A ``Parameter``'s ``parameterTypeRef``
     - the named types must exist
     - 5500; 5145
   * - An ``Argument``'s ``argumentTypeRef``
     - the named types must exist
     - 1570; 1523
   * - The ``baseType`` of a data type other than a time type
     - the type must be derived from a like type, which a type that
       doesn't exist is not
     - 3240 and 3284; 3087 and 3131
   * - A ``CustomStream``'s ``encodedStreamRef`` and
       ``decodedStreamRef``
     - they must point to valid streams
     - 2944; 2801
   * - A ``RateInStream``'s ``streamRef``
     - the stream names must exist
     - 468; 431

The ``baseType`` appinfo asks for a like type, not in so many words for
one that exists. tcs-xtce reads it as requiring one: a type that doesn't
exist can't be a like type, so a ``baseType`` that names nothing fails
the rule as one naming another kind of type does. The time types'
``baseType`` has no appinfo.

Every other reference that names nothing is valid XTCE that tcs-xtce
can't use, and is refused as unsupported: a parameter, argument,
container, meta-command, stream, service, message, SpaceSystem or type
reference anywhere else (an entry, a criterion, a size, a trigger, an
algorithm's input or output, a ``ParameterRef`` or ``MetaCommandRef``,
the ``baseType`` of an ``AbsoluteTimeParameterType`` or
``RelativeTimeParameterType`` and their argument types, a member's
``typeRef`` or an array's ``arrayTypeRef``), a member step of a
reference's path that the aggregate hasn't, and a value of an
``IndirectParameterRefEntry``'s selector that names no parameter.
``--skip-unsupported`` leaves out what holds such a reference, with a
warning, as it leaves out anything else unsupported; a ``ParameterRef``
or ``MetaCommandRef`` that names nothing is left out alone. Each message
names the reference as written, where it is, what it should name, and
says that nothing of that name exists; the invalid ones quote the rule
that requires it. A loop of references is neither: it always fails the
run, naming each link.

The same rule decides three constructs that XTCE's texts say can't be
meant, but that no appinfo forbids. Each is valid XTCE, refused as
unsupported, so that ``--skip-unsupported`` leaves out what holds it,
and its message says why the document is valid and how to fix it:

.. list-table:: Constructs refused as unsupported though valid
   :header-rows: 1
   :widths: auto

   * - Construct
     - What says it can't be meant
   * - A time type's ``baseType`` naming another kind of type,
       including an absolute time type's naming a relative one and the
       reverse
     - a ``documentation`` annotation: a time type extends another
       absolute or relative time type (XTCE 1.3 schema lines 3311 and
       3337; 1.2 lines 3158 and 3184)
   * - An ``IndirectParameterRefEntry`` chosen by a float, binary data,
       a time, an array or an aggregate
     - a ``documentation`` annotation: the value must be a parameter's
       name or alias (XTCE 1.3 schema line 574; 1.2 line 537), as the
       Element Description (CCSDS 660.1-G-2, 4.3.4.8.8) says
   * - An index outside an array type's indexes, in a reference's path
       or an ``ArgumentAssignment``'s ``argumentName``, and a subset
       (an entry's ``DimensionList``) that starts before or ends after
       them
     - nothing in the schema; the type's ``Dimension`` elements give its
       indexes

The ``baseType`` of any other type naming another kind of type breaks
the appinfo's rule, and stays invalid.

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
   ``Option<Position>`` of ``line`` and ``column`` (0 where only the
   line is known), and its
   ``message``, without where. ``Reason::heading()`` gives the heading of
   a list, such as ``issues in the XTCE documents:``, and ``None`` for
   one issue alone.
C
   Each document is an ``xtce_dyn_document``, its ``name`` (NULL to
   number it) and ``text``, which ``XTCE_DYN_DOC(name, p, n)`` makes.
   The ``xtce_dyn_result`` of a mission that couldn't be read holds the
   first issue's ``document`` (``SIZE_MAX`` for none), ``line`` and
   ``column`` (0 for none, or where only the line is known), and the
   number of ``issues``; the read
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
       which reads back as no value, as XTCE gives a value as a label
       (`reading-contradictory-10`_)
     - A value that no form reads back as
   * - Boolean
     - The type's own string, ``oneStringValue`` or ``zeroStringValue``,
       as a boolean type's own ``initialValue`` is; in JSON, ``true`` or
       ``false``
     - Text that is neither of the type's strings
   * - String
     - The string, with each backslash doubled, as XTCE's C escapes read
       it; in JSON, a JSON string
     - One that doesn't fit its field, or its type's character count or
       pattern
   * - Binary
     - ``hexBinary``, upper-case
     - None: one shorter than a fixed size is padded with zeros at the
       front (`incomplete 2`_)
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
is read as the mission's readings say, as a type's own ``initialValue``
is: a boolean outside JSON is one of its type's strings
(`reading-ambiguous-8`_). The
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


The current value table (CVT)
-----------------------------

The run-time codec decodes one packet at a time. A program that keeps
the values of every packet it receives, the latest value of each
parameter, keeps them in a current value table (CVT): a ``Cvt`` in
Rust, made by ``Mission::cvt``. The name is ground systems' (OpenC3
COSMOS uses it); the Green Book calls the same idea a "conceptual value
table" (CCSDS 660.1-G-2, 3.4.4, p. 3-18), the place a reference to a
parameter reads its last recorded value from where the packet being
processed doesn't hold it. "Current" means the latest value received,
which may be old: XTCE makes no value expire. The design, with the
decisions behind it, is the `Current Value Table design
<cvt-design.html>`__; this section describes what is built.

**What an entry holds.** The table has an entry for each slot (see
`Values as text, fields by name, and packets in hexadecimal`_), read
through ``CvtLook::entry(slot)`` as an ``Entry``:

.. list-table:: An entry of the current value table
   :header-rows: 1
   :widths: 18 82

   * - Field
     - What it holds
   * - ``value``
     - The engineering value, as a ``Datum``; ``None`` while the state is
       ``Unset``.
   * - ``raw``
     - The raw value, as ``Store::get_raw`` gives it: a value no packet
       gave has none until something encodes it
       (``RawValue::NotYetEncoded``).
   * - ``state``
     - ``Unset`` (no value yet), ``Initial`` (its ``initialValue``,
       nothing having replaced it) or ``Recorded``.
   * - ``origin``
     - What recorded the value: ``Origin::Packet`` with the container or
       meta-command, ``Origin::DataSource`` or ``Origin::Operator``;
       ``None`` unless ``Recorded``.
   * - ``time``
     - The ``Time`` the program gave with the value: integer nanoseconds
       from an epoch the program names. The table never reads a clock,
       so a program reprocessing an archive gives each packet's own
       time, and a test a virtual clock's. ``None`` unless ``Recorded``.
   * - ``validity``
     - ``Valid`` or ``Invalid``, what the parameter's ValidityCondition
       gave for the value, or ``Unjudged``: it has none, a value the
       condition reads was absent, the program didn't judge the packet,
       or a setter gave the value.
   * - ``sequence``
     - How many values the slot has recorded: 0 while ``Unset`` or
       ``Initial``, one more with each value, so that a reader compares
       two to see whether a slot changed.

**Recording a packet.** A packet's values go into the table in three
steps: ``Mission::unpack`` (or ``classify``) decodes it into a
``Scratch``; ``Mission::judge(&mut scratch)`` evaluates the
ValidityCondition of each of its fields that has one, keeping the
outcome in the scratch; ``Cvt::commit(&scratch, time)`` records every
slot the packet set, all at once. A slot the packet didn't set -- an
entry its IncludeCondition left out, a parameter of another packet --
keeps its entry. A scratch whose last unpacking failed, or into which
nothing was unpacked, is refused with ``CvtError::NoPacket``, and the
table is unchanged. Which copy is recorded of a parameter a packet
holds more than once is ``--resolve-open instance-zero``'s point
(contradictory 28), as it is a ``Store``'s. Under ``reject``, the
default, the commit is refused with ``CvtError::HeldTwice``, as
``Store::commit`` refuses it with ``SetError::HeldTwice``; under
``first-in-packet`` the first copy is recorded; under ``last`` the
last is the entry's value, and where a condition reads the parameter
from the table each copy is recorded, in the packet's order, so that
the sequence counts every copy. The commit of a packet that holds a
parameter a condition reads from the table in an entry with slots of
its own, such as a repeated one, whose values don't reach the
parameter's slots, is refused under every reading, with
``HeldTwice``'s ``unbuilt`` set.

The value a slot holds is the last one committed, in the order the
program commits, whatever the values' times: the Green Book's
"decommutated last" (3.4.4, p. 3-18). A program that wants its
packets' values in the order the packets came commits them in that
order. A program reprocessing archived packets alongside live ones
uses a second table for them.

**Reading the table while decoding.** A condition that tests a
parameter its packet doesn't carry reads the parameter's last recorded
value from the table, as the Green Book reads such a reference
(`reading-undefined-168`_ lists the conditions, and what is refused
for now). ``Mission::unpack_with(node, bytes, &guard, &mut scratch)``
decodes as ``unpack`` does, given a ``CvtLook`` such as a ``CvtRead``
guard; ``classify_with``, ``measure_with`` and ``pack_with`` do the
same for ``classify``, ``measure`` and ``pack``. The table's value of
each parameter such a condition reads is copied in as decoding or
encoding starts, into room made when the mission was read, so nothing
allocates, and every condition of the packet reads that one state of
the table: those of its alarms and ``ValidityCondition``\ s too, which
``judge``, ``validity``, ``alarms`` and ``monitor_alarms`` evaluate
afterwards from the scratch, with no table of their own. Drop the guard
before committing the scratch. ``unpack``, ``classify``, ``measure``
and ``pack``, given a packet whose conditions read the table, fail with
``RunError::Unsupported``, the reason naming the ``_with`` functions,
so that no program's results change without a word. A packet's own
value always comes first: a parameter it holds before the condition is
read from the packet, never from the table. A packet of a block
command (``Mission::pack_block``) can't read the table yet.

**Setting a value.** ``Cvt::set(slot, value, time, origin)`` records a
value the program gives, as the data source (``Origin::DataSource``)
or as an operator's setting (``Origin::Operator``); a packet's origin
is refused with ``CvtError::Origin``, as only ``commit`` records a
packet's values. A parameter whose ParameterProperties mark it
``readOnly`` may be set only as its data source, as the XTCE 1.3
schema's annotation of ``readOnly`` says; an operator's setting of one
is refused with ``CvtError::ReadOnly``. A value the slot can't hold is
refused with ``CvtError::Set``, saying why as ``Store::set`` does: a
string longer than its room is refused, never cut short.

**Threads.** A ``Cvt`` is ``Send`` and ``Sync``, and every method takes
``&self``, so a program shares it as an ``Arc<Cvt>`` with no lock of
its own: it holds one ``std::sync::RwLock`` inside. ``Cvt::read`` gives
a ``CvtRead`` guard holding the read lock until it is dropped; any
number may be held at once, on any threads, and every entry read
through one is of the same state of the table, never half of a commit.
``commit`` and ``set`` take the write lock only while they write, and
wait for the guards held when they start. Two things to avoid, which
Rust's borrow rules can't catch:

- committing or setting on a thread that holds a guard, which waits
  for itself: drop the guard first;
- taking a second guard on a thread that holds one, which can deadlock
  where a writer is waiting between the two.

Which of a waiting reader and a waiting writer goes first is the
operating system's choice, as Rust's ``RwLock`` promises no order. A
lock left poisoned by a thread that panicked while writing is reported
as ``CvtError::Poisoned`` by every later call, never by a panic.

**Allocation.** ``Mission::cvt`` makes every entry, with the room each
string or binary value needs, when the table is made; nothing the table
does afterwards allocates, its errors included:
``Mission::describe_cvt_into`` writes an error's message, naming the
slot by its path, into the caller's buffer.

**Session variables.** A parameter whose type has no data encoding is
one no packet holds, a session variable (660.1-G-2, 5.10, p. 5-30), and the
table gives it an entry like any other. Its value's room is known from
its type, but for a string or binary value nothing in the type bounds
it: a ``SizeRangeInCharacters`` restricts a string's characters, not
its length (see `contradictory 8`_). Such a value takes its room, in
order, from ``Options::session_room``, the room
in bytes the program states for the parameter by its path, such as
``/S/Name`` (a string's in bytes of UTF-8, not characters); or, with
``Options::dynamic_allocations``, from nothing, starting empty and
growing as it is set. A mission with such a value that has none of them
is refused when it is read, naming every such parameter and the three
ways to give it room, so that nothing allocates once the mission runs
unless the program said it may; a stated room for a path that names no
parameter, or for one whose value takes its room from elsewhere, is
refused too, as a sign of a mistyped path. A value longer than its room
is refused when it is set (``CvtError::Set``). C gives the rooms to
``xtce_dyn_mission_read_table`` as an array of
``xtce_dyn_session_room``, and Python to ``Mission`` as
``session_room``, a ``dict``.

**How far back.** ``Options::history_depth`` bounds how many values
before the latest a condition may read from the table by a negative
``instance``, each kept in room made with the table: 1024 by default
(``HISTORY_DEPTH``), so that a ring of a 64 KiB field, the largest the
codec lays out, takes at most 64 MiB, and a typing slip such as
``instance="-1000000"`` is refused rather than allocated. A document
that reaches further is refused when it is read, naming the option,
which can raise or lower it (C: ``xtce_dyn_mission_read_table``'s
``history_depth``; Python: ``Mission``'s ``history_depth``).

**A parameter with no value yet.** A parameter with no
``initialValue`` has no value in the table until a packet holds it or
the program sets it. A condition that reads one is refused when the
document is read, unless ``--resolve-open`` gives a reading for the
condition's context (undefined 129): ``no-value-yet-decode`` for a
condition read as a packet is decoded or encoded, whose ``false`` and
``true`` decide the comparison and whose ``packet-error`` fails the
packet with ``NoValueYet``; ``no-value-yet-context`` for an alarm's
``ContextMatch`` and ``no-value-yet-validity`` for a
``ValidityCondition``, whose ``not-evaluated`` leaves the alarm level or
the validity unjudged, and whose ``false`` and ``true`` decide the
comparison. An ``AlarmConditions`` reading one is refused.

**Earlier values.** A condition that reads a negative ``instance`` of
a parameter from the table reads an earlier value: -1 the value
recorded before the latest, counting every value recorded, a packet's
or a setter's. The table keeps the earlier values of each such
parameter in a ring as deep as the furthest such reference reaches,
made with the table, and ``CvtLook::earlier(slot, back)`` gives one
to the program as an ``Entry``, in state ``Unset`` while fewer values
have come, or ``CvtError::NotKept`` for more values back than the table
keeps. A value further back than those that have come has none, which
the context's ``no-value-yet-`` reading decides, as above, even for a
parameter with an ``initialValue``, and a value its
``ValidityCondition`` withheld or one with no raw value reads as none
under the ``no-value`` readings of ``withheld-across-packets`` and
``raw-of-unencoded``; whether the ``initialValue`` is one
of the earlier values is ``--resolve-open initial-in-history``'s
(`reading-undefined-37`_), refused by default. Under
``instance-zero:last`` a packet that holds such a parameter twice puts
its first copy among the earlier values; one that holds it more than
twice is refused with ``HeldTwice``'s ``unbuilt`` set.

**Saving and restoring.** A parameter's ``persistence``, true where it
is left out, asks for its value to survive a restart as far as the
implementation can or defines (XTCE 1.3 schema; CCSDS 660.1-G-2,
4.3.3.8). tcs-xtce's extent: ``Cvt::save_into(&mut buf)`` writes, under
the read lock and allocating nothing, the latest value of each slot of
such a parameter that something recorded, with its raw value where it
has one apart from it, its time, validity and sequence, after a header
naming the format's version, the mission's digest, as ``xtce-digest``
computes it, and the ``--resolve-open`` reading of every point the
mission was read with. ``Cvt::save_size`` gives the most bytes a
save takes, known when the table is made, so that the buffer can be
made at setup; a buffer too small is refused with
``CvtError::TooSmall``, naming the size. ``Mission::cvt_restored(&bytes)``
makes a table at setup, as ``Mission::cvt`` does, and gives it
the saved values, each checked as ``Cvt::set`` checks one, with the
origin ``Origin::Restore`` and the saved time, validity and sequence;
every other slot starts with its ``initialValue``, or no value, and the
earlier values a negative instance reads start empty. It refuses, and
makes no table from, a save of another mission (``CvtError::Digest``,
naming both digests), of the mission read with other ``--resolve-open``
readings (``CvtError::Readings``, naming the first point that differs
and both readings), of another version of the format
(``CvtError::Version``), bytes that aren't exactly a save
(``CvtError::Format``, saying at which byte and what is wrong there),
and a value the slot refuses (``CvtError::Set``). The format is
described in ``tcsxtce-parse``'s ``dynxtce/persist.rs``. A save is
bound to the readings as well as to the documents, as the user decided
on 2026-12-28: a reading can change what a saved value means, or the
type of the slot that holds it, so a save restored under other readings
could give values that are silently wrong. A reading a
``tcsxtce-<major>`` pin chose counts as differing from the same reading
given by name, as a pin may read other points too. The
``--match-implementation`` departures the mission was read with aren't
part of the save.

**From C, C++ and Python.** The C interface in ``tcsxtce.h`` gives
the table as an ``xtce_dyn_cvt``, made by ``xtce_dyn_cvt_new`` or
``xtce_dyn_cvt_restored`` and freed by ``xtce_dyn_cvt_free``; any
number of threads may use one at once. Each function takes the
table's lock for the call alone: ``xtce_dyn_cvt_entry`` and
``xtce_dyn_cvt_earlier`` copy an entry into an
``xtce_dyn_table_entry``, a string's, binary value's or wide integer's
bytes into a buffer the caller gives (one too small is refused with
``XTCE_DYN_ERROR_CVT_ENTRY_ROOM``, and the entry's ``need`` says how
large to make it), so two entries read by two calls may be of two
states of the table, which their sequences tell apart.
``xtce_dyn_unpack_with``, ``xtce_dyn_classify_with``,
``xtce_dyn_measure_with`` and ``xtce_dyn_pack_with`` hold the read lock
for the call. ``xtce_dyn_cvt_commit``, ``xtce_dyn_cvt_set`` (with an
``XTCE_DYN_ORIGIN_`` code), ``xtce_dyn_cvt_save_size`` and
``xtce_dyn_cvt_save`` do what their Rust namesakes do. A refusal is the
status ``XTCE_DYN_STATUS_TABLE`` with an ``XTCE_DYN_ERROR_CVT_`` code,
or ``XTCE_DYN_STATUS_SET`` for a value a slot can't hold, and
``xtce_dyn_describe`` gives its message; a result can't hold a save's
digest or readings, so ``xtce_dyn_cvt_restored``'s ``why`` gives the
message naming both digests, or the point and both readings
(``XTCE_DYN_ERROR_CVT_READINGS``). C++ wraps the table as ``tcsxtce::Cvt``, whose calls give
``std::expected`` and never throw, with ``tcsxtce::unpack_with`` and
the rest beside ``unpack``. Python's ``Mission.cvt()`` gives a ``Cvt``,
whose ``entry`` and ``earlier`` give an ``Entry`` of Python values, and
``Mission.unpack_with`` and the rest read it; refusals raise
``SetError`` for a value a set can't give, ``PacketError`` (or
``UnsupportedError``) for a packet a commit refuses, and ``ValueError``
otherwise.

**What isn't built yet.** ``withheld-across-packets:last-valid`` and
``raw-of-unencoded:encode`` (`reading-undefined-119`_,
`reading-incomplete-35`_), and the readings of ``derivation-order``
other than ``reject``, which wait for a processor that runs algorithms
(`reading-undefined-185`_); snapshots, as the design says.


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
aggregates, and arrays (see `reading-contradictory-77`_). In Rust the
struct derives ``Debug``, ``Clone``,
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
encoding writes zeros, and decoding fails with ``Truncated`` if they
are missing; whether it looks at their value is ``--resolve-open
unused-bits``'s reading. When its entries' size varies, or the
``SizeInBits`` is a ``DynamicValue``, it is padded up to its size at run
time. Entries that may take more bits than the size are read as
``--resolve-open size-overrun`` says (`reading-incomplete-36`_): by
default, ``reject``, such a container is refused, a ``DynamicValue``
size being judged by the least its value can give; under
``runtime-error``, decoding and encoding fail with ``BadSize`` in a
packet whose entries do take more. Entries that take more than a fixed
size in every packet are refused under both. A repeated container's
size may come only from an earlier entry of the same copy, and each
copy is padded up to its own: in the demo, each ``SizedRec`` in
``SizedRecs`` is ``SrSize`` bytes, and each ``PadRec`` 6 bytes whatever
the size of its ``PrData``. The demo reads these containers under
``size-overrun:runtime-error``. A repeated container with transform algorithms is the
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
fixed count, which decoding always fills. A repeated parameter's or
container's copies each take a value, as here. Whether encoding takes a
value for each copy of a repeated argument or one value it writes into
every copy is a reading of ``--resolve-open repeat-encode``; an
argument's ``RepeatEntry`` whose count can be above 1 is refused until
one is chosen (see `reading-ambiguous-107`_). A repeated
``ParameterSegmentRefEntry``, ``ContainerSegmentRefEntry`` or
``StreamSegmentEntry`` is not such an entry: its copies are successive
segments of one whole value, each holding other bits of it, so
``repeat-encode`` doesn't concern it under any reading, ``reject``
included (see Segments under `Supported XTCE`_).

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
field of the generated struct; for binary data whose size need not be
whole bytes, which its bytes don't tell, it stays a field (see Strings
and binary). Criteria, locations and lookups may read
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
strings, and of binary data under ``binary-partial:reject``), or above
the field's bound fails with ``BadSize``.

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
     - Decode a packet that starts at byte 0: bytes after it fail with
       ``Trailing``, or are ignored under ``--resolve-open
       trailing-data:ignore-trailing`` (`undefined 92`_)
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
     - ``int T_alarms(const T*, xtce_pk_alarm* out, size_t* n, xtce_pk_error* err)``, ``T_ALARMS``
     - ``alarms()``
     - The alarm level of each value with one: field, member or element
       (see Alarms)
   * - ``monitor(&mut AlarmMonitor, t, &mut pk::Alarms<N>)``
     - ``int T_monitor(const T*, P_AlarmMonitor*, double t, xtce_pk_alarm* out, size_t* n, xtce_pk_error* err)``
     - ``monitor(m, t)``
     - The same, counting earlier samples
   * - ``validity() -> pk::Validities<N>``, ``VALIDITY``
     - ``int T_validity(const T*, xtce_pk_validity* out, size_t* n, xtce_pk_error* err)``, ``T_VALIDITY``
     - ``validity()``
     - Whether each field's ValidityCondition holds (see Validity
       conditions)
   * - ``algorithms() -> pk::Outputs<N>``, ``ALGORITHMS``
     - ``int T_algorithms(const T*, xtce_pk_output* out, size_t* n, xtce_pk_error* err)``, ``T_ALGORITHMS``
     - ``algorithms()``
     - The output of each MathAlgorithm it triggers

The C/C++ functions return ``0`` on success, or an ``XTCE_PK_*`` error
code after filling in ``*err`` (``err`` may be ``NULL``); ``T_alarms``,
``T_monitor``, ``T_validity`` and ``T_algorithms`` give in ``*n`` how
many entries they wrote to ``out`` (see Custom algorithms for what
they give when a custom algorithm fails); ``T_parse``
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
is abstract, decoding fails with ``NoMatch``, as an abstract container is
never a packet (see `reading-contradictory-61`_).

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
``Unformattable``, why the value can't be shown as text, for
``Undefined``, the operation that is undefined and its operand, or for
``Changed``, the constant's current value, with the packet's value in
``found``.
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
     - A location places a field before the start of the packet, or before
       the end of the fields before it
   * - ``NoMatch``
     - No concrete container or command in the tree matches
   * - ``Mismatch``
     - A restriction criterion or argument assignment doesn't hold
   * - ``OutOfRange``
     - A value doesn't fit its encoding or is outside its type's
       ``ValidRange`` (or an argument's ``ValidRangeSet``; `contradictory 34`_),
       or a binary value is too short, or a string has a character whose
       code point its ``SizeRangeInCharacters`` doesn't allow (see
       `contradictory 8`_), or doesn't match its ``restrictionPattern``
       (`undefined 18`_)
   * - ``InvalidString``
     - A string isn't valid in its character set, or contains its
       termination character
   * - ``TooLong``
     - A string or binary value is longer than its encoding allows
   * - ``Calibration``
     - A value is outside the range of a spline calibrator without
       extrapolation
   * - ``NotInvertible``
     - Encoding a field from its engineering value through a calibrator
       that can't be inverted, or, by default, through a telemetry
       type's calibrator, which ``--resolve-open calibrator-inverse``
       refuses to invert (`undefined 158`_)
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
     - The containers derived from an included abstract one whose
       criteria hold, laid over one another, disagree: when encoding, in the
       bits they give where they overlap; when the run-time codec decodes, in
       the values of a parameter they both hold (``XTCE_PK_BAD_OVERLAY``, 20, in
       C)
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
       102`_) (``XTCE_PK_UNTERMINATED``, 22, in C)
   * - ``Undecodable``
     - Decoding reaches an include condition that compares an argument
       it doesn't hold there: with ``--resolve-open
       forward-argument-condition:given-value``, one whose entry comes
       after the condition in the command (`contradictory 79`_); or one
       no entry places, where decoding a command that has such an
       argument always fails (`undefined 171`_). Such a command can be
       built but not decoded (``XTCE_PK_UNDECODABLE``, 23, in C)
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
   * - ``PercentOfZero``
     - With ``--resolve-open percent-change-baseline-zero:error``, the
       default, the alarm monitor can't judge a field's alarm: its
       ``ChangeAlarmRanges`` takes the change as a percentage of the
       earlier sample (``changeBasis`` ``percentageChange``), and that
       sample is 0, which has no percentage (`incomplete 22`_;
       ``XTCE_PK_PERCENT_OF_ZERO``, 26, in C). The error names the field,
       the first when there are more; that sample has no level, and is
       recorded but not counted toward ``minViolations``; the packet's
       other values are still judged (see `reading-incomplete-22`_).
       To fix it, give the alarm
       ``changeBasis`` ``absoluteChange`` if the field may be 0, or give
       ``--resolve-open percent-change-baseline-zero:no-alarm`` to let
       such a change raise nothing, or ``:infinite`` to take it as
       infinite
   * - ``Trailing``
     - With ``--resolve-open trailing-data:runtime-error``, the default,
       the bytes given to decode a packet go on after the container ends
       (`undefined 92`_; ``XTCE_PK_TRAILING``, 27, in C). Only the
       functions that decode a whole packet give it: ``decode``, and the
       run-time codec's ``unpack`` and ``classify``; those that decode a
       packet at the start of more bytes, ``decode_prefix``, a batch's and
       a stream's, never do
   * - ``PartWord``
     - With ``--resolve-open data-reflect:little-endian`` and
       ``data-reflect-tail:reject``, the default, the data a CRC covers
       isn't a whole number of the words it takes it in; the error names
       the CRC's field, the bits covered and the bits in a word
       (`incomplete 23`_; ``XTCE_PK_PART_WORD``, 28, in C)
   * - ``OneWay``
     - Encoding a field whose transform algorithm the document gives only
       as a ``FromBinaryTransformAlgorithm``, or decoding one it gives only
       as a ``ToBinaryTransformAlgorithm``: tcs-xtce doesn't make one
       from the other (``XTCE_PK_ONE_WAY``, 29, in C)
   * - ``Changed``
     - With ``--resolve-open constant-changed:runtime-error``, the
       default, a packet holds a value of a parameter whose
       ``dataSource`` is ``constant`` other than its current value, its
       ``initialValue`` (`undefined 176`_; ``XTCE_PK_CHANGED``, 30, in
       C). ``field`` names the parameter, or the member checked, such as
       ``K.Hi``, where its ``initialValue`` gives only some members;
       ``detail`` its current value as text, and ``found`` the packet's
       value as text, cut to 44 bytes with ``...`` after a longer one;
       ``found()`` gives it in Rust, and the third item of ``what`` in
       Python
   * - ``ShortArray``
     - With ``--resolve-open assignment-variable-element:refuse-if-short``,
       encoding a command one of whose ``ArgumentAssignment`` elements
       gives a value to an element of an array argument whose size is
       known only when the command is sent, where the array the program
       gives has no element at that place; the error names the argument,
       the element's place, counted from 0, and the number of elements
       the array has (`undefined 175`_; ``XTCE_PK_SHORT_ARRAY``, 31, in
       C, with the place in ``bits`` and the number of elements in
       ``word``). To fix it, give the array enough elements to hold the
       one assigned, with the value assigned
   * - ``NoValueYet``
     - With ``--resolve-open no-value-yet-decode:packet-error``, the
       run-time codec decoding or encoding a packet one of whose
       conditions reads from the current value table a parameter that
       the table has no value of yet: one with no ``initialValue`` that
       no packet has held and the program hasn't set (`undefined 129`_;
       ``XTCE_PK_NO_VALUE_YET``, 32, in C). ``field`` names the
       container or meta-command, and ``detail`` the parameter. To fix
       it, record a value of the parameter first, give it an
       ``initialValue``, or choose another reading of
       ``no-value-yet-decode``
   * - ``InvertFailed``
     - A stream's ``InvertAlgorithm``, given a bit or a level once
       ``AutoInvert`` has inverted the stream, reported that it can't say
       what that bit or level stands for: its function returned ``None``
       in Rust or Python, or false in C (``XTCE_PK_INVERT_FAILED``, 33, in
       C). The stream stops; the error names the stream and the
       algorithm, and the bit or level it was given (in ``bits`` in C).
       To fix it, have the function answer 0 or 1 for each of 0 and 1
   * - ``InvertAnswer``
     - A stream's ``InvertAlgorithm`` answered neither 0 nor 1, which is
       no bit or level (``XTCE_PK_INVERT_ANSWER``, 34, in C, with the bit
       or level it was given in ``bits`` and its answer in ``word``). The
       stream stops, naming the stream and the algorithm. To fix it, have
       the function answer 0 or 1
   * - ``FrameOutsideLock``
     - Under ``--resolve-open frames-given:reject``, the bytes pushed to a
       fixed frame stream complete a frame whose sync pattern was found in
       Search, Verify or Check, not in Lock (`undefined 188`_;
       ``XTCE_PK_FRAME_OUTSIDE_LOCK``, 40, in C, with the bit of the
       stream the frame starts at in ``bits``). The stream stops; the
       error names the stream and the state (in ``detail`` in C). To fix
       it, choose ``frames-given:locked-only`` or ``from-locking-frame``
   * - ``FrameTooLong``
     - Under ``--resolve-open frame-too-long:reject``, the bytes pushed
       to a variable frame stream complete a frame between flags longer
       than the largest container the stream holds, as where a corrupted
       flag joins two frames (`undefined 193`_;
       ``XTCE_PK_FRAME_TOO_LONG``, 41, in C, with the most bits a frame
       may have in ``bits``). The stream stops; the error names the
       stream. To fix it, see that the stream's flags arrive intact, or
       choose ``frame-too-long:truncate``, the default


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
array, so each line is a copy of a container,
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
   encode Hk{..., left_turns=1001, right_turns=0} -> error:OutOfRange (value of left-turns is outside its valid range, its encoding, its allowed characters or its restrictionPattern)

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

1. the OMG XTCE specification and its XML schema, version 1.3 (and 1.2, for
   documents of that version; tcs-xtce doesn't read XTCE 1.1);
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

.. _Where the Element Description settles a point:

**Where the Element Description settles a point.** Where the specification and
its schema leave a point open but the Element Description defines it
explicitly, tcs-xtce follows the Element Description, with no ``--resolve-open``
option and nothing refused. The point is still listed as an issue in XTCE, which
says that the specification and schema leave it open, and cites where the
Element Description settles it. Another implementation that reads such a point
otherwise departs from the Element Description, and tcs-xtce copies it only
when asked, with ``--match-implementation``, as below.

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

Comparing a wide integer with a float
   Under ``--resolve-open compare-kinds:numeric`` an integer is compared
   with a float exactly only where it has 64 bits or fewer
   (`reading-undefined-79`_); a comparison of an integer of more bits
   with a float is refused as unsupported.

Gaps waiting to be checked
   Under ``--resolve-open unused-bits:must-be-zero`` a reader keeps up to
   eight gaps that locations skipped over, waiting to be checked once the
   packet is read, as a later entry may yet occupy them
   (`reading-undefined-6`_). A gap skipped over while eight wait is
   checked at once, so a packet with more such gaps, some filled only by
   entries placed later, may fail with ``Unused``.

Packets with many conditional entries
   A packet whose entries are placed by locations, such as an entry
   under an ``IncludeCondition`` placed from the container's start, may
   leave bits no entry occupies, unless a later entry fills them. To
   know, tcs-xtce lays the packet out once for each way of including
   its conditional entries (each ``IncludeCondition`` holding or
   failing, and each choice among alternatives) and checks each, but
   only where there are at most 4096 such ways, 12 independent
   conditional entries; a packet with more is taken as one whose
   locations may leave a gap. Under ``--resolve-open unused-bits:reject``,
   the default (`reading-undefined-6`_), such a packet is refused as
   unsupported, the message saying "a gap a location may leave, as
   tcs-xtce looks for later entries that fill such gaps only in a
   packet with at most 4096 ways of including its conditional entries,
   and this one has more"; ``idle-pattern:reject`` and, under
   ``--match-implementation partial-byte-order:yamcs``,
   ``unused-bits:must-be-zero``
   refuse it saying the same. The limit keeps reading a document from
   taking time and memory that grow twofold with each conditional entry.
   To read such a packet, give ``unused-bits`` another reading, such as
   ``unchecked``, or place fewer conditional entries in one packet, for
   instance by moving some into a container of their own that a
   ``ContainerRefEntry`` includes under one condition. A packet with no
   location that may leave a gap is not affected, however many
   conditional entries it has.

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
   is. A float type's own ``sizeInBits``, written or left to its
   default of 32, is a hint that changes no value (see
   `reading-ambiguous-25`_).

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
   first, that isn't whole bytes (``--resolve-open partial-bit-order``), is
   at most 128 bits, and so is one laid out least significant byte first
   (``size-tag-byte-order:as-declared``), which must also be whole bytes
   when it is most significant bit first, as XTCE gives no layout for
   such an integer either (`undefined 3`_). Binary data may be any number
   of bits under ``--resolve-open binary-partial:right-aligned``
   (`reading-undefined-5`_), whether its size is fixed or another value
   gives it as the packet is read; under the default,
   ``binary-partial:reject``, a fixed size that isn't whole bytes is
   refused as unsupported, and a size another value gives that isn't
   fails with ``BadSize``. How many bits such data occupies, and so where
   the next entry starts, is settled (`reading-incomplete-6`_): its
   size in bits exactly, the next entry following at once.
   Where such a size need not be whole bytes, the bytes holding the data
   don't tell how many bits it has, so the value that gives the size is
   a field the application sets when encoding, even where it only sizes
   the data (see Generated packet types); where it is always
   a multiple of 8 bits -- a ``LinearAdjustment`` whose ``slope`` and
   ``intercept`` are multiples of 8, as the demo's ``PayloadSize`` has,
   or one that makes every value of a ``DiscreteLookupList`` a multiple
   of 8 -- encoding works it out from the data's length as before. This
   holds under ``all:tcsxtce-0`` too: tcs-xtce 0 refused a size given as
   the packet is read that wasn't whole bytes, a feature it hadn't built
   rather than a reading, so the pin gives tcs-xtce 0's readings,
   ``right-aligned`` and ``exact-bits``, here as well. A string held as
   binary data must be whole bytes: one that isn't is refused as
   unsupported, as its text would start with part of a byte, and one
   whose size another value gives fails with ``BadSize`` where that size
   isn't.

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
   transformed data vary (it can't work it out before reading it),
   among them an ``IndirectParameterRefEntry`` that can name a
   parameter whose size isn't fixed (when each has a fixed size, it is
   placed by the size of the one it holds; a string selector, which may
   name any parameter of the mission, makes every parameter one it can
   name); and one before an ``IndirectParameterRefEntry`` located from its
   container's end, which places each parameter it may name in another
   place. Of entries with an ``IncludeCondition`` located from the next
   entry, it refuses one before an entry located from its container's
   end (it places only one entry, with those located from it, from that
   end), and one in a chain of entries located from the next entry
   (where the others are would depend on whether it is there). Where the
   next entry has an ``IncludeCondition``, so that the entry counts from
   the next entry the packet holds, tcs-xtce doesn't yet place it unless
   all of these hold, and refuses it as unsupported otherwise:

   - each entry it may count from is placed a fixed number of bits from
     its container's start, those with an ``IncludeCondition`` before
     the first without one;
   - it is the only entry in a row located from the next entry;
   - it has no ``IncludeCondition`` of its own;
   - the conditions of the entries it may count from read no value of
     it.

   XTCE sets no such limit.

Segments put together
   tcs-xtce refuses as unsupported the segments of a container that make
   up all of it but whose ``IncludeCondition`` isn't the same for all of
   them, or whose shared condition reads a value read again between
   them; and the copies, without an ``order``, of a parameter's segment
   entry whose ``RepeatEntry`` count or ``Offset`` another value gives,
   for a parameter of at most 64 bits (see Segments under `Supported
   XTCE`_). It also refuses as unsupported the segments of a container,
   its ``ContainerSegmentRefEntry`` entries, where one of them is repeated
   by a ``RepeatEntry`` whose ``Count`` or ``Offset`` is a
   ``DynamicValue`` or a ``DiscreteLookupList``: it puts a container
   back together only when it can tell, before decoding, that its
   segments hold the whole of it, and a number of copies known only from
   the packet leaves that open. Give such a ``RepeatEntry`` a
   ``FixedValue`` ``Count`` and ``Offset``. XTCE sets no such limits.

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
   inherits from its base type, which must be the same kind of type
   (see `References that name nothing`_ for what is refused as invalid
   and what as unsupported), possibly in another document (see `reading-contradictory-9`_). Its
   XML attributes, such as ``sizeInBits``, ``signed``,
   ``characterWidth``, ``oneStringValue`` and ``zeroStringValue``, are
   its own where it gives them and its base type's where it doesn't, as
   the schema lets it redefine any of them. Its elements are inherited as
   the Element Description's Tables 4-1 and 4-2 say: what it leaves out,
   or gives empty, is its base type's; what else it gives replaces its
   base type's, whole, with the attributes on it, but its enumerations,
   context alarms, context calibrators and ancillary data come before its
   base type's. It can't change its base type's data encoding, apart from
   its calibrators and transform algorithms: a data encoding it gives
   that differs from its base type's, apart from those, or that it gives
   where its base type has none, is refused, or read as ``--resolve-open
   derived-encoding`` says. A time type's ``Encoding`` is likewise its
   base type's. ``--match-implementation base-type-merge:yamcs`` inherits
   as Yamcs does instead (see `Documents written for other
   implementations`_). An integer or float argument type's
   ``ValidRangeSet``, where its base type has one too, replaces it or
   comes before it as ``--resolve-open valid-range-inheritance`` says
   (see `reading-contradictory-81`_).

   An enumeration's labels may not share a value: XTCE says its
   "values cannot be duplicated" and must not "overlap in the mappings",
   so two entries of one value, or whose ``value`` to ``maxValue`` ranges
   overlap, are invalid (see `reading-undefined-20`_). One label may have
   several entries of different values.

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

   A member may be an array, laid out packed as any member, as Yamcs
   lays it out too, though the documentation of ``MemberType`` in the
   XTCE 1.2 and 1.3 schemas says "References to an array data type is
   currently not supported" (see `reading-contradictory-77`_). With
   ``--match-implementation member-reference:yamcs``, a command's array
   may be counted by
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
   Count of 1 indicates no repetition"; `reading-contradictory-15`_),
   for segment entries as for the rest; an XTCE 1.2 document's is read
   as ``--resolve-open repeat-count-12`` says.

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
   ``0x010203`` is ``80 40 C0``: the bit order holds within each byte,
   the bytes in the order ``byteOrder`` gives (`ambiguous 2`_).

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
   ``mostSignificantByteFirst``. ``--match-implementation
   partial-byte-order:spp`` reads a ``leastSignificantByteFirst`` one as
   space_packet_parser does, and ``partial-byte-order:yamcs`` lays one out
   as C bit fields are on a little-endian machine: a 12-bit value holding
   ``0xABC`` is ``BC 0A`` (see `reading-undefined-3`_). A
   ``leastSignificantBitFirst`` value is ``partial-bit-order``'s alone,
   whatever its byte order: no reading of ``partial-byte-order`` reaches
   it. ``partial-byte-order:octet-groups`` splits
   a ``mostSignificantBitFirst`` one into groups of 8 bits from its start,
   as ``partial-bit-order:octet-groups`` does, each sent most significant
   bit first, the least significant group first: the 12-bit ``0xABC`` is
   ``BC A0``. Yamcs's layout for every little-endian value
   is that one too, whatever ``bitOrder`` says, which moves such a value off
   the bits its location gives; ``--match-implementation
   partial-byte-order:yamcs`` copies it. A value of a
   byte or less is one group, so its byte order changes nothing; a 3-bit
   ``leastSignificantBitFirst`` field holding 6 is sent as ``011``. Fields of
   different bit order may share an octet, each taking the next of its bits,
   as the Element Description has it (`undefined 2`_).

   Yamcs (5.14) and space_packet_parser (6.2) ignore ``bitOrder``, so they
   read ``leastSignificantBitFirst`` fields of more than one bit
   differently, and Yamcs reads a little-endian field that isn't whole
   bytes starting on a byte boundary differently too (see `Where XTCE
   is undefined, incomplete, ambiguous or contradictory`_). A
   ``leastSignificantBitFirst`` string or binary value is a group of 8 bits
   per byte, first bit least significant, wherever it starts, as the
   Element Description has ``bitOrder`` order the bits within each byte
   (`undefined 4`_). Whether a string's size tag takes the string's bit
   order too is left open, so by default tcs-xtce refuses such a string
   with a size tag; under ``--resolve-open string-bit-order:per-byte`` the
   tag is an integer in that bit order (more than a byte and not whole
   bytes, it is read as ``partial-bit-order`` says, refused by default).
   The demo's
   ``LsbBytes`` starts
   ``LsbName``, ``LsbBlob`` and the 4-bit size tag of ``LsbTagged`` 4 bits
   into a byte.

Calibrators
   ``PolynomialCalibrator``, ``SplineCalibrator`` and
   ``MathOperationCalibrator``, as the ``DefaultCalibrator`` of an integer
   or float encoding on a float or integer type, and a
   ``ContextCalibratorList``. An integer type held in a float encoding
   needs one: decoding calibrates the float the encoding holds and rounds
   the result to an integer, and encoding takes the integer back through
   the calibrator into the float, as an integer type in an integer
   encoding with a calibrator does (see `reading-undefined-65`_).
   Encoding a telemetry value from its engineering value needs the
   calibrator inverted, which XTCE doesn't say a tool does: by default
   it fails with ``NotInvertible``, and the raw value must be set
   instead; under
   ``--resolve-open calibrator-inverse:invert`` encoding uses the
   inverse calibrator (see `reading-undefined-158`_). Inverting works for
   polynomials of degree 1 with a non-zero slope, and for linear splines
   whose calibrated values strictly increase or decrease. Other
   calibrators are decode-only: encoding them fails with
   ``NotInvertible``. Engineering values are rounded to a raw integer as
   "Rounding to an integer" below says.

   The calibrator of an argument type, or of a parameter type in a
   ``CommandMetaData``, runs from the raw value to the engineering value,
   as above, and encoding inverts it whatever ``calibrator-inverse``
   says (`reading-contradictory-57`_). Under ``--match-implementation
   command-calibrator:yamcs`` an argument type's runs from the
   engineering value to the raw value instead, so encoding evaluates it,
   whatever its kind, and decoding inverts it, which works for the
   calibrators above and fails with ``NotInvertible`` for others. The
   assigned demo's ``SetScaled`` is read so.

   A ``PolynomialCalibrator`` term's power is its ``exponent``, whatever
   its place: terms may be left out, as for a power whose coefficient is
   0, and given in any order (`reading-contradictory-86`_). Two or more
   terms of one exponent all count, so their coefficients add;
   ``--match-implementation polynomial-terms:yamcs`` lets a later term
   replace an earlier one.

   A spline whose points aren't given in increasing order of raw value
   is refused by default, as XTCE doesn't say how it is read
   (`reading-undefined-118`_); ``--resolve-open spline-point-order:sort``
   sorts its points, and ``spline-point-order:step`` and ``step-above``
   read two at one raw value as a step. A spline's ``order`` applies to
   every segment, and a ``SplinePoint``'s own ``order`` to the segment
   that starts at it (`reading-ambiguous-6`_). A spline of order above 1
   is refused by default, as XTCE doesn't say how such a curve is drawn
   (`ambiguous 6`_), and read as below under ``--resolve-open
   spline-order:per-segment``. A segment of order 0 is
   flat at its first point; order 1 interpolates linearly; order *k*
   interpolates with the polynomial through *k* + 1 points, the segment's
   first point and those after it (or as many before it as the end of the
   points needs). Outside the points, a spline with ``extrapolate`` true
   extends the interpolation of the first or last segment
   (`reading-incomplete-8`_); with ``extrapolate`` false, decoding fails
   with ``Calibration`` (`reading-undefined-96`_). In the demo, ``Curve`` is quadratic and ``Steps``
   flat, then linear, then quadratic.

   A ``MathOperationCalibrator`` is its postfix expression, compiled into
   ordinary code in each language: ``ThisParameterOperand`` is refused,
   as the schema makes it a calibrated value, never the raw one
   (`reading-ambiguous-5`_), but under ``--match-implementation
   calibrator-this:yamcs``, which reads it as the raw value being
   calibrated, as Yamcs does; ``ValueOperand`` a constant, and
   ``ParameterInstanceRefOperand``
   another value of the packet decoded before this one (a number, an
   enumeration's value or a boolean as 1 or 0), as for a criterion; an
   absolute time only under ``--resolve-open time-operand:type-epoch``,
   and never a string, binary data, an array or an aggregate
   (`undefined 56`_). A ``ParameterInstanceRefOperand`` naming the
   parameter being calibrated, with ``useCalibratedValue="false"``, is
   its raw value, the value calibrated, as the schema says the raw value
   is named (``MathOperationCalibratorType``); naming its calibrated
   value, as ``useCalibratedValue`` does when it isn't given, is
   `ambiguous 23`_. One naming another parameter with
   ``useCalibratedValue="false"`` is that parameter's raw value, which
   decoding and encoding keep beside its engineering value where a
   calibrator makes the two differ, as for a comparison of it (XTCE 1.3
   schema, ``MathOperationCalibratorType``: "If the raw value is needed,
   specify it explicitly using ParameterInstanceRefOperand"; CCSDS
   660.1-G-2, 3.4.4). No ``MathOperationCalibrator`` is inverted for
   encoding, as XTCE doesn't say how to invert one: packing a value it
   calibrates from its engineering value fails with ``NotInvertible``,
   and its raw value must be set instead (see `reading-undefined-151`_).
   An operand naming a value the packet decodes after
   the one calibrated has no value yet, and is refused (`undefined
   85`_). Every
   operator is supported, with the operands from the bottom of the stack
   first:

   * ``+ - * /``, ``%`` (the modulo, with the sign of the divisor under
     ``--resolve-open modulo-sign:floored``, of the dividend under
     ``modulo-sign:truncated``, and never below zero under
     ``modulo-sign:euclidean``; see `reading-contradictory-30`_),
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
   resolves. Encoding evaluates the same criteria on the packet's fields
   and inverts the calibrator they pick, failing with ``NotInvertible``
   only if that one can't be inverted, or, for a telemetry type under
   ``--resolve-open calibrator-inverse:reject``, the default, wherever
   they pick one: where they pick none, the value is packed as it is. In
   the demo, ``Calibrated`` picks by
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
   ``OutOfRange`` outside it: a range that applies to the raw value
   (``validRangeAppliesToCalibrated="false"``), or the range of a type
   with no calibrator, whose raw value is its engineering value, is
   checked when the value is set; a range that applies to the calibrated
   value (the attribute left out or ``true``) is checked when the packet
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
   value through a calibrator, decoded into an integer type, whatever its
   encoding, or encoded through the inverse calibrator into an integer
   encoding, is rounded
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
   ``ValidRange`` where it applies to the raw value.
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
   ``ValidRangeSet``) applies to the calibrated value, unless it has
   ``validRangeAppliesToCalibrated="false"``, and a size or count taken
   from it is bounded through the calibrator. With ``false`` it applies
   to the raw value instead: decoding checks the raw value read, and
   encoding the raw value the inverted calibrator gives, rounded as an
   integer encoding rounds it (see `reading-contradictory-35`_).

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
     NUL character and zeros. In UTF-16 and UTF-32 its NUL is a zero code
     unit (two bytes in UTF-16, four in UTF-32; `reading-ambiguous-108`_).
     Under either, a longer one fails with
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
   ``size-tag-unit:characters``. The tag and terminator count in a fixed
   size always, and in ``maxSizeInBits`` under
   ``string-size-includes:counted-in``, or beyond it under
   ``string-size-includes:counted-apart`` (see `reading-undefined-12`_). The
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

   A ``SizeRangeInCharacters`` gives the least and most Unicode code
   point each of a value's characters may have, restricting the
   character set (see `contradictory 8`_). A ``restrictionPattern`` is
   a regular expression a part of the value must match, as the Element
   Description's examples have it, in the syntax of a string alarm's
   ``matchPattern``; one outside that syntax is refused (see
   `reading-undefined-18`_).

Booleans
   An ``IntegerDataEncoding`` (zero is false, anything else true), or a
   ``StringDataEncoding`` in any of the layouts above, which holds
   ``oneStringValue`` or ``zeroStringValue`` (``True`` and ``False`` by
   default, the schema's: see `reading-contradictory-39`_). Encoding writes
   the string for the value. Decoding fails with ``OutOfRange`` for any other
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

   A negative ``SizeInBits``, ``-1`` among them, is refused as invalid:
   the schema allows it, as a ``FixedValue`` is any ``xs:long``, but the
   size is the number of bits the value occupies, which can't be
   negative (`reading-undefined-52`_). Yamcs gives ``-1`` a meaning (see
   `Extensions to XTCE in other implementations
   <xtce-extensions.html>`__), which ``--match-implementation
   negative-size:yamcs`` copies (see `Matching other implementations:
   --match-implementation`_).

Times
   ``AbsoluteTime`` and ``RelativeTime`` types with an integer or float
   ``Encoding`` are seconds, as doubles: the encoding's raw value,
   calibrated if it has a calibrator, then ``scale * value + offset`` in
   the ``Encoding``'s ``units``, converted to seconds. Every unit is
   supported but months and years, whose length XTCE leaves to the
   system: ``--resolve-open calendar-units:mean`` takes the Gregorian
   calendar's mean month (2,629,746 seconds) and year (365.2425 days),
   and they are refused by default (see `reading-incomplete-4`_).
   Encoding inverts the whole chain: the scale and offset always, and a
   telemetry type's calibrator only under ``--resolve-open
   calibrator-inverse:invert`` (see `reading-undefined-158`_), which then
   needs an invertible one, as for other values. A time's value is a double,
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
   seconds. A value set with ``Store.set``, or holding its
   initialValue, has no raw value until a packet holding it is unpacked
   into the store, as a calibrated value set so has none: ``get_raw``
   says so (Rust's ``RawValue::NotYetEncoded``, C's
   ``XTCE_DYN_RAW_NOT_YET_ENCODED``, Python's ``NOT_YET_ENCODED``),
   rather than give its seconds or its engineering value, as tcs-xtce
   0.8.2 and earlier did. Those versions also gave a time with no
   ``units``, ``scale``, ``offset`` or calibrator its seconds as its raw
   value. Generated code keeps no time's raw value, as it keeps no
   other's, beyond those that alarms and validity conditions compare
   (see Criteria, below).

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
   see, and XTCE leaves unsaid which packet must follow and what happens
   when another does: it is refused by default, and under
   ``--resolve-open next-container:direct-only`` decoding its base never
   picks it, so decode it directly (see `reading-contradictory-18`_).
   Including an abstract container that others derive from (dynamic
   container matching) includes the abstract container's entries and
   then those of every concrete container derived from it whose
   ``RestrictionCriteria`` hold, laid over one another, as the Element
   Description says, or the abstract one's alone when none does (see
   `reading-contradictory-22`_). A concrete container is included as
   itself. A derived container's own ``SizeInBits`` is its extent, the
   containers ending at the furthest (`reading-incomplete-41`_); where
   its entries may run past its size, that is ``--resolve-open
   union-size``'s reading, refused by default.
   A size where the abstract container, or one it derives from, has a
   ``SizeInBits`` too is refused as unsupported.

   A ``BinaryEncoding`` with a ``SizeInBits`` makes a telemetry container,
   whether a packet (with its base containers' entries) or an included
   one, occupy that many bits: a ``FixedValue``, or a ``DynamicValue``
   another field gives. It is padded with zeros after its entries; when
   their size varies, decoding and encoding fail with ``BadSize`` if they
   go past it. The demo's ``Framed`` includes containers of both kinds.
   So is each copy of a repeated container, by its own entries, whose
   size may vary from copy to copy. Entries that overlap (see
   `reading-undefined-8`_) don't change where the size is measured
   from, and the padding follows the furthest bit they reach, leaving
   the bits of an earlier entry that a later one didn't overwrite as
   they are.
   A derived container's own ``SizeInBits`` counts its own entries only,
   not those it inherits, as the Element Description's example of a
   command has it (9.3.2.5, p. 9-7): the size is measured from the start
   of its own entries, where its ``containerEnd`` is measured from too,
   its ``containerStart`` still being the start of the packet, or of the
   included container (`reading-ambiguous-9`_). A container with no base
   counts all its entries. A derived container without a
   ``BinaryEncoding`` has its base container's, as the Element
   Description's Table 4-19 says ("otherwise, child gets parent's
   content if specified"), and what that size counts is refused by
   default; ``--resolve-open inherited-size`` reads it: as its own
   entries' (``inherit-literally``), as nothing (``not-inherited``), or
   as the whole packet, the bases' entries too (``whole-packet``, which
   tcs-xtce 0 read, and which, as it did, gives a repeated copy and a
   container a command includes or extends no size, neither being a
   packet, nor a meta-command's ``CommandContainer``, as tcs-xtce 0 gave
   it none). A concrete container that others derive from is
   padded to its own size when it is the packet, no derived container
   matching. Entries that may run past a size are read as
   ``--resolve-open size-overrun`` says (`reading-incomplete-36`_).

Error detection
   The ``ErrorDetectCorrect`` of a container's ``BinaryEncoding`` (of a
   sequence container, whether a packet, a base container or an included
   one, or of a command container): every ``CRC``, ``Checksum``, ``XOR``
   and ``Parity`` whose ``parameterRef`` names the field that holds its
   value. One without a ``parameterRef`` is refused as unsupported by
   default, as no XTCE document says which field then holds its value
   (`reading-undefined-104`_); ``--resolve-open check-location:ignore``
   leaves it out, with a warning. A document converted from XTCE 1.2,
   which had no ``parameterRef``, needs one added for the check to be
   made. Decoding computes the check and fails with ``BadChecksum`` if the
   field differs. Encoding computes the field, as the field holds the
   check (`reading-undefined-93`_): it is not a field of the generated
   struct, and encoding computes it once the packet is written; the
   run-time codec refuses a value the program sets that differs from the
   one computed. It must be an uncalibrated
   unsigned binary integer, big or little endian in whole bytes, or, with
   ``--resolve-open check-field:raw-bits``, any value on an
   ``IntegerDataEncoding`` most significant bit first, whose raw bits hold
   the check (`undefined 75`_); nothing may take a size from it, and
   only ``--resolve-open check-criteria:computed`` lets a criterion read it
   (`undefined 31`_). A value wider or narrower than its field (a 16-bit
   CRC in an 8-bit field, say) is refused, since XTCE doesn't say how it
   would fit, unless ``--resolve-open check-size:low-bits`` holds its low
   bits in the field (`undefined 26`_). A parity bit needs 1 bit, and a
   ``custom`` checksum's size is the application's.
   For a check in a base container, the field may be in that container
   or a derived one.

   The bits a value covers, as ``--resolve-open check-span:to-field`` reads them
   (by default refused where the readings differ; see `reading-undefined-25`_):
   with ``reference="start"`` (the default), from ``bitsFromReference`` bits
   after the start of the container to its field, or to the end of the container
   if the field comes before them; with ``reference="end"``, from the start of
   the container to ``bitsFromReference`` bits before its end, as for a checksum
   in the container's last bits. Under ``check-span:exclude-field`` they run
   instead to the end of the container, from ``bitsFromReference`` bits after
   its start with ``reference="start"`` and from its start with
   ``reference="end"``, leaving out the field's own bits. The container's start
   and end are those of the packet for a packet or base container (the packet
   ends with its last byte), and those of the included entries for an included
   container. A base container of a container included once covers that
   container as it would cover a packet extending it: from the included
   container's start, as ``SumBase``'s check covers ``SumKid`` in the assigned
   demo's ``HoldSum``. A derived container's own check, where the container has
   no transform algorithms and inherits at least one entry from its bases,
   covers the packet or command, or the included container, from its start,
   inherited entries too, as the Element Description has it
   (`reading-undefined-159`_). A base container's check that runs into a derived
   container's entries transformed on their own is read as ``--resolve-open
   transform-check`` says (see Transform algorithms below, and
   `reading-undefined-27`_). Values are computed in the order of their fields,
   so a value may cover the fields of those before it, as in the demo's
   ``Checked``. Where a container has several checks and one's bits hold
   another's field, the order is as ``--resolve-open check-order`` says (by
   default refused where the readings would differ; see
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

   A checksum field split into ``ParameterSegmentRefEntry`` segments is refused
   by default, as XTCE doesn't say which of its places the covered bits run up
   to (`undefined 83`_). Under ``--resolve-open segmented-check:first-segment``
   the check covers the bits up to its first segment, and encoding writes the
   value, assembled as for any segmented value (its first segment holding its
   first encoded bits, and little-endian as its encoding says), into each
   segment (see `reading-undefined-83`_ and `Limitations`_). The assigned demo's
   ``SplitSum`` and ``SplitLe`` split ``SpS`` and ``SlS`` around ``SpY``.

   A check in a repeated container -- the container's own, one of its base
   containers', or that of a container it includes -- is checked in each copy on
   its own (`reading-undefined-31`_): decoding checks it once the copy is read,
   and encoding computes it once the copy is written. The container's own and
   its bases' checks cover the copy, from its start to its end after any
   padding, and before its transform if it has one (see
   `reading-undefined-27`_); an included container's cover that container. The
   field is then a member of the copy, which encoding fills in and decoding
   checks. A checksum field with a ``RepeatEntry`` is refused, with no other
   reading (`reading-undefined-31`_).

   The algorithms, all over the covered bits taken most significant bit
   first:

   * ``CRC``: the ``width``-bit CRC (1 to 64) of ``Polynomial`` (without
     its top bit, as XTCE writes it), starting from ``InitRemainder`` and
     ending XORed with ``FinalXOR``; a bit set above the width in any of
     them is refused, but for the ``Polynomial``'s top term, bit
     ``width``, which ``--resolve-open crc-parameter-bits:full-polynomial``
     drops (`reading-incomplete-26`_). With ``reflectData`` each byte is
     taken least significant bit first, or the data is taken as
     little-endian words, once ``--resolve-open data-reflect`` says which
     (see `ambiguous 11`_ and `incomplete 23`_), and with
     ``reflectRemainder`` the remainder is reflected before the final
     XOR, as in the usual model of CRCs (so CRC-32 is width 32,
     ``04C11DB7``, ``FFFFFFFF`` both ways and both reflections), once
     ``--resolve-open remainder-reflect`` says so: see `ambiguous 109`_.
     ``direction="leastSignificantBitFirst"`` reflects the data too (both
     together cancel, unless ``--resolve-open crc-direction`` says
     otherwise: see `undefined 51`_; with little-endian data,
     ``data-reflect-direction`` says how it goes with the byte order).
   * ``Checksum``: XTCE names its algorithms without defining them.
     tcs-xtce offers a reading of a name only where a published standard
     or a reference implementation defines it, and refuses the rest:
     ``sum8``, ``sum16``, ``sum24`` and ``sum32`` under ``checksum-sum``
     (`reading-incomplete-24`_); ``unix_sum`` under
     ``checksum-unix-sum`` (`reading-ambiguous-115`_); ``fletcher16``
     and ``fletcher32`` under ``checksum-fletcher``, which refuses
     ``fletcher4`` and ``fletcher8`` (`reading-incomplete-25`_); and
     ``adler32``, Adler-32 as RFC 1950 defines it. The check digits
     ``luhn``, ``verhoeff`` and ``damm`` are refused
     (`reading-undefined-141`_). Each takes the bits in octets, and bits
     that aren't whole octets are refused (`reading-undefined-142`_).
     ``custom`` is the application's function (see Custom algorithms).
     ``hashSizeInBits`` changes nothing.
   * ``XOR``: the exclusive or of the words the size of the field.
   * ``Parity``: the bit that makes the number of one bits even
     (``Even``) or odd (``Odd``), with the field's bit.

   XTCE's names aren't those of any one tool. The checksum program
   Jacksum computes some of them under names of its own: its "sum" of 8
   to 32 bits is ``sum8`` to ``sum32`` under ``checksum-sum:octets``;
   its "sum (BSD Unix)", "sum (System V Unix)" and "sum (Minix)" are
   readings of ``unix_sum``, "sum (BSD Unix)" ``checksum-unix-sum:bsd``
   and "sum (System V Unix)" ``checksum-unix-sum:sysv``, while "sum
   (Minix)" computes the same value as "sum (BSD Unix)" and prints it
   differently; its "Fletcher's Checksum" is ``fletcher16`` under
   ``checksum-fletcher:b-first``; and its "Adler-32" is ``adler32``. It
   has none of ``fletcher4``, ``fletcher8``, ``fletcher32``, ``luhn``,
   ``verhoeff`` and ``damm`` (Jacksum's list of algorithms,
   ``docs/ALGORITHMS.md`` in its source repository, and its source).
   The demo's ``Checked`` packet has one of most kinds, and an included
   ``Block`` with its own check, CRC-8/SMBUS; its ``Send`` command has a
   4-bit CRC, CRC-4/INTERLAKEN.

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
   binary data) and, for integers, of the same type (`undefined 79`_).
   ``--resolve-open compare-kinds:same-kind`` also compares two integers
   of different types, by value, so a signed integer may be compared
   with an unsigned one; ``compare-kinds:numeric`` does so too, and
   compares an integer with a float. In the demo, read with
   ``same-kind``,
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
   an ``xs:integer`` in base 10, and one with a ``0x``, ``0o`` or ``0b``
   prefix is invalid in XTCE 1.3, as in an ``initialValue``; an XTCE 1.2
   document's comparison may have one, read as
   ``--resolve-open integer-prefix-12`` says as the document is
   converted (see `reading-contradictory-46`_); a float an ``xs:double`` in XML
   Schema 1.0's form (``1.5``, ``-.5E1``, ``7.``, ``INF``, ``-INF``,
   ``NaN``), with only XML's space, tab, carriage return and line feed
   around it, as for every number (``+INF``, which XML Schema 1.1
   added, and Python's ``inf``, ``nan`` and ``1_000`` are refused, and
   one too large for a double is read as `reading-undefined-99`_ says);
   an enumeration one of its labels, or, as the Green Book's examples have
   it, one of
   its values (any other number is refused); a boolean ``true``,
   ``false``, ``1`` or ``0``, an ``xs:boolean``, which is how the schema
   writes one there, and in a boolean type's own ``initialValue`` its
   ``oneStringValue`` or ``zeroStringValue`` (see
   `reading-ambiguous-8`_); a relative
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

   A condition reading a value that an entry before it holds, which the
   packet may leave out, is refused unless ``--resolve-open
   left-out-read`` says what it reads (`undefined 37`_): ``absent``
   reads it as absent, and ``last-value`` reads the current value
   table's value, in the run-time codec only. A comparison of a value
   that may be absent, with a constant or with another value of the
   packet, is refused unless ``--resolve-open absent-compare`` says how
   (`undefined 34`_). Under
   ``absent-compare:absent-lowest``, as with C++'s ``std::optional``, an
   absent value is below every value: it is ``!=``, ``<`` and ``<=`` any
   constant, and not ``==``, ``>`` or ``>=`` it; under
   ``absent-compare:false`` every comparison with it is false.
   ``Compared``'s ``CmpFive`` is included when ``CmpOpt`` is present and
   5, and ``CmpNotFive`` otherwise, as the demo reads it with
   ``left-out-read:absent`` and ``absent-compare:absent-lowest``. Values
   that may be absent can't be used by a calibrator. Only a plain ``==``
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
   entries before it. Decoding moves there, back from the end of the
   data, and treats the bits after it as the packet's; encoding writes
   it after the previous entry, moved on by the fewest zero bits that
   end the packet on a byte boundary, then the offset's bits as zeros,
   so that decoding finds it there again. Bits that the decoded packet
   had before it are left out, as gaps are. In a packet too short for
   it and the entries before it, the place lies over their bits. Where
   the distance and the entry's size are fixed, ``--resolve-open
   overlap`` decides (`undefined 8`_): ``reject`` refuses the document,
   as the packet's end, known only from the data, can't rule that out
   unless nothing is placed before the entry; ``overwrite`` reads those
   bits again; ``runtime-error`` fails with ``BadPosition``. Where a
   value gives the distance or the entry's size, ``overlap`` doesn't
   cover the place (the user's decision, 2026-12-27), as it doesn't
   where a value counts the copies of a repeated entry ending a fixed
   distance from the end (the user's decision, 2026-12-31): decoding
   fails with ``BadPosition`` under every reading of it, and no reading
   refuses the document for it. A gap it leaves before it, and the bits
   after it, are bits no entry occupies, which ``--resolve-open
   unused-bits`` decides (`undefined 6`_). The demo's ``EndGap`` places
   ``GapMid`` and ``GapLast`` ``GapLen`` bytes before the ends of the
   32-bit ``GapTray`` and of the packet, ``GapLast`` only when
   ``GapFirst`` isn't 255.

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
   ``end-not-last:fit`` lets entries follow one located from the end of
   a packet whose size varies. An entry whose size only decoding it
   tells, located from an end, is refused (`reading-undefined-28`_).

   An entry whose size other values give, located from an end, ends
   there all the same: decoding and encoding work out its size from those
   values first, and fail with ``BadPosition`` if it would start before
   the previous entry's end, even in a container of fixed size. The
   demo's ``VaryEnd`` packet ends the 64-bit ``VaryBlock`` with
   ``VaryCount`` 4-bit segments of the 100-bit ``VarySeg``, 4 bits
   apart; ends the ``VaryBoxLen``-byte ``VaryBox`` with ``VaryBytes``,
   ``VaryBytesLen`` bytes; and ends ``VaryText``, ``VaryTextLen`` bytes,
   a byte before the end of the packet.

   A ``nextEntry`` location puts the end of the entry that many bits
   before the start of the entry after it in the same entry list: a
   ``FixedValue``, or a ``DynamicValue`` or ``DiscreteLookupList`` that
   values decoded before it give. When that entry is located from its
   container's start or end, this one goes back from there by the
   distance and its size: a fixed one, or one that values decoded before
   it give. Where values give the distance or the size, a start before
   the previous entry's end fails with ``BadPosition`` under every
   reading of ``--resolve-open overlap``, which doesn't cover such a
   start (`undefined 8`_; the user's decision, 2026-12-30), and the
   document isn't refused for it, nor for the place of the entry after
   it, which starts no earlier than this one ends. Before an entry located from the end of a packet whose
   size varies, encoding writes it after the entry before it, then the
   distance's bits as zeros. Several entries in a row located from the
   next entry go back, one after another, from the first entry after them
   located otherwise. An entry with an ``IncludeCondition`` is placed
   this way when its condition holds; when it doesn't, the entry isn't
   there (the XTCE 1.3 schema's ``IncludeCondition``, line 687), nor is
   its distance: the entry after it is placed as though it weren't in
   the list. Where the next entry has an ``IncludeCondition`` instead,
   and the packet leaves it out, the location counts from the next entry
   the packet holds: the schema's annotation of ``IncludeCondition``
   says that then "it is as if the entry does not exist" (XTCE 1.2
   schema, line 652; XTCE 1.3 schema, line 689). Where the packet holds
   none of the entries after it with an ``IncludeCondition``, it counts
   from the first after them without one. tcs-xtce 0.8.1 and earlier
   counted from where the left-out entry would have been; the
   Limitations say which such layouts tcs-xtce doesn't yet place. The
   next entry must have a fixed address: one placed from
   its container's start or end, or, through a chain of entries located
   from the next entry, the first after them placed so. One that follows
   on from the entry before it, with no location or a ``previousEntry``
   one, gives nothing fixed to count back from, and the document is
   refused, as CCSDS 660.1-G-2 5.3.2.2.5 (p. 5-5) says ``nextEntry``
   "needs to be used in conjunction with a fixed address" (the
   specification and schema leave the point open, and the Green Book
   settles it). tcs-xtce 0.8.1 and earlier read the distance there as the
   gap between the two, which contradicts the Green Book. In
   ``tests/mission/next-entry.xtce``, ``NextBack`` ends ``NbA`` ``NbN``
   bits before ``NbB``, and ``NextPair`` ends
   ``NpBox``, of
   ``NpA`` and binary data that ``NpN`` sizes, a byte before ``NpB``,
   the packet's last byte; ``NextIndirect`` ends its
   ``IndirectParameterRefEntry``, ``NiA`` or ``NiB`` as ``NiSel`` names,
   both 8 bits, a byte before ``NiZ``; and ``NextSized`` ends its
   ``IndirectParameterRefEntry``, ``NsX``, ``NsQ``, ``NsP`` or ``NsY``
   as ``NsSel`` names, of 8, 7, 1 and 4 bits, ``NsD`` bits before
   ``NsZ``. An ``IndirectParameterRefEntry`` goes back by the fixed size
   of the parameter it names, worked out once the value that names it is
   read; where that size and the distance would start it before the end
   of the entry before it, decoding and encoding fail with
   ``BadPosition``, as for any start that values give (``overlap`` does
   not cover it). One that can name a parameter whose size isn't fixed
   is refused. An entry whose size only decoding it tells, such as
   a terminated string, has no start to go back to (`undefined 55`_),
   and is refused, unless ``--resolve-open
   next-self-sized:after-previous`` reads it after the entry before it,
   where it must end the offset's bits before the next entry starts. As
   XTCE 1.2 and 1.3 propose ``nextEntry`` for deprecation and say it
   "should be avoided", a container that uses it draws a warning. The
   demo's ``Tail`` packet has ``TailSum`` a byte before the end of a
   packet whose size varies.

   An entry with a ``RepeatEntry`` whose count may be above 1 (a fixed
   count above 1, or one a value gives), located from its container's end
   or from the next entry, ends its run of copies there, with the gaps
   between them, as a value of an array type ends, which is what the
   paragraphs above describe; the Element Description treats the copies
   as one unit (`reading-undefined-177`_). The demo reads its
   ``EndSegBlock``, ``EndSegs`` and ``VaryBlock`` so.

   ``containerStart`` is the start of the
   packet for inherited entries, and the inclusion point for entries of
   an included container. That follows the annotation of
   ``LocationInContainerInBits`` in ``SequenceEntryType`` and
   ``ArgumentSequenceEntryType`` (XTCE 1.3 schema, lines 679 and 716;
   XTCE 1.2 schema, lines 642 and 679): a container's bit 0 counts the
   bits its inherited containers take, while an included container's
   entries are placed from where the container that includes it puts
   it, "as opposed to inherited". A ``FixedValue`` offset may be negative,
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
   arguments and assignments (`reading-contradictory-25`_);
   ``--match-implementation command-container-base:yamcs`` makes it
   extend the base meta-command's container anyway, as Yamcs does. A
   ``BaseMetaCommand`` with no ``ArgumentAssignmentList`` assigns none
   of its base's arguments (see `reading-contradictory-24`_). A
   meta-command with a ``BaseMetaCommand`` and no ``CommandContainer``
   is its base's container. The container
   may hold ``ArgumentRefEntry``, ``ArrayArgumentRefEntry``,
   ``ParameterRefEntry``, ``ArrayParameterRefEntry`` and
   ``FixedValueEntry`` (of any size; as XTCE says, a value larger than
   its size has its most significant unnecessary bits dropped, so ``A5``
   in 4 bits is ``5``), with ``IncludeCondition`` as in telemetry. Argument assignments act like ``==`` restriction criteria:
   they fix the value when encoding and select the command when decoding.
   An assignment holds for the commands derived from the one that makes
   it, unless one of them assigns the same argument: as the Green Book's
   Table 4-20 says, the derived command's assignment then replaces it.
   An ``ArgumentAssignment``'s ``argumentName`` may name an element or
   member of an argument rather than the whole of it -- ``x[0]``,
   ``x.m``, ``x[1][2].m`` -- as the schema's
   ``ExpandedNameReferenceNoPathType`` allows: an array's indexes in the
   order of its type's ``DimensionList``, one for each dimension, each
   from its ``StartingIndex`` to its ``EndingIndex``, and an aggregate's
   members by name. The assignments of one ``ArgumentAssignmentList`` to
   the parts of an argument must together give every element and member
   of it, each part one whose value an ``argumentValue`` can give
   (neither an array nor an aggregate); they then fix the argument
   whole, as an assignment to it would, and decoding checks each part.
   Where an ``ArrayArgumentRefEntry``'s ``DimensionList`` places part of
   the argument, the packet holds the elements it places. A reference to
   a part the argument hasn't is refused: too few indexes, an index
   into a value that isn't an array, or a member of one that isn't an
   aggregate as invalid; a member its aggregate type hasn't, or an index
   outside its array type's, as unsupported, since no validation rule of
   XTCE forbids them (see `References that name nothing`_). These are
   refused as not yet
   supported, naming the case: an argument assigned only in part, the
   rest left to the program (see `Not implemented`_); an element of an
   array whose size or layout another value gives; an argument assigned
   both whole and by parts in one list; parts of an argument assigned in
   more than one meta-command of a chain, or the argument whole in one
   and by parts in another; a part named in a ``BlockMetaCommand``
   step's ``ArgumentAssignmentList``; and, under ``--resolve-open
   included-assignment:fixed``, an argument assigned by parts in a
   container included repeated. A verifier's or a transmission
   constraint's ``ArgumentRestrictionList`` may name a part too: it is
   checked the same way, and reported as written.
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
   that extends a meta-command's ``CommandContainer`` is refused, that
   container being private to its meta-command (see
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
   included container, as in telemetry: a base meta-command's
   ``CommandContainer``, and a container a ``CommandContainer`` extends,
   is padded to its size only where it is itself the packet, not in its
   part of a command that extends it (``--resolve-open
   base-size-pads``), and a ``CommandContainer`` without a
   ``BinaryEncoding`` has the size of the container it extends, read as
   ``--resolve-open inherited-size`` says, with none under
   ``whole-packet``, the ``tcsxtce-0`` pin, as tcs-xtce 0 gave it none
   (`reading-ambiguous-9`_). The
   demo's ``Stamp`` includes
   ``Trailer``, which extends ``TrailerBase`` with a ``TrailerKind`` of
   7, which encoding writes, and is padded to 16 bytes, its
   ``SizeInBits`` of 72 counting its own entries, after the 7 bytes its
   base gives (`reading-ambiguous-9`_). A repeated container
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

   A ``CommandContainer`` may extend another meta-command's only where
   that meta-command is its ``BaseMetaCommand``: anywhere else it is
   refused, as the container is private to its meta-command (see
   `reading-undefined-73`_).
   A ``CommandContainer`` of a meta-command with a ``BaseMetaCommand``
   that extends another meta-command's container than its
   ``BaseMetaCommand``'s is refused; one that extends a container of a
   ``CommandContainerSet`` or of telemetry is refused unless
   ``--resolve-open command-base-other:named`` takes the container it
   names as its only base (see `reading-contradictory-80`_).
   That reading, and the way a ``CommandContainer`` without a
   ``BaseContainer`` is read, hold for an included meta-command's
   container as for a command's own.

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
   `reading-contradictory-66`_); a ``CheckWindow`` without
   ``timeToStartChecking`` is read as ``--resolve-open
   check-window-start`` says (see `reading-undefined-144`_).
   ``Mission::significance`` gives each significance in force, as the
   Element Description's Table 4-20 says: the meta-command's own
   ``DefaultSignificance``, else its nearest base's (a base's that its
   own overrides isn't given), then each ``ContextSignificance`` along
   the chain of base meta-commands, its own first; each with its
   context's condition, ``reasonForWarning`` (``None`` when
   not given, which the schemas give no default, told from one given
   empty), ``consequenceLevel`` (see `reading-contradictory-63`_) and
   the SpaceSystem at risk (see `reading-undefined-54`_); whether it
   must be confirmed is the commanding system's choice (see
   `reading-contradictory-91`_),
   ``Mission::default_significance`` the one that holds by default, the
   meta-command's own or its nearest base's, which
   ``Mission::default_significances`` gives too (see
   `reading-incomplete-27`_). A comparison's value is given as
   written, after checking that it fits the parameter's type; a
   duration as described in Durations below. A parameter, container or
   SpaceSystem named that doesn't exist, a value that doesn't fit, a
   positive ``instance`` (a value yet to come), a negative one unless
   ``--resolve-open instance-zero:last`` lets it be reported as written
   (`reading-undefined-90`_), or a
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
   ``timeOut`` and ``suspendable``, and whether the command is held until
   the condition is true or while it is (see
   `reading-contradictory-64`_), each base's before its own, the
   furthest base's first (see `reading-contradictory-90`_);
   ``Mission::interlock`` the ``Interlock`` of the command or its
   nearest base, with the SpaceSystem it holds back (see
   `reading-undefined-58`_), the stage to wait for, the percentage and
   ``suspendable``; ``Mission::parameters_to_set`` each parameter to set
   (one whose ``readOnly`` is true is refused, see
   `reading-incomplete-28`_),
   with its ``NewValue``, checked against the parameter's type, or its
   ``Derivation``'s postfix items, which must be numbers as a
   ``MathOperation``'s are (see `reading-undefined-56`_), its stage
   (see `reading-contradictory-75`_), for one at ``failed``, when it is
   set, as ``--resolve-open set-on-failed`` and
   ``set-on-failed-unverified`` read it (see `reading-undefined-154`_
   and `reading-undefined-155`_), and whether the program is to check
   the parameter's alarm when it sets the value, as ``--resolve-open
   command-alarm-check`` reads XTCE (see `reading-undefined-153`_); and
   ``Mission::alarm_suspensions`` each parameter whose alarms it
   suspends, with the ``suspenseTime`` and the stage that starts it (see
   `reading-undefined-57`_). An ``Interlock``, an alarm suspension or a
   parameter to set that waits for a stage none of the meta-command's
   verifiers checks is refused unless ``--resolve-open
   stage-without-verifier:assumed`` reads the stage as reached when the
   stage before it is, but for the alarm suspensions and parameters to
   set of a meta-command with no verifiers at all, which the Element
   Description settles: its suspensions start at its release, and its
   parameters to set are made then too, every stage being taken as
   reached from release; and but for a parameter to set at
   ``complete`` of a meta-command with verifiers but no
   ``CompleteVerifier``, which the schema settles: it is set once all
   the command's verifiers have passed. On a meta-command whose only
   verifiers are ``FailedVerifier`` elements, ``--resolve-open
   stage-without-verifier:failed-windows-close`` reads a wait for
   ``complete``, whether a parameter to set, an ``Interlock`` or an
   alarm suspension, as reached once every ``FailedVerifier``'s check
   window has closed without its condition holding; if one holds, the
   command failed, the parameter isn't set, the ``Interlock`` is never
   released and the suspension ends. A
   meta-command with no verifiers at all has its ``Interlock`` refused
   like any other, and under
   ``assumed`` is released when the command is; tcs-xtce 0.8.1 and
   earlier read it so, as they read every such wait (see
   `reading-incomplete-12`_). Where every
   verifier of an ``Interlock``'s, alarm suspension's or
   ``ParameterToSet``'s stage, or every
   ``FailedVerifier`` of a command
   with a parameter to set at ``failed``, has an
   ``ArgumentRestrictionList``, the command is refused unless
   ``--resolve-open verifier-restricted:present-always`` counts the
   verifier as present (see `reading-undefined-156`_); an ``Interlock``
   or an alarm suspension waiting for such a stage, or a
   ``ParameterToSet`` made at it, is then still refused, as
   ``--resolve-open restricted-stage-empty:reject`` reads it, since
   XTCE doesn't say what the wait does, or whether the parameter is
   set, when the command is sent with values every such verifier leaves
   out (see `reading-undefined-157`_). So such a document, which
   tcs-xtce 0.8.1 read, is refused under every option, ``all:tcsxtce-0``
   included, until that point's other readings are built. A
   ``verificationProgressPercentage`` given with a stage other than
   ``queued`` or ``executing``, which the schema says it doesn't apply
   to, has no effect: the ``Interlock`` is reported without it, with a
   warning (see `reading-contradictory-67`_); one with
   ``queued`` is refused, as a queued command has no progress to
   measure (see `reading-contradictory-93`_).
   The C
   and Python bridges give the same.

Durations
   A ``CheckWindow``'s ``timeToStartChecking`` (``PT0S`` where it has
   none, under ``--resolve-open check-window-start:window-origin``) and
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
   seconds or more: such a duration is refused, never rounded. A
   negative ``timeOut`` or ``suspenseTime``, other than a negative zero,
   is refused as unsupported (see `reading-incomplete-37`_). The C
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
   by default. A step's value for an argument an ``ArgumentAssignment``
   fixes, which ``--resolve-open block-step-override:step`` allows, is the
   value ``Mission::pack_block`` sends for that step (see
   `reading-undefined-60`_). A ``MetaCommandRef`` gives the meta-command it names a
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
   none of them must have one, each at least 1, see
   `reading-contradictory-20`_) or else in the order they come, decoded as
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
   ``IncludeCondition`` that don't hold all of it.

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

   When every one of the segments has the same ``IncludeCondition``
   (written alike), a single segment of the whole container among them,
   the container is put back together under that one condition: its
   parameters are there when it holds and absent when it doesn't. The
   condition must read only values that come before the first segment,
   so that it holds for all the segments or for none; one that reads a
   value read again between them is refused as unsupported.

   A container is put together so only when its size is fixed and it
   holds parameters of fixed size that are always there,
   ``FixedValueEntry`` entries and padding, one after another, with any
   ``FixedValueEntry`` within one segment and any parameter split
   between segments at most 64 bits. Other segments that make up the
   whole container are refused as unsupported, saying why: those of a
   container with other entries; those whose ``IncludeCondition`` isn't
   the same for all of them, some having one and others none, or two
   having different ones (what such a container holds when one segment
   is there and another isn't, XTCE doesn't say); those repeated as many
   times as a value says; and those adding up to two copies of the
   container or more. So are the segments of a container
   whose size is known only when it is decoded, as which of its bits
   each segment holds can't be told. Segments that add up to more than
   their container, but less than two copies of it, are refused by
   default (``--resolve-open container-segment-bits:reject``), as XTCE
   doesn't say which of them is left short; ``first-bits`` leaves the
   last short and ``last-bits`` the first, and the short segment takes
   only the bits of the container it holds, down to none: cut to no
   bits, it holds none of the container and takes no bits of the packet.
   Segments with more bits over than the short segment has, so that
   another would be short too, are refused as unsupported under either
   reading (see `reading-ambiguous-20`_).

   XTCE's segments may also be spread over several packets, which a
   packet codec can't put together. So a segment of a parameter that the
   entry list doesn't complete (or that varies in size, or has more than
   64 bits, or has an ``IncludeCondition`` and doesn't hold all of it
   with its entry's other copies), a segment of a container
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

   A segment entry repeated a fixed number of times is that many
   segments, so they can still make up a value: without an ``order``,
   its copies are successive segments of the value in packet order (the
   schema's annotation of ``ParameterSegmentRefEntryType`` has
   "parameter segments happen sequentially in time", XTCE 1.3 schema,
   line 631), and the bits of an ``Offset`` between them aren't the
   value's. The copies of one entry with an ``IncludeCondition`` that
   hold all of the value, as one such segment of the whole value does,
   make it up under that condition. Copies of a parameter of at most 64
   bits whose ``RepeatEntry`` count or ``Offset`` another value gives,
   without an ``order``, are refused as unsupported: tcs-xtce doesn't
   yet put together a value whose segments' number or places are known
   only when the packet is decoded. Those of a wider parameter, or of
   one whose size varies, and those of an entry with an ``order`` and an
   ``Offset``, are a list of raw segments, like an array, as are those
   of a stream; a container's are put together when the entry list
   holds the whole of it. A repeated segment located from the end of its
   container takes
   its repeats' bits and the gaps between them, which may be fixed or
   given by values decoded before it. XTCE doesn't say which parts of a
   value the repeats of an entry with an ``order`` are; by default such
   an entry is refused, and under ``--resolve-open
   segment-repeat-order:count-up`` an ``order`` of N numbers its first
   repeat, and the rest are N + 1 and on, so no other entry of the value
   may have those orders (see `reading-undefined-87`_). The demo's
   ``Repeated`` packet assembles ``RepWord`` from four repeated 8-bit
   segments, sends ``RepCount`` 4-bit segments of the 100-bit
   ``RepTail``, raw, and puts the 16-bit container ``Section`` back
   together from two 8-bit segments 4 bits apart. In ``EndSegs``, two
   4-bit segments of ``EndPair``, 4 bits apart, end the 16-bit
   ``EndSegBlock`` and make up ``EndPair``, and ``EndWord``'s two 8-bit
   segments end a byte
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
   label that names no parameter is unsupported, as a reference that
   names nothing, and so is a selector that is a float, binary data, a
   time, an array or an aggregate, which can't be a name, though the
   value must be one (Element Description 4.3.4.8.8): see `References
   that name nothing`_. A boolean selector is refused, unless ``--resolve-open
   indirect-boolean:string`` takes its ``oneStringValue`` or
   ``zeroStringValue`` as the name, as an enumeration's label
   (`undefined 33`_). An entry may not choose a checksum field
   (`undefined 76`_), nor be chosen by a value decoded after it
   (`contradictory 79`_). Choosing a parameter whose
   ``ParameterProperties`` give ``dataSource`` ``derived``, ``local`` or
   ``ground`` fails when the packet is decoded or encoded, by default,
   as ``--resolve-open packet-data-source`` says (`undefined 170`_). A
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

   A choice that isn't there is no value of the packet: a parameter the
   entry could choose keeps the value of its own entry in the packet,
   or the value a base container's ``RestrictionCriteria`` fix, when the
   selector names another, and that value is the parameter's in the
   run-time codec's store. Where a comparison after the entry, such as
   an ``IncludeCondition`` or a message's ``MatchCriteria``, names a
   parameter the entry may choose, instance 0 is the latest value of it
   the packet holds as it is decoded (XTCE 1.3 schema,
   ``ParameterInstanceRefType``; Element Description 5.3.4): the choice
   where the selector names it, and the parameter's earlier entry where
   not. The same holds after an entry with an ``IncludeCondition``, and
   under ``instance-zero:first-in-packet`` it reads the first such value
   instead. Other uses of such a value are refused as not yet supported,
   the document being valid: a size (``DynamicValue``), an algorithm's
   input or another indirect entry's selector that would need the choice
   made as the packet is decoded, an instance counted back (a negative
   ``instance``) over a value the packet may leave out, and a reference
   to a member or element whose candidates differ in their layout.

Alarms
   A parameter type's ``DefaultAlarm`` and ``ContextAlarmList``. The
   first ``ContextAlarm`` whose ``ContextMatch`` holds gives the
   definition (see `contradictory 82`_), else the ``DefaultAlarm``
   applies (with none,
   ``--resolve-open context-none-active`` says whether the value is
   normal or has no level; see `incomplete 42`_); the level a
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
     -5 < x < 5 normal (``--match-implementation alarm-bounds:yamcs``
     makes -5 <= x <= 5 normal, as Yamcs does). Inside, the bounds are the alarm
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
   * ``StringAlarmList``: the level of the first ``matchPattern`` that a
     part of the string matches, else ``defaultAlarmLevel`` (see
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

   A value whose type is a parameter type a ``CommandMetaData`` defines
   is usually set by the program, to pack a command, rather than
   decoded, and XTCE doesn't say whether the alarm of a value set is
   checked (see `reading-undefined-153`_). Under ``--resolve-open
   command-alarm-check:on-set``, the run-time codec's
   ``Mission::set_alarms`` gives the levels of such values set in a
   store for a container or meta-command, named and indexed as
   ``Mission::alarms`` names a decoded packet's; under the other
   readings it is refused.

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
     default) per second between the two samples' times, which, as
     ``--resolve-open change-rate-span`` reads it, is taken from the
     sample before, a span above 1 being refused (`contradictory 71`_),
     and with
     ``changeBasis="percentageChange"`` as a percentage of the earlier
     sample: a change from a positive Q to the later R is
     100 (R - Q) / Q, so that a rise from 10 to 15 is 50% and a fall is
     negative. XTCE doesn't say what the percentage is when Q is 0 or
     negative (`incomplete 22`_), so a ``ChangeAlarmRanges`` with
     ``changeBasis="percentageChange"`` is refused by default, as
     ``--resolve-open percent-change-baseline-zero`` says what a Q of 0
     gives; a negative Q makes no difference to the level, as the ranges
     compare the percentage's absolute value (see
     `reading-incomplete-22`_). Until there is an earlier
     sample, the value's level is as ``--resolve-open change-too-few``
     says (`incomplete 18`_): the change raises nothing, or the value has
     no level; between the samples judged under
     ``change-sample-span:decimate``, as ``--resolve-open
     change-unjudged`` says (`incomplete 19`_); when the times are equal,
     the change raises nothing. The change's absolute value is compared
     with the ranges, as the schema says (`contradictory 27`_); a range
     with a negative bound that isn't symmetric about zero is refused.
   * ``ChangePerSecondAlarmRanges`` of relative times: the same, per
     second, in ``timeUnits``, but for the sign: a range that isn't
     symmetric about zero is refused by default, ``--resolve-open
     change-sign:signed`` compares the signed change, and
     ``change-sign:absolute`` its absolute value.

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
   * ``ChangeAlarmRanges`` with a ``spanOfInterestInSeconds`` other
     than 0: of a change per sample, which waits for that time to pass,
     a wait tcs-xtce doesn't implement; and of a change per second,
     refused as ``--resolve-open change-seconds-span`` says
     (`reading-incomplete-30`_). Only that field's alarm is dropped, its
     ``DefaultAlarm`` and contexts alike.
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

   A ``CustomAlarm`` is its hook's (see Custom algorithms), once
   ``--resolve-open custom-alarm-level`` says so (see `undefined 42`_).

Validity conditions
   A parameter's ``ParameterProperties/ValidityCondition``, the same
   ``MatchCriteriaType`` in XTCE 1.2 and 1.3: a ``Comparison``, a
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
   * under ``--resolve-open alarm-reevaluation:reject``, the default,
     one that reads a parameter that comes in a packet without the
     value it judges, as an alarm that does is refused
     (`reading-incomplete-17`_); the condition of a parameter that no
     container holds never reaches this, whatever it reads, as that
     parameter never comes in a packet;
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

   A condition on a parameter that no container holds, whose values
   come only from a command's ``ParameterToSet``, the program's sets or
   its ``initialValue``, is judged for none of them: the run-time codec
   judges only what a packet gives. XTCE doesn't say whether or when
   such a condition is judged (`reading-undefined-192`_), so by default
   the document is refused, naming the parameter, with or without
   ``--skip-unsupported``; ``--resolve-open
   validity-without-packet:never`` reads it, its values recorded with
   no validity.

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
   transform must take all of those bytes; a negative ``SizeInBits`` is
   refused, as for other binary data, unless ``--match-implementation
   negative-size:yamcs`` offers the transform the rest of the packet,
   of which it takes what it says it takes. The size may come from another
   value, as the demo's ``XorVar``'s comes from ``XorLen``: that value
   stays a field the application sets when encoding, since the length
   of the data before the transform says nothing of its length on the
   wire. Transformed values may be optional, repeated, array elements
   or aggregate members.

   On a container's ``BinaryEncoding``, its own entries (not a base container's)
   are read from what the transform makes of its bytes, and its ``SizeInBits``
   is their size on the wire, in whole bytes. For a container that inherits
   entries from its bases, or an included abstract one whose derived containers
   are matched after it, that is ``--resolve-open
   derived-transform-span:own-entries``; by default such a transform is refused,
   and ``derived-transform-span:whole-container`` transforms the whole of a
   container a ``ContainerRefEntry`` includes, inherited entries and matched
   derived containers too, as tcs-xtce 0 did (`reading-undefined-160`_). A
   base's check that runs into a derived container's transformed own entries is
   refused if its field is among them (`reading-undefined-74`_); if its field is
   in the base, ``--resolve-open transform-check:after`` covers the bytes as
   sent, after the transform, by default refused (`reading-undefined-27`_). An
   included container needs a ``SizeInBits``, while a packet's own container
   without one takes the rest of the packet. A size that isn't whole bytes, and
   an included container without one, are refused, as XTCE doesn't say how a
   transform takes such data (`reading-undefined-30`_). An included container's
   may come from a value read before it, as the demo's ``ZipWire`` gives the
   bytes on the wire of its ``ZipVarBox``; as for binary data, that value is a
   field the application sets, and a size that isn't whole bytes fails with
   ``BadSize``. ``ZipVarBox`` is marked ``abstract="true"``, as it is only ever
   included: a container is otherwise also compiled as a packet of its own,
   whose size can't come from another value. A transformed container may have an
   ``IncludeCondition``, as the demo's ``OptZip`` does, and may be repeated, as
   in its ``ZipRepeat``: each copy is then transformed on its own, and is its
   ``SizeInBits`` on the wire. That size may come from a value read before the
   copies, which gives every copy the same size, as the demo's ``ZipBits`` gives
   the bits of each ``ZipBitBox`` in ``ZipBitRepeat``; as for a container
   included once, that value is a field the application sets, and a size that
   isn't whole bytes fails with ``BadSize``. A size from a value of the copy
   itself, such as a base container's entry before its transformed entries, is
   refused as unsupported: XTCE doesn't say which copy's value sizes which
   copy's bytes on the wire, nor how a value inside a container gives that
   container's own size. Its ``ErrorDetectCorrect`` checks then cover each
   copy's entries before the transform (see Error detection). A base container
   of a repeated one may have transform algorithms too: as in a packet, they
   transform the base's own entries, in each copy, and so in a container
   included once, as ``FlipBase``'s do in the assigned demo's ``HoldFlip``. It
   may also be included in a repeated container, as ``ZipCopy`` is in each copy
   of the demo's ``ZipLabeled``: the copy's field for it (``zip_copy``) holds
   its entries, and it is transformed in each copy. There it may have an
   ``IncludeCondition`` too, as ``ZipCopy`` has in each copy of the demo's
   ``ZipGated``: the copy's field for it is then absent (Rust's ``None``,
   Python's ``None``, C's ``has_zip_copy`` false) in a copy where the condition
   doesn't hold, and encoding fails with ``Missing`` if it is absent where the
   condition holds.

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
     ``IncludeCondition``, ``ValidityCondition``, ``ContextMatch`` or
     other match criteria): whether it holds for its inputs;
   * a ``CustomAlgorithm`` of an ``AlgorithmSet``: its outputs, which
     ``algorithms()`` gives as it gives a ``MathAlgorithm``'s;
   * a ``CustomAlarm``: the alarm level, 0 (normal) to 5 (severe),
     raised to at least that, under ``--resolve-open
     custom-alarm-level:hook-level`` (see `reading-undefined-42`_); one
     whose hook isn't set gives 0, normal;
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
        - ``fn(&IsEvenInputs) -> Option<bool>``
        - ``bool f(const P_is_even_inputs*, bool* out)``
        - ``f(**inputs) -> bool or None``
      * - algorithm
        - ``fn(&IsEvenInputs, &mut [f64]) -> bool``
        - ``bool f(const P_is_even_inputs*, double* out)``
        - ``f(**inputs) -> outputs or None``
      * - alarm
        - ``fn(&IsEvenInputs) -> Option<u8>``
        - ``bool f(const P_is_even_inputs*, uint8_t* out)``
        - ``f(**inputs) -> int or None``
      * - checksum
        - ``fn(&[u8], usize, usize) -> Option<u64>``
        - ``bool f(const uint8_t*, size_t, size_t, uint64_t* out)``
        - ``f(data, start, end) -> int or None``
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
   has no outputs. A criterion, alarm or checksum hook that can't answer
   for the inputs it is given says so (in Rust and Python by returning
   ``None``, in C by returning false, its answer otherwise going through
   the out-parameter ``out``), and that is an error naming the algorithm,
   never a false, a level or a checksum made up for it:

   * a criterion's is ``CriterionFailed``: decoding or encoding fails
     where the criterion decides the packet's layout, and ``validity()``,
     ``algorithms()`` (which read a value withheld under ``--resolve-open
     validity-effect:withhold`` as absent), ``alarms()`` and
     ``monitor()`` fail where they evaluate it;
   * an alarm's is ``AlarmFailed``, naming the value too, and a level it
     gives above 5 is ``AlarmLevel``, which no level is;
   * a checksum's is ``ChecksumFailed``, naming the checksum field too:
     decoding or encoding the packet fails.

   ``alarms()`` and ``monitor()`` still judge the other values when one
   fails, giving that one no level, and return the first error once all
   are judged; a value whose own ``ValidityCondition`` can't be evaluated
   has no level either. In C each of ``P_alarms``, ``P_monitor``,
   ``P_validity`` and ``P_algorithms`` returns ``XTCE_PK_OK`` or the
   error's ``XTCE_PK_`` code, with the error in its ``xtce_pk_error*``
   argument and the count of what it gave in its ``size_t* n``:
   ``int P_alarms(const P* p, xtce_pk_alarm* out, size_t* n,
   xtce_pk_error* err)``; ``P_validity`` and ``P_algorithms`` give
   nothing (``*n`` 0) when they fail, as ``validity()`` and
   ``algorithms()`` give no list in Rust. No C function keeps an error for
   a later call to fetch: each returns its own. In Python each error is a
   ``PacketError`` of that ``kind``, raised; the one ``alarms()`` or
   ``monitor()`` raises holds in its attribute ``levels`` the list it
   would have returned. An exception a Python hook raises is raised as it
   is, and an alarm level below 0 or above 255, which no byte holds, is a
   ``ValueError``.

   Each algorithm's inputs have a type of their own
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
   &[u8], usize, usize) -> Option<u64>``, and in C the inputs struct's
   pointer, ``bool f(const P_key_sum_inputs*, const uint8_t*, size_t,
   size_t, uint64_t* out)``, the hook's type being ``P_key_sum_fn``; in
   Python the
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
   Rust ``push(&data, |frame| ...)?``; in C ``P_DownlinkStream_init(&s)``
   then ``P_DownlinkStream_push(&s, data, len, fn, ctx, &err)``, which
   returns an ``XTCE_PK_`` code; in Python ``s.push(data)`` returns the
   frames. Neither allocates. The push fails only when an
   ``InvertAlgorithm`` does (see below).

   Both read the bits most significant first, invert them when
   ``inverted`` says to, and decode the ``pcmType``: ``NRZL`` (the
   level is the bit), ``NRZM`` (a one is a change of level), ``NRZS``
   (a zero is), or a bi-phase code, in which each bit is two half bits:
   ``BiPhaseL`` (Manchester: a one is high then low, a zero low then
   high), ``BiPhaseM`` (every bit starts with a change of level, and a
   one has another in mid bit) or ``BiPhaseS`` (a zero has). A bi-phase
   stream must start on the first half of a bit. An NRZ-M or NRZ-S
   stream's first bit is decoded against a starting level, which XTCE
   doesn't give: by default such a stream is refused, and under
   ``--resolve-open start-level-value:zero`` the level is 0, under
   ``one`` 1 (see `reading-undefined-29`_). Where its levels are
   inverted, by ``inverted`` or ``AutoInvert`` under ``--resolve-open
   invert-target:levels``, whether the starting level is the line's,
   inverted with the other levels, or the level after the inversion is
   ``--resolve-open start-level``'s: by default such a stream is refused,
   under ``start-level:before-inversion`` inverting the levels changes no
   bit, and under ``after-inversion`` it changes the first (see
   `reading-undefined-184`_).

   A fixed stream finds its frames by the ``SyncPattern``
   (``patternLengthInBits`` of ``pattern``, truncated from the left, its
   most significant bits dropped, see `reading-contradictory-43`_; and
   the ``mask``, when given, whose 1s
   mark the bits of the stream that must match the pattern and whose 0s
   the bits ignored; the mask is ``maskLengthInBits`` long, truncated
   from the left, or without it as long as its hexadecimal digits make
   it, and a mask whose length isn't ``patternLengthInBits`` is refused
   as invalid; see `reading-undefined-29`_), at
   ``bitLocationFromStartOfContainer`` in each frame of
   ``frameLengthInBits`` data bits, a Bi-phase stream's too, with up to
   ``maxBitErrorsInSyncPattern`` bits wrong. The pattern may have any
   length. It works as the schema
   says: in Search it looks for the pattern at every bit; in Verify it
   needs ``verifyToLockGoodFrames`` frames in a row after the one Search
   found whose patterns are one frame apart, give or take
   ``syncApertureInBits`` (the nearest first, and always after the frame
   before), and then locks, or with a ``verifyToLockGoodFrames`` of 0
   locks on the pattern Search found;
   in Lock a missed
   pattern sends it to Check, where ``checkToLockGoodFrames`` good
   patterns in a row lock it again (the missed frame isn't given) and a
   missed one sends it back to Search. That is read so only under
   ``--resolve-open sync-check:consecutive`` for a
   ``checkToLockGoodFrames`` above 1; every reading counts only Verify's
   own patterns, after the one Search found, and sends a miss in Verify
   back to Search (see `reading-ambiguous-10`_). A ``checkToLockGoodFrames``
   of 0 is refused unless ``--resolve-open check-zero`` sends Check back
   to Lock, or on to Search, at the time of the miss (see
   `reading-incomplete-40`_).
   Which frames it gives XTCE doesn't say, only that those in Lock are
   good: by default the input that would complete a frame whose pattern
   was found outside Lock is refused at run time with
   ``FrameOutsideLock``, and ``--resolve-open frames-given`` gives only
   the frames found in Lock (``locked-only``), or those and the frame
   whose pattern took the stream into Lock (``from-locking-frame``), each
   once the place of the pattern after it has come (see
   `reading-undefined-188`_).
   With ``AutoInvert``, under ``--resolve-open
   auto-invert-count:bits-searched`` searching ``badFramesToAutoInvert``
   frames' worth of bits in vain inverts the bits, and under
   ``auto-invert-count:failed-verify`` that many failed attempts to verify
   a pattern found do, counted since the stream last locked or was
   inverted; under ``auto-invert-lock-loss:revert`` losing the lock then
   undoes the inversion, and under ``keep`` it doesn't (see
   `reading-ambiguous-114`_). Whether ``inverted`` and ``AutoInvert``
   invert the levels before decoding or the bits once decoded is
   ``--resolve-open invert-target``'s: by default a stream of NRZ-M,
   NRZ-S, Bi-phase-M or Bi-phase-S, for which the two differ, is refused
   when it is inverted or has an ``AutoInvert``; inverting the levels of
   those four codes changes no bit but NRZ-M's and NRZ-S's first, so
   under ``invert-target:levels`` their ``AutoInvert`` can't find a
   pattern that wasn't there before (see `reading-undefined-29`_). The
   demo's ``Downlink`` has 128-bit frames led by the CCSDS sync marker;
   ``Deep`` has Bi-phase-L frames led by an 80-bit pattern with a byte
   masked out, and ``Beacon`` inverted Bi-phase-S frames led by a 72-bit
   one, which may slip up to 100 bits, read with
   ``invert-target:levels``, so that its inversion changes no bit, as
   tcs-xtce 0 read it. A frame is given once the bits that could hold
   the next pattern have come.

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

   A variable stream is refused by default, as XTCE doesn't give its
   flag's whole pattern (see `reading-undefined-29`_). Under
   ``--resolve-open flag-pattern:hdlc`` its frames lie between flags of
   ``flagSizeInBits`` ones (or zeros), with a bit of the other kind on
   either side, as HDLC's are with six ones: the bit of the other kind
   stuffed after ``flagSizeInBits - 1`` in a row in a frame is removed,
   and more in a row abort the frame; frames are found again from the
   next flag. A frame larger than the container's largest packet, as
   where a corrupted flag joins two frames, is cut to that packet's size
   and its first bits decoded, by default, or refused at run time with
   ``FrameTooLong`` under ``--resolve-open frame-too-long:reject`` (see
   `reading-undefined-193`_). A variable stream has no sync states, so its
   ``SyncStrategy``'s other settings don't apply, and an ``AutoInvert``
   in it is refused under ``--resolve-open
   variable-stream-auto-invert:reject``, its only resolution (see
   `reading-undefined-186`_). The demo's ``Uplink`` carries CCSDS packets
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
   limitations`_, which says how to work around it). A ``CustomStream``'s
   bytes are given to its ``DecodingAlgorithm`` as they come, and one
   whose ``pcmType`` isn't ``NRZL``, or whose ``inverted`` is ``true``, is
   refused under ``--resolve-open custom-stream-line-code:reject``, its
   only resolution (see `reading-undefined-187`_): decode the line code
   and any inversion in the ``DecodingAlgorithm`` instead. The function
   reports bytes it can't decode (in Rust and C by returning ``false``,
   in Python ``None``), which
   stops the stream with ``DecodeFailed``, naming the stream and the
   algorithm, as an ``InvertAlgorithm`` that can't answer stops it.

   An ``InvertAlgorithm`` under ``AutoInvert`` replaces the inversion once
   the stream is inverted: the application's function is given what the
   inversion would have inverted, and gives what stands for it. Under
   ``--resolve-open invert-target:decoded-bits`` that is each decoded bit,
   in place of its complement; under ``invert-target:levels`` it is each
   level of the line, before the levels are decoded, in place of its
   inversion, and under ``start-level:before-inversion`` an NRZ-M or NRZ-S
   stream's starting level too.

   The function answers 0 or 1, or says it can't answer: it returns
   ``None`` in Rust or Python, or false in C, its answer going through an
   out-parameter. Saying it can't, or answering anything but 0 or 1,
   stops the stream with an ``InvertFailed`` or ``InvertAnswer`` error
   (see `Errors`_) naming the stream and the algorithm, never
   with a value put in its place; an exception a Python function raises
   is raised from ``push``. The push that fails takes none of the rest of
   its bytes. A stream's ``push`` returns the error: ``pk::Result<()>`` in
   Rust, an ``XTCE_PK_`` code with the error in its ``xtce_pk_error`` in
   C, and the exception in Python.

   A stream type whose chain needs functions takes them when it is made,
   named for their streams (``scrambled_decode``, ``clear_invert``):

   .. list-table:: A stream type's functions
      :header-rows: 1
      :widths: auto

      * - Language
        - Decoding function
        - Inverting function
      * - Rust
        - ``fn(&[u8], &mut dyn FnMut(&[u8])) -> bool``: gives the
          decoded bytes to the second argument, in pieces of any size,
          and returns true, or false when it can't decode them
        - ``fn(u8) -> Option<u8>``
      * - C/C++
        - ``xtce_pk_stream_decode_fn``, and a context it is called with:
          ``bool f(void* ctx, const uint8_t* data, size_t len, void
          (*out)(void* out_ctx, const uint8_t* bytes, size_t n), void*
          out_ctx)``: gives the decoded bytes to ``out`` and returns
          true, or false when it can't decode them
        - ``xtce_pk_invert_fn``: ``bool f(uint8_t bit, uint8_t* out)``
      * - Python
        - a function from ``bytes`` to the decoded ``bytes``, or ``None``
          when it can't decode them
        - a function from a bit or level to a bit or level, or ``None``

   A ``DecodingAlgorithm`` or ``InvertAlgorithm`` whose ``InputSet`` has
   ``Constant`` inputs is given them, each as its text, before its
   other arguments: in Rust ``fn(&VeiledDecodeInputs, &[u8], &mut dyn
   FnMut(&[u8])) -> bool`` and ``fn(&UnveiledInvertInputs, u8) ->
   Option<u8>``, the stream type's ``DECODE_INPUTS`` and
   ``INVERT_INPUTS`` holding them;
   in C ``P_veiled_decode_fn``, ``bool f(const P_veiled_decode_inputs*,
   void* ctx, ...)``, and ``P_unveiled_invert_fn``, ``bool f(const
   P_unveiled_invert_inputs*, uint8_t bit, uint8_t* out)``; in Python as
   keyword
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
   container has a ``BaseContainer`` has its bases' entries and criteria
   (see `reading-contradictory-60`_).

Instances
   A ``ParameterInstanceRef`` (in a criterion, a size, a location or a
   calibrator) names the value of a parameter decoded last before it, its
   ``instance`` 0. A negative ``instance`` looks further back, in the same
   packet: -1 is the value decoded before instance 0, wherever
   ``--resolve-open instance-zero`` puts it (`undefined 90`_). An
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
   ``\0``), as XTCE says, and ``\u``, as the Element Description says,
   read as C reads a universal character name (ISO/IEC 9899:2024, 6.4.3):
   exactly four hexadecimal digits, of either case, naming any character
   but a surrogate (D800 to DFFF), so ``\u00e9`` is é. Other escapes are
   unsupported, unless ``--resolve-open string-escapes:full-escapes`` reads
   them (see `undefined 23`_ and `contradictory 41`_). Every character
   must be one the string's character set has, and the string must fit
   its field. Binary data is fitted to its fixed
   size: as the binary types' annotation says, "extra bits are truncated
   from the MSB (leftmost)". A value shorter than its field is padded
   with zeros at the front, which that alignment implies (`incomplete
   2`_).

   A value the application sets replaces the ``initialValue``, and so
   does a derived meta-command's ``ArgumentAssignment``, which it sends.
   What a packet gives a parameter with one that it leaves out is open
   in XTCE, and refused by default (``--resolve-open absent-initial``,
   see `reading-undefined-37`_).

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
   ``BadSize`` rather than sending zeros. An argument's array of a fixed
   size whose elements have no starting value is a point XTCE leaves
   open: it is refused by default, and under ``--resolve-open
   argument-no-value:zero`` starts full of zeros, in a generated struct
   or class and in a ``Store`` alike (see `reading-undefined-37`_). An
   array whose size varies starts empty unless it has an
   ``initialValue``.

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
   the array starts with the elements at its indices, as the
   ``DimensionList`` names positions in the array (see
   `reading-undefined-66`_).

   A field that an ``IncludeCondition`` makes optional still starts
   absent. The demo's ``Preset`` command has an argument of each kind
   with one.

Name references
   Absolute (``/Root/Sub/name``), relative (``Sub/name``, ``../name``),
   and unqualified names. An unqualified name is looked up from the
   current SpaceSystem, then from each enclosing one (``--resolve-open
   name-scope:local`` looks in the current one alone; see `contradictory
   29`_); a relative path names what it points to from the current
   SpaceSystem, and by default, as Yamcs does, from each enclosing one
   in turn when it names nothing from there (``--resolve-open
   path-scope:exact`` looks from the current one alone; see `undefined
   91`_). References may cross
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
a duplicated enumeration value or a ``parameterTypeRef`` that names no
type, which are refused as invalid rather than as unsupported (see
`Issues in the documents`_). A reference that names nothing where no
validation rule requires what it names to exist is valid XTCE, and is
refused as unsupported, though it needs no reading and isn't listed
here: tcs-xtce can't use a reference that names nothing (see
`References that name nothing`_).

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
   * An argument that a meta-command's ``ArgumentAssignment``\ s assign
     only in part, such as ``x.m`` of an aggregate ``x`` whose member
     ``n`` is left to the program (see Commands under `Supported
     XTCE`_), is refused as not yet supported: the run-time codec and
     the generated code fix an argument only whole, and its field would
     need to hold the parts left. Assign every element and member of the
     argument, or none of it. Evidence: none; core; cost: medium, as
     every generator's field for the argument changes.

Low priority
   None left.

   Integers of more than 128 bits, CRCs of more than 64 and patterns too
   large to compile are refused too; they are limits tcs-xtce sets, not
   parts of XTCE it lacks, and are under `Limitations`_.

Features where XTCE is undefined, incomplete or contradictory
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

High priority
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

Medium priority
   * A repeated ``ContainerRefEntry`` to an abstract container that
     others derive from, and a container derived from it with a
     ``BinaryEncoding`` with checks or transform algorithms, are refused as
     unsupported; so, under ``--resolve-open inherited-size:whole-packet``,
     is one with a ``SizeInBits`` beside one of the abstract container's.
     Evidence: none; core; cost: small.
   * ``--resolve-open forward-condition:history``, a reading of
     `contradictory 79`_ for an ``IncludeCondition`` on a value the packet
     decodes after it: the condition is tested against the parameter's
     value from the last packet that held it, as the Green Book reads an
     instance of zero, "the last decommutated value of the named Parameter
     (Last Recorded Value)" (660.1-G-2, 3.4.4, p. 3-18), and a reference
     no entry of the container answers, which "refers to a conceptual
     received telemetry table" (5.8.3, p. 5-29). It needs a store of each
     parameter's last value across packets, the store a history reading
     of a negative ``instance`` would need too. Until then, such an
     ``IncludeCondition`` is refused, ``reject`` being
     ``forward-condition``'s only reading. The same store would let
     ``--match-implementation`` copy Yamcs's reading of a derived
     container's ``RestrictionCriteria`` on its own entries, which tests
     them before the derived container's entries are decoded, against
     the value each names from the last packet that held it (see `Issues
     with other XTCE implementations
     <xtce-implementation-issues.html#yamcs>`__), where tcs-xtce decodes
     the entries first (`reading-contradictory-17`_). Evidence: none;
     core; cost: medium.
   * The Green Book's reading of a condition on a parameter the packet
     doesn't carry before it (`undefined 168`_) in the generated codecs:
     the parameter's last recorded value, from "a conceptual value
     table" (660.1-G-2, 3.4.4, pp. 3-17 and 3-18; 5.8.3 and 5.8.4, p.
     5-29). The run-time codec reads it from its current value table;
     the generated codecs keep no table, so they refuse such a condition
     as not supported, though the document is valid, until a processor
     fed the packets' bytes gives them one (the `Current Value Table
     design <cvt-design.html>`__, D9). The run-time codec still refuses
     what `reading-undefined-168`_ lists. ``--match-implementation
     include-condition-outside-packet:yamcs`` reads a telemetry entry's
     ``IncludeCondition`` as Yamcs does instead. Evidence: none; core;
     cost: medium.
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
   * ``--resolve-open alarm-context-count:count-per-context``, a reading
     of `contradictory 83`_ in which each alarm definition counts only
     the samples it judges, as the Green Book's 4.3.2.3.4 (p. 4-53) gives
     each context alarm a state of its own. With it come the readings
     ``pause`` and ``reset`` of ``--resolve-open context-run``, for
     whether a context's run pauses or starts again while another
     context applies (`undefined 89`_), which are refused until then.
     Until then, ``alarm-context-count:reject`` refuses
     an alarm the readings differ on and ``one-count`` keeps one count per
     parameter. Evidence: none; not core; cost: small.
   * ``--resolve-open change-seconds-span:per-second``, the reading of
     `incomplete 30`_ in which a change per second is taken since the
     latest sample at least ``spanOfInterestInSeconds`` before, divided
     by the time between the two. It needs every sample of the span
     kept, a number nothing in the document bounds, so it waits for a
     designation of the room to keep them in, made when the mission is
     read. Until then, ``change-seconds-span:reject`` refuses a change
     per second with a ``spanOfInterestInSeconds`` other than 0.
     Evidence: none; not core; cost: medium.
   * A reading of `undefined 90`_ in which a negative ``instance`` that
     counts back past the packet's first value is a value of the
     parameter received before, in an earlier packet. It needs each such
     parameter's recent values kept, as many as its most negative
     ``instance`` asks, in room sized when the mission is read. Until
     then, a negative ``instance`` is read within the packet, and one
     that counts back past the packet's first value is refused.
     Evidence: none; not core; cost: medium.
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
   * ``--resolve-open restricted-stage-empty:never-reached`` and
     ``released-at-timeout``, readings of `undefined 157`_ for an
     ``Interlock`` or an alarm suspension waiting for, or a
     ``ParameterToSet`` made at, a stage whose every verifier leaves out
     the argument values a command is sent with, under
     ``verifier-restricted:present-always``: the stage never reached,
     the wait ending as a failure when the verifier's check window
     closes and the parameter not set, or the stage taken as reached
     then. Each needs a field in the report of a meta-command's waits
     and parameters to set saying how such a wait ends, or whether the
     parameter is set, carried through the C, C++ and Python bridges,
     which is not designed yet. Until then, ``restricted-stage-empty:reject``
     refuses such a document. Evidence: none; not core; cost: small to
     medium.
   * ``--resolve-open set-on-failed:any-failure``, a reading of
     `undefined 154`_ in which a parameter to set at ``failed`` is
     reported as set whenever the command's verification ends in
     failure, a stage that timed out and failed it included
     (``failed_when`` ``any-failure``, which the interfaces name and
     never give yet). It rests on a reading of whether a stage that
     times out fails the command, which tcs-xtce doesn't have yet, and
     comes with it. Until then, ``set-on-failed:reject`` refuses a
     parameter to set at ``failed``, and ``failed-verifier`` reads it as
     set only when the ``FailedVerifier`` passes. Evidence: none; not
     core; cost: small.
   * ``--resolve-open verifier-restricted:per-values``, a reading of
     `undefined 156`_ in which a verifier with an
     ``ArgumentRestrictionList`` counts as absent for the argument values
     its list leaves out, the rules for a missing verifier then applying
     to those values (`reading-incomplete-12`_,
     `reading-undefined-155`_): an ``Interlock`` whose stage those values
     leave with no verifier is refused under
     ``stage-without-verifier:reject``, and under ``assumed`` the stage
     is taken as reached when the stage before it is. It needs a way to report a result that
     depends on the values a command is sent with: a ``failed_when``
     for the values the list leaves out as well as for those it takes,
     and a flag on each verifier saying whether it counts as absent for
     the values left out, carried through the C, C++ and Python bridges.
     Until then, ``verifier-restricted:reject`` refuses a document where
     such a verifier decides whether a command has a verifier, and
     ``present-always`` counts it as present. Evidence: none; not core;
     cost: medium.
   * Under ``--resolve-open xinclude:xml``, the parts of XInclude other
     than ``parse="xml"`` of a whole local file (`incomplete 5`_):
     ``parse="text"``, ``xpointer``, ``xi:fallback``, ``accept`` and
     ``accept-language``, URLs of other than local files, an
     ``xml:base`` in force at an ``xi:include``, and an include in a
     document given as bytes. Each is refused, naming the
     ``xi:include``. Evidence: none (two documents declare the XInclude
     namespace without using it); not core; cost: small to medium.
   * A reading of an ``AutoInvert`` in a ``VariableFrameStream``'s
     ``SyncStrategy`` (`undefined 186`_), which the schema allows, as
     every ``SyncStrategyType`` has one, but which XTCE describes only by
     frames and the frame sync marker, which a variable stream lacks.
     Until one is found reasonable, ``--resolve-open
     variable-stream-auto-invert:reject``, its only resolution, refuses
     such a stream as unsupported, naming it (see
     `reading-undefined-186`_). Evidence: none; not core; cost: small,
     once a reading is chosen.
   * A reading of a ``CustomStream``'s ``pcmType`` other than ``NRZL``,
     or its ``inverted="true"`` (`undefined 187`_), which the schema
     allows, as a ``CustomStream`` is a ``PCMStreamType``, but which XTCE
     doesn't place before or after the stream's ``DecodingAlgorithm``.
     Until one is found reasonable, ``--resolve-open
     custom-stream-line-code:reject``, its only resolution, refuses such
     a stream as unsupported, naming it (see `reading-undefined-187`_).
     Decode the line code and any inversion in the ``DecodingAlgorithm``
     instead. Evidence: none; not core; cost: small, once a reading is
     chosen.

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
     or at a ``triggerRate``, is a processor's work, and isn't done. An
     ``OnPeriodicRateTrigger`` whose ``fireRateInSeconds`` isn't a
     finite number above 0 is refused, whatever a processor would do
     (see `reading-incomplete-38`_).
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
     ``alarm-reevaluation:any-named`` (`reading-incomplete-17`_),
     every reading but ``reject`` of the ``no-value-yet`` contexts
     (`reading-undefined-129`_), and
     ``validity-without-packet:on-set`` and ``on-set-and-initial``
     (`reading-undefined-192`_).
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
   * ``ChangeAlarmRanges`` of a change per sample with a
     ``spanOfInterestInSeconds`` other than 0; one of a change per second
     is `reading-incomplete-30`_'s.
   * A ``CustomStream``'s ``EncodingAlgorithm`` is not used: streams
     only find frames.
   * A ``CustomStream``'s ``DecodingAlgorithm`` with an ``OutputSet``
     is refused as unsupported: XTCE says its outputs "may be used to set
     decoding quality parameters" (XTCE 1.3 schema, line 2952), which is
     the work of the system processing the data. Leave the ``OutputSet`` out.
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
   use for: ``ParameterProperties`` (``SystemName``,
   ``PhysicalAddressSet``, ``TimeAssociation``; its ``dataSource``,
   ``readOnly`` and ``persistence`` are reported, see the metadata
   below, and its ``ValidityCondition`` is supported, see Validity
   conditions),
   ``DefaultRateInStream``, but for one whose ``minimumValue`` is above
   its ``maximumValue``, which is refused (see
   `reading-incomplete-39`_),
   ``LongDescription`` and ``shortDescription``, a ``Header`` but for
   its ``classification``, which is reported, an integer or float
   encoding's ``changeThreshold`` (see `reading-contradictory-53`_), and
   ``AncillaryData`` other than tcs-xtce's own (see Ancillary data),
   which is reported. So are an ``OutputParameterRef``'s
   ``outputName``, as an algorithm's outputs are named by their
   parameters, and a ``PCMStream``'s ``bitRateInBPS``, as streams only
   find frames. A string type's ``characterWidth`` is ignored too, but
   for being reported: the schema calls it a hint about the size of the
   value to use internally, and the encoding gives the sizes in the
   packet. So is an integer type's own ``sizeInBits``, apart from its
   encoding's. A float type's
   ``sizeInBits``, which the schema calls a hint too, changes nothing
   either, written or left to its default of 32, as
   `reading-ambiguous-25`_ says (see Floats under Limitations:
   engineering values are 64-bit doubles).

   So is what names, groups or describes items without changing a bit
   of a packet:

   * a container's ``RateInStreamSet``, as its ``DefaultRateInStream``
     is;
   * a type's ``UnitSet`` and its ``Unit`` elements, which describe the
     units of the value. They are not a time encoding's ``units``, which
     are used. The Rust run-time codec reports them:
     ``Mission::units(slot)`` gives the ``Unit`` elements of the type of
     a parameter's or argument's slot (for a member or element, its own
     type's) in document order, each a ``dynxtce::Unit`` with its text,
     ``power`` (1 when left out), ``factor`` (``"1"`` when left out, as
     text), ``form`` (a ``dynxtce::UnitForm``: ``Calibrated`` when left
     out, ``Uncalibrated`` or ``Raw``, as written: see
     `reading-undefined-145`_) and ``description``, the defaults
     being the XTCE 1.2 and 1.3 schemas'. A type with no ``UnitSet``, or
     with an empty one, has its base type's, as the Element
     Description's Table 4-1 says (see `contradictory 9`_); one with none at
     all, and a time, array or aggregate type, has none. They are
     resolved when the mission is read, so asking allocates nothing.
     The C bridge gives the same through ``xtce_dyn_unit_count(m,
     slot)``, ``xtce_dyn_unit(m, slot, i, &info)`` (``power``, ``form``,
     an ``XTCE_DYN_UNIT_FORM_`` code, and ``has_description``) and
     ``xtce_dyn_unit_text(m, slot, i, which, buf, cap, &len)``
     (``XTCE_DYN_TEXT_UNIT``, ``_FACTOR`` or ``_DESCRIPTION``), none of
     which allocates; C++ through ``Mission::units(slot)``, a vector of
     ``Mission::Unit``; and Python through ``Mission.units(slot)``, a
     list of ``dict``\ s. A ``Unit`` whose text starts or ends with
     white space is read as ``--resolve-open unit-text-space`` says; and
     ``--match-implementation unit-inheritance:yamcs`` gives a type only
     its own units, as Yamcs does;
   * the rest of the metadata the run-time codec reports, each value
     with the XTCE 1.3 schema's default where the document leaves it
     out, all resolved when the mission is read, so that asking
     allocates nothing but a lookup by path:

     * ``Mission::space_system_info(space)``, a ``SpaceSystemInfo``: a
       ``SpaceSystem``'s ``systemType`` (a ``SystemType``, ``Unknown``
       when left out), ``assetType`` (``"unknown"`` when left out) and
       its ``Header``'s ``classification`` (``"NotClassified"`` when the
       ``Header`` leaves it out, ``None`` with no ``Header``, to which
       the default belongs); ``None`` for the top, which is no
       ``SpaceSystem`` of the documents;
     * ``Mission::item(base, kind, path)`` looks up a named item of an
       ``ItemKind`` (an algorithm, argument, argument type,
       BlockMetaCommand, command container, container, aggregate's
       member, message, meta-command, parameter, parameter type,
       service, SpaceSystem or stream), giving an ``ItemId``;
       ``Mission::ancillary_data(item)`` gives its ``AncillaryData`` in
       document order, each an ``AncillaryData`` (``name``, ``value``,
       ``mime_type``, ``"text/plain"`` when left out, and ``href``): a
       type's as inherited, as the Element Description's Table 4-1 says
       (`contradictory 9`_); a container's, command container's or
       meta-command's its own and then each base's, nearest first, as
       the Element Description has them (`incomplete 33`_); and any
       other item's its own;
     * ``Mission::parameter_properties(item)``, a parameter's
       ``ParameterProperties``: ``data_source`` (a ``DataSource``,
       ``None`` when left out, as it has no default), ``read_only``
       (``false`` when left out) and ``persistence`` (``true`` when
       left out); ``None`` where the parameter has none, to which the
       defaults belong;
     * ``Mission::algorithm_info(item)``, an algorithm's ``thread``
       (``false`` when left out; ``None`` for a ``MathAlgorithm``, which
       has none) and ``AlgorithmText`` (its ``language``, ``"pseudo"``
       when left out, and text);
     * ``Mission::integer_size_in_bits(slot)``, the ``sizeInBits`` of a
       slot's integer type, 32 when left out; and
       ``Mission::character_width(slot)``, a string type's
       ``characterWidth``: where the type and its base types leave it
       out, ``CharacterWidth::Unicode``, as the Green Book says such a
       type holds every character of Unicode (`incomplete 32`_);
     * ``Mission::container_checks(node)``, the checks a container's
       ``BinaryEncoding`` gives in its ``ErrorDetectCorrect`` -- the
       container's own, or a meta-command's ``CommandContainer``'s, not
       its bases' -- in document order, each a ``CheckInfo``: its
       ``algorithm`` (a ``CheckAlgorithm``: ``Checksum`` with its
       ``name``, such as ``sum8``, ``Crc``, ``Xor`` or ``Parity``), its
       ``reference`` (a ``ReferencePoint``, ``Start`` when left out),
       a CRC's ``reflect_data`` and ``reflect_remainder`` (``false``
       when left out; ``None`` for another kind) and the slot of the
       parameter its ``parameterRef`` names (``None`` where it names
       none). A check is given as written whether or not it is computed
       and verified: under ``--resolve-open check-location:ignore`` one
       with no ``parameterRef`` is kept here, only unused
       (`reading-undefined-104`_); and
     * ``Mission::included_assignments(node)``, the values that the
       ``ArgumentAssignment``\ s of the containers a meta-command
       includes assign, one for each copy of each argument assigned, in
       the order of its entries, each an ``IncludedAssignment``: the
       ``argument``'s name through the includes, as messages name it
       (such as ``LimitsContainer[1].LimitKind``), the meta-command
       whose assignment it is (``by``), the ``argumentValue`` as written
       (``value``), who sets it (``set_by``, a ``SetBy``) and its
       ``slot``. As ``--resolve-open included-assignment`` reads them
       (`reading-undefined-39`_), under ``checked`` a value in a
       conditional or repeated copy is ``SetBy::Application``'s: a
       field the application sets, in ``slot``, which encoding checks
       against the value; under ``fixed``, and in a plain copy under
       ``checked``, it is ``SetBy::Codec``'s: encoding writes it and
       decoding checks it, and it has no slot.

     The C bridge gives the same through ``xtce_dyn_space_system_details``
     and ``xtce_dyn_space_system_text``; ``xtce_dyn_find_item``;
     ``xtce_dyn_ancillary_count``, ``xtce_dyn_ancillary`` and
     ``xtce_dyn_ancillary_text``; ``xtce_dyn_parameter_properties``;
     ``xtce_dyn_algorithm_details`` and ``xtce_dyn_algorithm_text``;
     ``xtce_dyn_integer_size``; ``xtce_dyn_character_width``;
     ``xtce_dyn_container_check_count``, ``xtce_dyn_container_check``
     and ``xtce_dyn_container_check_text`` (an ``XTCE_DYN_EDC_`` code
     for the kind, an ``XTCE_DYN_REFERENCE_`` code, and a Checksum's
     name as ``XTCE_DYN_TEXT_NAME``); and
     ``xtce_dyn_included_assignment_count``,
     ``xtce_dyn_included_assignment`` and
     ``xtce_dyn_included_assignment_text`` (an ``XTCE_DYN_SET_BY_``
     code, and ``XTCE_DYN_TEXT_ARGUMENT``, ``_BY`` and ``_VALUE``),
     each returning a status, with a ``has_`` flag for a value that may
     be absent. C++ gives them as ``tcsxtce::Mission``'s
     ``space_system_info``, ``item``, ``ancillary_data``,
     ``parameter_properties``, ``algorithm_info``, ``integer_size``,
     ``character_width``, ``container_checks`` and
     ``included_assignments``, and Python as ``Mission``'s methods of
     the same names, ``dict``\ s for the structures;
   * a ``MetaCommand``'s ``SystemName``;
   * a ``SpaceSystem``'s ``operationalStatus`` and ``xml:base`` (which
     matters only to a relative address, such as an ``AncillaryData``'s
     ``href``, which is reported as written);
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
* Spare bits and gaps are written
  as zeros, so re-encoding a decoded packet can change them.
* Binary fields default to empty and must be set to their exact size
  before encoding. Arrays default to empty, and must have the number of
  elements their type gives, even when it is fixed.
* A field that gives a size or count is computed when encoding only in
  the cases described under `Generated packet types`_; otherwise set the
  field and the data to agree.
* The run-time codec packs no abstract container, as no packet is one
  (see `reading-contradictory-61`_).
  It can't decode or encode alone a type whose size or count another
  value gives, as that value isn't there; generated code has no such
  codec either. A parameter whose array's size another value gives,
  which no packet holds as a field of its own, has no slots, as no
  packet gives the array a largest size; one held only in a repeated
  container's copies, as ``BatchValues`` is in ``Batches``, is reached
  through the copies' slots (``Batch[0].BatchValues[1]``).
* Under ``--match-implementation command-calibrator:yamcs``, a time
  argument type with a calibrator is refused as unsupported: its units,
  ``scale`` and ``offset`` follow the calibrator, and tcs-xtce can't yet
  combine them with a calibrator read from the engineering value to the
  raw value. A calibrator that is its own inverse is read either way.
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
   packet ends after the entries before it. Where the entry, placed back
   from the end of a short packet, would lie over the entries before it,
   ``--resolve-open overlap`` decides, as for any entry placed over bits
   already placed, if the distance and the entry's size are fixed; if a
   value gives either, decoding fails with ``BadPosition``.

Readings of locations from an end, chosen with ``--resolve-open``
   Where XTCE gives a ``containerEnd`` location no meaning
   (`undefined 28`_), tcs-xtce refuses it by default, and offers readings
   of its own: ``end-unsized-container:packet-end`` takes the end of
   an included container without a size of its own as the packet's; and
   ``end-not-last:fit`` lets entries follow one located from the end of a
   packet whose size varies, inside its distance from the end: decoding
   places the entry that distance back from the end of the data, as the
   XTCE 1.3 schema's ``LocationInContainerInBitsType`` (line 585) makes
   ``containerEnd`` an offset from the container's end, and reads the
   entries after it from there; encoding writes it after the entry before
   it, then the entries after it, then zeros to the distance, so that
   decoding finds each where encoding put it (see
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

..
   A new issue's reading goes in its own file, docs/issues/<kind>-<n>/
   reading.rst, not in this file, and a new --resolve-open name's rows
   in docs/issues/resolve-open/<name>.rst: the readings below and the
   table of open issues include lists that issue_includes.py makes
   from those files, so that branches that each add an issue never
   conflict over the same lines.  issue_includes.py makes the link
   target of each issue too, such as `undefined 41`_'s, which
   issue-links.rst after the readings holds.  issue_includes.py's head
   says what each file holds.

Undefined
---------

.. include:: issues/undefined-readings.rst

Incomplete
----------

Points found before incomplete issues had a kind of their own are among
the undefined ones, such as `reading-undefined-57`_.

.. include:: issues/incomplete-readings.rst

Ambiguous
---------

.. include:: issues/ambiguous-readings.rst

Contradictory
-------------

.. include:: issues/contradictory-readings.rst

.. include:: issues/issue-links.rst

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

Its value is a list of ``issue:resolution`` items. Items are separated
by a comma, or by a comma and exactly one space, so that
``overlap:runtime-error,unused-bits:must-be-zero`` and
``overlap:runtime-error, unused-bits:must-be-zero`` are the same. This is
so for the value of ``--match-implementation`` and ``--allow-behaviour``
too, and for the same lists given to the bridges and the editor. Any other
white space is an error that says which item it is in, its column in the
value and how to put it right: a space before a comma, two spaces or a
tab or new line after one, white space first or last in the value, and a
space inside an item. An empty value, or an empty item (two commas in a
row, or a comma before the first item or after the last), is an error that
says which item is empty. The option may be given more than once; the items
of every one add up, read in the order given, and when an issue
appears more than once, in one value or in several, its last
occurrence overrides every earlier one, so that
``--resolve-open overlap:runtime-error --resolve-open overlap:reject``
reads ``overlap`` as ``reject``. An unknown issue or resolution is an
error that lists the known ones.

Every issue but ``excluded-value``, ``missing-terminator``,
``trailing-data`` and ``undefined-arithmetic`` has
the resolution ``reject``, which
rejects a document only where the issue's readings would give it
different results: a document
that never reaches the gap is read as every reading reads it. Where that
depends on data seen only at run time, ``reject`` refuses the construct
that could make them differ. The table below gives what each issue's
``reject`` refuses. A refusal when the document is read is ``reject``,
and a failure while decoding or encoding is ``runtime-error``.
``excluded-value``, ``missing-terminator``, ``trailing-data`` and
``undefined-arithmetic`` have no ``reject``, and their default is
``runtime-error``, an exception the user approved for each: only a value
a packet holds or a program gives relies on them, never the document (see
`reading-undefined-97`_, `reading-undefined-102`_,
`reading-undefined-92`_ and `reading-undefined-47`_).

``reject`` is the default of every issue that has it but these, each an
exception the user approved. ``array-order`` defaults to ``row-major``,
as the schema says the document means; its other settings serve data
exchanged under an agreement made outside the document
(`reading-contradictory-50`_). ``path-scope`` defaults to ``upward``,
looking for a relative path from each enclosing SpaceSystem as Yamcs
does, although the Element Description reads as ``exact``: the user
chose to follow Yamcs here, an exception both to following the Element
Description where XTCE is silent and to never making another
implementation's behaviour the default, and a note asks the XTCE
committee to settle the point (`reading-undefined-91`_).
``frame-too-long`` defaults to ``truncate``, cutting a variable frame
stream's frame longer than the largest container it holds to that
container's size, an exception the user made to the rule that the most
restrictive reading is the default (`reading-undefined-193`_).
``base-size-pads`` defaults to ``not-padded``: a base's ``SizeInBits``
doesn't pad its part of a command that extends it, as XTCE's documents
settle the point; its ``padded`` serves only its ``tcsxtce-0`` pin,
giving what tcs-xtce 0 did (`reading-ambiguous-9`_).

A resolution may also be ``tcsxtce-<major>``, which takes the resolution
that tcs-xtce's major version ``<major>`` took by default. Defaults
change only with a major version, so a mission that names one keeps the
readings it was built with as later versions change their defaults while
XTCE is clarified. ``all:tcsxtce-<major>`` does so for every issue that
version had; issues added later keep their defaults, and a later item
for an issue overrides it, as in ``all:tcsxtce-0,overlap:reject``.
``tcsxtce-0`` gives the defaults of every version before 1.0, which
read some issues another way by default; 1.0 made ``reject`` the
default of every issue that has one but those above, and the table
below notes each issue whose default differed before it. ``tcsxtce-1`` gives 1.0's defaults. Only a major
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

   .. include:: issues/resolve-open-rows.rst

Matching other implementations: --match-implementation
------------------------------------------------------

Yamcs and space_packet_parser depart from some clear statements of XTCE
and the Element Description, and documents written for them rely on it
(`Documents written for other implementations`_).
``--match-implementation DEPARTURE:IMPLEMENTATION[,...]`` copies such a
departure, as that implementation makes it. It may be given more than
once, and with several items; an implementation's departures are
listed, and so copied, one by one, as a document written for it may
rely on only some. Without it, tcs-xtce follows XTCE. As for
``--resolve-open``, items are separated by a comma, or a comma and one
space, any other white space is an error, and so is an empty value or an
empty item (two commas in a row, or a comma before the first item or after
the last); the message says which item and where.

It is apart from ``--resolve-open``, which reads what XTCE leaves open:
a departure goes against what XTCE says. A tag given to both, as
``partial-byte-order`` may be (``--resolve-open
partial-byte-order:octet-groups`` reads `undefined 3`_, and
``--match-implementation partial-byte-order:yamcs`` and
``partial-byte-order:spp`` copy the layouts of Yamcs and
space_packet_parser, which the texts rule out), is an error, as is a
departure given two implementations that depart differently.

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
       it, where it is, and the namespace it is in; for XTCE 1.2's, it
       says that ``tcs-xtcee`` converts the document to XTCE 1.3, and for
       XTCE 1.1's, that tcs-xtce reads XTCE 1.2 and 1.3 only.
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
       under ``--resolve-open unused-bits:unchecked``. Under
       ``unused-bits:must-be-zero``, the bits after a packet's last
       entry are checked where the layout leaves them: after such a
       value, its last byte's most significant bits (``BC 0A`` for a
       12-bit ``0xABC``, whose unused bits are the ``0`` of ``0A``). A
       packet with such a value and any other bits no entry occupies,
       such as a gap a location leaves, is refused, as those bits are
       checked where the stream places them, which may be where such a
       value's are.
   * -
     - ``spp``
     - Reads and writes a ``leastSignificantByteFirst`` value of more
       than a byte that isn't whole bytes, most significant bit first, as
       space_packet_parser does (6.2.0, ``xtce/encodings.py``,
       ``IntegerDataEncoding._get_raw_value``): its own bits read as a
       big-endian number, then its bytes, padded to whole bytes at the
       most significant end, reversed, so that the value may need more
       bits than its ``sizeInBits`` (see `reading-undefined-3`_). Values
       of up to 128 bits. A ``leastSignificantBitFirst`` one is left to
       ``--resolve-open partial-bit-order``, unless
       ``--match-implementation bit-order:spp`` is given too.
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
   * - ``member-reference``
     - ``yamcs``
     - In a command, an ``ArgumentInstanceRef`` that gives the count of an
       array in an aggregate, naming a member of an aggregate around the
       array, is read as that member of each value of the aggregate, as
       Yamcs does since 5.11.9: the aggregates are searched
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
       as `reading-contradictory-66`_ says.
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
   * - ``alarm-bounds``
     - ``yamcs``
     - Takes an alarm range of the outside form as the closed range
       ``[min, max]`` of normal values, as Yamcs does: a value at an
       inclusive bound is normal, and one at an exclusive bound in alarm.
       Checked in Yamcs's ``XtceStaxReader.readFloatRange``,
       ``DoubleRange.fromXtceComplement``, ``DoubleRange.inRange`` and
       ``ParameterAlarmChecker.checkRange``, at Yamcs 5.14.2. Yamcs never
       reads ``rangeForm``; that is not copied, and a range without one
       is of the outside form, the schema's default
       (`reading-contradictory-33`_). Without it, an inclusive bound is
       in alarm, as the Element Description's example has it
       (`reading-ambiguous-13`_).
   * - ``command-container-base``
     - ``yamcs``
     - Makes a meta-command's ``CommandContainer`` without a
       ``BaseContainer`` extend its ``BaseMetaCommand``'s container, as
       Yamcs does: its ``MetaCommandContainerProcessor.encode`` encodes
       the ``BaseMetaCommand`` first whenever there is one. Checked in
       Yamcs's ``MetaCommandContainerProcessor.java`` (lines 38 to 54),
       at Yamcs 5.14.2. Without it, such a container is its own entries
       alone, as the Element Description says
       (`reading-contradictory-25`_).
   * - ``unit-inheritance``
     - ``yamcs``
     - Gives a type only the units of its own ``UnitSet``, never its base
       type's, as Yamcs does: its ``BaseDataType`` builder starts each
       type with an empty list of units, so the copy from the base type,
       made only where the list is missing, never happens. Checked in
       Yamcs's ``BaseDataType.java`` (lines 24, 35-36 and 86), at Yamcs
       5.14.3-SNAPSHOT (commit 36b935a, December 2026). Without it, a
       type with no units of its own has its base type's, as the Element
       Description's Table 4-1 has it (`contradictory 9`_).
   * - ``include-condition-outside-packet``
     - ``yamcs``
     - Takes a comparison in a telemetry entry's ``IncludeCondition`` on a
       parameter the packet doesn't carry as false, as Yamcs does
       (``skip-entry``), so that an entry whose condition is then false
       is left out; a warning, which Yamcs doesn't give, names each such
       comparison's container, entry and parameter when the document is
       read. Yamcs evaluates the ``Comparison`` with its
       ``ParameterInstanceRef``'s default ``relativeTo``,
       ``CURRENT_ENTRY_WITHIN_PACKET`` (``ParameterInstanceRef.java``,
       line 53), for which ``ProcessingContext.get`` ignores the cache of
       values from other packets (lines 211-217), so the result is
       ``UNDEF``; its ``ANDedConditions`` and ``ORedConditions`` carry
       ``UNDEF`` up, and ``SequenceContainerProcessor`` includes an entry
       only where the result is ``OK`` (lines 48-50). As a condition has
       no negation, that is the same as taking the comparison as false.
       Checked at Yamcs 5.14.2. No XTCE source reads it so: the Green
       Book takes the parameter's last recorded value (660.1-G-2, 3.4.4,
       pp. 3-17 and 3-18; 5.8.3 and 5.8.4, p. 5-29), and its 4.3.4.8.10.4 (p. 4-149) and Figure
       5-2, "Using IncludeConditions" (5.5, p. 5-17), give no outcome for
       an unknown value; the schema only defines the element. Without
       it, such a condition is refused as not supported yet
       (`reading-undefined-168`_).
   * - ``negative-size``
     - ``yamcs``
     - Reads binary data whose ``SizeInBits`` is negative as Yamcs
       5.14.2 does (commit be5f7d1; the user's decision Q-dp-7,
       2027-01-01). Its ``XtceStaxReader.readBinaryDataEncoding`` keeps
       the size as a 32-bit ``int``; one that doesn't fit is refused.
       Encoding writes all the bytes of the value, whatever the negative
       size (``DataEncodingEncoder.encodeRawBinary``, which takes "all
       the data" for a negative size). Data that a
       ``FromBinaryTransformAlgorithm`` decodes is offered the rest of the
       packet, and the algorithm says how much it takes, as Yamcs hands
       its algorithm the packet's buffer
       (``DataEncodingDecoder.extractRaw``). Other data, decoding, takes
       the size divided by 8, rounded toward zero, bytes, as
       ``DataEncodingDecoder.extractRawBinary`` does: none for ``-1`` to
       ``-7``, and for ``-8`` or less decoding fails with ``BadSize``,
       where Yamcs's array of a negative length throws. Entries may
       follow the data, in Yamcs as here. An array's elements, an
       aggregate's members and the copies of a repeated telemetry
       container are each read so, as Yamcs decodes each by the same
       path as a lone value (``SequenceEntryProcessor.extractArray``
       and ``extractAggregateDataType``,
       ``SequenceContainerProcessor.extract``) and encodes all the bytes
       of each element and member
       (``MetaCommandContainerProcessor.doEncodeRawValue``). Still
       refused: a negative size on a string, which Yamcs fails to decode
       (``DataEncodingDecoder.extractRawString``); in a container a
       command repeats, which Yamcs's
       ``MetaCommandContainerProcessor.encode`` doesn't repeat, leaving
       no behaviour to copy; its ``Yamcs:EmbeddedTc`` form, which Yamcs
       sizes by the embedded packet's own length
       (``PusCommandPostprocessor.findEmbeddedTcs``); and on a
       container's ``BinaryEncoding``, which isn't built yet.
       Without it, a negative size is invalid
       (`reading-undefined-52`_).
   * - ``packet-data-source``
     - ``yamcs``
     - Reads a container entry that places a parameter whose
       ``dataSource`` is ``ground`` as one that places a telemetered
       parameter (``ground-telemetered``), as Yamcs does: its
       ``DataSource`` enumeration says that a ground parameter is, from
       Yamcs's point of view, the same as a telemetered one
       (``DataSource.java``, lines 14-18), and it decodes one in a
       container as any other. Checked at Yamcs 5.14.2. A ``derived`` or
       ``local`` parameter still follows ``--resolve-open
       packet-data-source`` (`reading-undefined-170`_); the two can't
       both be given.
   * - ``condition-unplaced-argument``
     - ``yamcs``
     - Leaves out the ``IncludeCondition`` of an ``ArgumentRefEntry`` or
       a ``FixedValueEntry`` that compares an argument no entry places,
       so that the entry is always there (``include-entry``), as Yamcs
       does: its ``XtceStaxReader`` skips the ``IncludeCondition`` of
       those two entries unread (lines 4018-4019 and 4050-4051), and
       reads that of a ``ParameterRefEntry`` or a ``ContainerRefEntry``.
       A warning, which Yamcs doesn't give, names each such condition's
       meta-command, entry and argument when the document is read.
       Checked at Yamcs 5.14.2. Such a condition on another entry is
       read as XTCE says; Yamcs leaves the condition of an
       ``ArgumentRefEntry`` that compares a placed argument out too, which
       is not copied. Without it, such a condition compares the value the
       program gives the argument (`reading-undefined-171`_).
   * - ``constant-changed``
     - ``yamcs``
     - Delivers the value a packet holds of a parameter whose
       ``dataSource`` is ``constant`` for that packet, and keeps the first
       value, its ``initialValue``, as its current value
       (``keep-first``), as Yamcs does: its ``ProcessorData`` puts each
       constant's initial value in the last-value cache when the cache is
       made (``ProcessorData.java``, lines 137-143), and the cache gives
       that value for a constant ever after (``LastValueCache.java``,
       lines 43-45); a decoded value of a constant reaches the
       processor's subscribers (``ParameterProcessorManager.java``, line
       256) before the cache refuses to take it, throwing an exception
       (line 258, and ``LastValueCache.java``, lines 162-163). That
       exception also keeps the values decoded after the constant in the
       same packet out of the cache, and Yamcs logs it; neither is copied.
       A constant with no initial value is left out of the cache, and
       never has a current value. Checked at Yamcs 5.14.2. Until tcs-xtce
       keeps a table of current values, it delivers what ``--resolve-open
       constant-changed:update`` does (`reading-undefined-176`_); the two
       can't both be given.
   * - ``assignment-whole-and-part``
     - ``yamcs``
     - Takes, of a ``BaseMetaCommand``'s ``ArgumentAssignmentList`` that
       assigns an argument whole and an element or member of it too, the
       whole value, and leaves the parts out (``whole-only``), as Yamcs
       does: its ``MetaCommandProcessor`` matches each assignment to an
       argument by the argument's whole name, so that an assignment to a
       part names no argument. Checked at Yamcs 5.14.2. It needs the
       whole value of an aggregate or an array from an
       ``argumentValue``, which is read as ``--resolve-open
       assignment-whole-value`` says (`reading-undefined-179`_), and so
       refused unless that is ``json``. Without it,
       ``--resolve-open assignment-whole-and-part`` says which value the
       part has (`reading-undefined-173`_); the two can't both be given.
   * - ``fixed-value-short``
     - ``yamcs``
     - Refuses a ``FixedValueEntry`` whose ``binaryValue`` has fewer bits
       than its ``sizeInBits`` (``refuse``), as Yamcs does: its
       ``FixedValueEntry`` constructor throws an exception for one
       (``FixedValueEntry.java``, lines 27-31). Checked at Yamcs 5.14.2.
       Without it, the bits above the value are zero, with a warning, as
       the schema has it (`reading-ambiguous-3`_).
   * - ``polynomial-terms``
     - ``yamcs``
     - Reads a ``PolynomialCalibrator`` with two or more ``Term``
       elements of one ``exponent`` so that a later term replaces an
       earlier one (``override``), so only the last counts, as Yamcs
       5.14.2's ``XtceStaxReader.readPolynomialCalibrator`` keeps the
       coefficients in a map keyed by exponent. XTCE makes each ``Term``
       a term of the polynomial, whose coefficients of one exponent add
       (`reading-contradictory-86`_), which tcs-xtce does without it.
   * - ``spline-point-order``
     - ``yamcs``
     - Reads a spline's points as ``--resolve-open
       spline-point-order:step-above`` does, Yamcs's reading of what
       XTCE leaves open (`reading-undefined-118`_): sorted by raw value,
       and of two at one raw value, the earlier in the document gives the
       value at it, the later only above it. It covers the order of the
       points alone: Yamcs's ignoring of a spline's ``order`` and
       ``extrapolate``, and its encoding through a calibrator applied
       forwards, are not copied. Given with ``--resolve-open
       spline-point-order:step-above`` it agrees; with another reading of
       ``spline-point-order`` it is an error.
   * - ``constraint-sense``
     - ``yamcs``
     - Reports each transmission constraint as holding its command until
       its condition is true (``send_when_true`` true), as Yamcs 5.14.2
       does: its ``CommandQueueManager.TransmissionConstraintChecker.check``
       keeps a command pending while a constraint's criteria don't match.
       This is the Element Description's reading (660.1-G-2, 4.4.5.3.2,
       p. 4-171); the specification and the schema hold the command
       while the condition is true (`reading-contradictory-64`_).
   * - ``command-calibrator``
     - ``yamcs``
     - Evaluates an argument type's calibrator on the engineering value
       to give the raw value, and inverts it to decode, as Yamcs 5.14.2
       does: its ``ArgumentTypeProcessor.decalibrate`` takes the
       calibrator decoding uses from ``ProcessorData.getDecalibrator``,
       and ``NumericCalibratorProc.decalibrate`` evaluates it. This is
       the Element Description's reading (660.1-G-2, 4.4.2.1, p. 4-160),
       against the schema's, which tcs-xtce follows
       (`reading-contradictory-57`_). It covers argument types only: a
       ``CommandMetaData``'s parameter types are read as the schema
       says. A time argument's calibrator is refused under it (see
       `Known limitations`_).
   * - ``base-type-merge``
     - ``yamcs``
     - Inherits a type from its ``baseType`` as Yamcs 5.14.2 does: what
       the type gives replaces its base type's, elements as well as
       attributes, but for a data encoding of the same kind as its base
       type's, whose parts it gives replace the base type's one by one,
       and an empty enumeration list, which is its base type's; a data
       encoding where the base type has none is allowed. Yamcs's
       ``XtceStaxReader`` records the base type and
       ``BaseDataType.Builder.setBaseType`` links the type's encoding to
       the base type's. Without it, the type's attributes are its own and
       its elements are inherited as the Element Description's Tables
       4-1 and 4-2 say (`reading-contradictory-9`_).
   * - ``calibrator-this``
     - ``yamcs``
     - Reads a ``ThisParameterOperand`` in a
       ``MathOperationCalibrator`` as the raw value being calibrated
       (``raw``), as Yamcs 5.14.2 does: its
       ``MathOperationCalibratorFactory`` pushes the calibrator's input
       for the operand (``yamcs-core``, around line 98), and its
       ``XtceStaxReader`` refuses a ``ParameterInstanceRefOperand`` in a
       calibrator (``yamcs-xtce``, around line 1545), so the operand is
       the only way a Yamcs calibrator reaches its input. It covers every
       calibrator: a ``DefaultCalibrator`` or ``ContextCalibrator``, of
       a parameter or argument type, whatever the type is used for, a
       parameter, an aggregate's member or an array's element. An
       argument's calibrator is inverted to encode as without it, or,
       under ``--match-implementation command-calibrator:yamcs``,
       evaluated on the engineering value, which the operand then is.
       Without it, the schema makes the operand a calibrated value,
       never the raw one (XTCE 1.3 schema, line 2866), and
       ``--resolve-open calibrated-self`` reads it, refusing it by
       default (`reading-ambiguous-5`_). It doesn't change a
       ``ThisParameterOperand`` outside a calibrator, or a
       ``ParameterInstanceRefOperand`` naming the calibrated value of the
       parameter calibrated, which ``calibrated-self`` still reads.

The generated code's header names the departures copied. The run-time
codec takes the same values: in Rust, ``Resolutions::match_implementations``
on the ``Resolutions`` it is read with; in C,
``xtce_dyn_mission_read_match``; in C++, ``tcsxtce::Mission::make(docs,
resolve, dynamic, matched)``; in Python, ``Mission(docs,
match_implementation=[...])``. ``xtce_dyn_mission_read_allow`` takes
``--allow-behaviour`` too (`Structure and behaviour:
--allow-behaviour`_). ``xtce_dyn_mission_read_schema`` takes, besides,
the directory ``--schema-dir`` names (`Finding OMG's schema`_), as
``tcsxtce::Mission::make``'s last argument does in C++ and
``Mission(docs, schema_dir=path)`` in Python.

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
allowed. As for ``--resolve-open``, items are separated by a comma, or a
comma and one space, any other white space is an error, and so is an empty
value or an empty item; the message says which item and where. A build
with the ``behaviour`` feature evaluates every kind, whatever it says. The
run-time codec takes the same choice, in Rust as
``Options::allow_behaviour``, which ``Allowed::parse`` reads from the
option's values; in C, as the ``allowed`` argument of
``xtce_dyn_mission_read_allow``, whose refusal is
``XTCE_DYN_ERROR_ALLOW``; in C++, as the ``allowed`` argument of
``tcsxtce::Mission::make``; in Python, as ``Mission``'s
``allow_behaviour=[...]``. A build with the ``behaviour`` feature, as
the bridges are, takes the value and checks it, but evaluates every kind
either way.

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

   --resolve-open=calibrated-rounding:half-up,path-scope:upward
   --resolve-open=check-window-start:window-origin
   --resolve-open=spline-point-order:step-above

and space_packet_parser's with
``charset-byte-order:attribute-wins``.
Where either departs from a clear statement of XTCE, as both do in ignoring
``bitOrder``, tcs-xtce copies it only with ``--match-implementation``:
for Yamcs, every departure it copies::

   --match-implementation=element-namespace:yamcs,bit-order:yamcs
   --match-implementation=partial-byte-order:yamcs,utf-byte-order:yamcs
   --match-implementation=container-size:yamcs,system-parameters:yamcs
   --match-implementation=member-reference:yamcs,verifier-inheritance:yamcs
   --match-implementation=json-initial:yamcs,alarm-bounds:yamcs
   --match-implementation=command-container-base:yamcs,unit-inheritance:yamcs
   --match-implementation=include-condition-outside-packet:yamcs
   --match-implementation=negative-size:yamcs,packet-data-source:yamcs
   --match-implementation=condition-unplaced-argument:yamcs
   --match-implementation=constant-changed:yamcs
   --match-implementation=assignment-whole-and-part:yamcs
   --match-implementation=fixed-value-short:yamcs,polynomial-terms:yamcs
   --match-implementation=spline-point-order:yamcs,constraint-sense:yamcs
   --match-implementation=command-calibrator:yamcs,base-type-merge:yamcs
   --match-implementation=calibrator-this:yamcs

and for space_packet_parser,
``bit-order:spp,utf-byte-order:spp,partial-byte-order:spp``. Nor does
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
       last bits; it lays such data out in its ``SizeInBits`` exactly
       (`reading-incomplete-6`_).
   * - Character sets and byte order marks
     - Writes ``UTF-16`` and ``UTF-32`` in ``byteOrder``'s order after a
       mark that says so (`contradictory 1`_), always writes the mark and
       refuses a string without one, and refuses a character set the
       schema doesn't list. Copies Java's marks and orders with
       ``--match-implementation utf-byte-order:yamcs``.
   * - A container's ``BinaryEncoding``
     - Pads the command to its container's ``SizeInBits``; copies this
       with ``--match-implementation container-size:yamcs``.
   * - ``FixedValueEntry``
     - Copies Yamcs's refusal of a value with fewer bits than its size
       with ``--match-implementation fixed-value-short:yamcs``
       (`ambiguous 3`_).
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
   * - A spline that doesn't extrapolate
     - Refuses a raw value outside such a spline's points
       (`undefined 96`_).
   * - A spline's ``order`` is never read
     - Reads ``order``: order 0 is flat between the points, and a higher
       order is read as ``--resolve-open spline-order`` says
       (`ambiguous 6`_).
   * - Spline points sorted, and two at one raw value
     - Takes Yamcs's reading of `undefined 118`_ with ``--resolve-open
       spline-point-order:step-above`` or ``--match-implementation
       spline-point-order:yamcs``, but refuses the splines Yamcs gives
       NaN for.
   * - A command's calibrator applied forwards
     - Takes Yamcs's reading of `contradictory 57`_ with
       ``--match-implementation command-calibrator:yamcs``.
   * - A calibrator's ``ThisParameterOperand`` is its input
     - Takes Yamcs's reading of `ambiguous 5`_ with
       ``--match-implementation calibrator-this:yamcs``.
   * - The size of a string
     - Reads it the same way: the size tag and terminator are inside
       ``maxSizeInBits`` (`undefined 12`_).
   * - Inheriting through ``baseType``
     - Takes Yamcs's reading of `contradictory 9`_, which lets a type
       redefine its base type's elements too, with
       ``--match-implementation base-type-merge:yamcs``.
   * - Instance 0
     - Neither of the ``instance-zero`` resolutions copies both of
       Yamcs's readings (`contradictory 28`_).
   * - Relative paths searched upward
     - Takes Yamcs's reading of `undefined 91`_ by default
       (``--resolve-open path-scope:upward``), by the user's decision.
   * - A meta-command always extends its base's container
     - Copies Yamcs's reading of `contradictory 25`_, a
       ``CommandContainer`` without a ``BaseContainer`` extending its
       base's, with ``--match-implementation
       command-container-base:yamcs``.
   * - Alarm range bounds and ``rangeForm``
     - Follows the Element Description on the bounds (`ambiguous 13`_);
       copies Yamcs's reading of them with ``--match-implementation
       alarm-bounds:yamcs``.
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
     - Copies this with ``--match-implementation partial-byte-order:spp``,
       for most significant bit first values, since space_packet_parser
       ignores ``bitOrder``, or for every value with
       ``--match-implementation bit-order:spp`` too. With them
       and ``--resolve-open charset-byte-order:attribute-wins``
       (`contradictory 1`_), tcs-xtce gives the values
       space_packet_parser gave for every packet of ``tests/interop``.
   * - No byte order mark
     - Copies this with ``--match-implementation utf-byte-order:spp``.

``make samples-check`` reads the public documents that page lists, and
``tests/external/expected.txt`` records what tcs-xtce makes of each, with
Yamcs's readings above but ``spline-point-order:step-above``, the Yamcs
departures ``element-namespace``, ``system-parameters``,
``verifier-inheritance`` (which copies Yamcs's code, where its
documentation says otherwise), ``alarm-bounds``, ``fixed-value-short``,
``base-type-merge``, ``command-container-base``, ``calibrator-this`` and
``negative-size``, and, for the other issues, ``all:tcsxtce-0``.

.. list-table:: What tcs-xtce makes of the public documents' departures
   :header-rows: 1
   :widths: 35 65

   * - Departure (`Public documents
       <xtce-implementation-issues.html#public-documents>`__)
     - What tcs-xtce does
   * - Binary data of size ``-1``
     - Refuses the document as invalid, unless ``--match-implementation
       negative-size:yamcs``, which reads it as that departure's entry
       says, and refuses ``Yamcs:EmbeddedTc``.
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
Yamcs and space_packet_parser on them. With ``--match-implementation
partial-byte-order:spp``, tcs-xtce gives the values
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
* libxml2 2.9 or later with its development files (``libxml2-dev``,
  ``libxml2-devel``), which every document is checked against its schema
  with, and libclang (``libclang-dev``, ``clang-devel``), which the
  ``libxml`` crate's bindgen reads libxml2's headers with;
* clang, only for the examples' link-time optimized builds, which
  ``make examples`` makes beside the others where clang is installed, and
  ``make size-report``, which compares their sizes; any clang no newer than the
  LLVM of rustc (``rustc -vV``), since rustc's own linker joins the two;
* ``rst2html`` (python3-docutils) and ``pandoc`` for the pages ``make test``
  checks, the ``docutils`` Python module (in the same package, or
  ``pip install docutils``) for ``make xref-check``, and Doxygen, with Graphviz's ``dot`` for its graphs, for the C
  and C++ program documentation, which ``make test`` makes to check that
  no documentation tool warns;
* Pygments (python3-pygments, or ``pip install pygments``), which docutils
  highlights the manuals' code blocks with; the committed pages are built
  with docutils 0.22.4 and Pygments 2.19.2, and other versions write
  different pages, which ``make test``'s page check reports;
* ``pdftotext`` (poppler-utils), which ``make test``'s copy check reads the
  XTCE references' PDFs with;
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

`CCSDS 660.0-B-2`__, *XML Telemetric and Command Exchange (XTCE)*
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

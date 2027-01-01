=================
tcs-xtce Design
=================

.. contents:: Contents
   :depth: 2
   :local:

Goals
=====

tcs-xtce is flight software, and these goals are set with that in mind.

1. Libraries in Rust, C/C++ and Python that serialize and deserialize
   XTCE data, with data structures and functions in each language.
2. **Data structures that programs in different languages can
   exchange**, defined once in XTCE. The packets are bit-packed, with
   nothing in them but the field values, and both ends check that they
   use the same definition by comparing digests (``xtce-digest``),
   rather than describing the data in every message as JSON and
   Protocol Buffers do.
3. Serialization into **managed buffers**. These are preallocated and
   kept alive for exactly as long as the data structures that use them.
4. Everything comes from the **official XTCE documents**. A top-level
   ``make`` downloads them into ``references/``, and code is generated
   from them rather than written by hand.
5. All code keeps its lines within 80 columns, generated or not. Rust
   follows ``rustfmt`` (with ``max_width = 80``), checked as code is
   added; C and C++ indent with tabs, 8 columns wide, as the Linux
   kernel does and ``.clang-format`` sets.

There are two meanings of "serialize XTCE data", and the project
implements both:

* **The XML binding** maps the XTCE *schema* to native types, and reads
  and writes XTCE *documents*.
* **The packet codecs** read *one mission's* XTCE document and generate
  native types, with encoders and decoders for the *binary packets* that
  document describes. This layer is built on the first: the parser,
  ``tcs-xtce``, reads the mission with the generated Rust binding.

Overview
========

::

   references/Makefile ── curl ──> SpaceSystem.xsd, XTCE.pdf, xml.xsd, catalog.xml
                                        │
             rust/tcs-xtce-binding      │  (XSD → model → binding → emitters)
                                        ▼
   tcsxtce-parse/src/generated.rs   tcsxtce.h + tcsxtce-parse-c/src/generated.rs   python/tcsxtce_parse/generated.py
                    + hand-written: buffer, xml reader/writer, document (Rust; C and Python call it)
                                        │
                                        │  mission.xtce (any XTCE 1.3 document)
    tcs-xtce (rust/src, tcsxtce-parse)  ▼  (reads it with the Rust binding)
            <mission>.rs            <mission>.h (C and C++)         <mission>.py
                    + hand-written runtimes: tcsxtce::packet / tcsxtce.h / tcsxtce.packet

Each language has two parts:

* a small **hand-written runtime**: buffers, an XML reader and writer,
  and the packet bit reader and writer, written once, in Rust, which C,
  C++ and Python reach through libraries of their own (``libtcsxtce`` and
  ``libtcsxtce-parse``, the Python extension modules);
* **generated code** that only calls into the runtime.

The XML binding's generator, ``rust/tcs-xtce-binding``, and the parser,
which generates the packet codecs, are written in Rust. Each emits text
for all three languages from a single language-neutral model, so the
three outputs can't drift apart.

Fetching the references
=======================

``references/Makefile`` downloads the OMG XTCE specification page and
picks the highest version it links to. It then downloads that version's
``SpaceSystem.xsd`` and ``XTCE.pdf`` and records the version in
``VERSION``.

The schema imports the W3C ``xml.xsd``. That file is downloaded too, and
``catalog.xml`` maps its URL to the local copy, so ``xmllint`` validates
offline (``--nonet``).

The top-level ``make references`` always checks for a newer release.
Other targets download only when nothing has been downloaded yet.

The XML binding (rust/tcs-xtce-binding)
=======================================

Pipeline
--------

``xsd.rs`` — parse
   Reads ``SpaceSystem.xsd`` into a language-neutral model of named
   simple and complex types, elements, attributes, sequences and
   choices. ``complexContent`` extensions are flattened, so a derived
   type holds all inherited content. Any XSD construct the model can't
   represent raises an error. A future schema can therefore fail the
   build, but never produce a binding that silently drops content.

``binding.rs`` — bind
   Turns each complex type into a record of fields. A field is an
   attribute, text content, a child element, or a ``<choice>``, and has
   a cardinality: ONE, OPT or MANY. The binding is then checked and
   annotated:

   * **Lookahead.** For every content model, it checks that the next
     element's name alone decides which field it belongs to. This one
     element of lookahead lets the generated readers be simple pull
     parsers with no backtracking.
   * **Recursion.** Strongly connected components of the type graph are
     computed with Tarjan's algorithm. Fields that close a cycle are
     *boxed* (``Box<T>`` in Rust, a pointer in C) so that types
     have a finite size.
   * **Order.** Types are emitted in dependency order, which C needs.
   * **Defaults.** Every required choice gets a default alternative. The
     default is chosen by a cost function (the size of the smallest valid
     instance, with ``min × cost`` for repeated fields), which guarantees
     that default values are finite and schema-valid.

``emit_rust.rs``, ``emit_rust_handler.rs``, ``emit_python.rs``, ``emit_pyo3.rs`` — emit
   Generate the types, enumerations with their lexical forms, one reader
   and one writer per record and choice, the typed callbacks of reading,
   and the conversions between the Rust tree and the Python classes. The
   Rust output is run through ``rustfmt``.

``emit_c.rs`` — the C binding
   Generates what libtcsxtce-parse gives C and C++ from one description
   of each field: the C structs of the tree, one per element type a
   document can hold, and one per ``<choice>`` (a ``kind`` and a pointer
   for each alternative); each enumeration as an ``int32_t`` and its
   constants; the table of typed callbacks, ``xtce_observer``; and the
   Rust of ``rust/tcsxtce-parse-c`` that lays the same structs out with
   safer_ffi, makes them from the reader's parts, calling the callbacks,
   and turns a C tree back into the Rust one to write it. The C
   declarations go between the ``@generated-begin`` and ``@generated-end``
   lines of the hand-written ``cpp/include/tcsxtce.h``. safer_ffi can't
   lay out a type that holds itself, so every pointer from one struct to
   another goes through an opaque wrapper with the struct's layout.

``tcs-xtce-format`` — wrap
   Keeps generated code within 80 columns, for every language, after the
   emitters (and ``rustfmt``) have run. It breaks long lines inside
   brackets, splits string literals into adjacent literals (Rust: with
   backslash-newline continuations, which ``rustfmt`` keeps), moves
   trailing comments above their line and rewraps comments and
   docstrings. ``tcs-xtce`` uses it for the packet codecs too.

``pyalign`` — lay out Python
   Lays out the Python that ``wrap.py`` has broken, and the hand-written
   Python, in one compact aligned style: continuation lines under the
   bracket they continue, packed items, and closers at the end of the last
   line. It is a pretty-printer in the style of Wadler's: each statement
   becomes a document of text, places to break and groups, and each
   bracket offers two layouts, aligned and hanging. It keeps the aligned
   one unless the hanging one fits where it doesn't or avoids a staircase
   of nested breaks. It also puts long values and conditions in
   parentheses and splits long strings, and it checks that the code's AST
   is unchanged.

``sample.rs`` — sample
   Generates test documents from the model. Together they use every
   element slot of every type reachable from ``<SpaceSystem>`` (834 of
   834), and every alternative of every choice. The generator prefers
   alternatives not yet covered, and respects range-restricted numbers,
   fixed values and the schema's ``xs:key`` constraint on message
   names. Every sample is checked with ``xmllint``.

Reading and writing
-------------------

* **Rust** parses *in place*. ``Reader`` is a pull parser over the
  bytes of the document's input buffer. Element names, attribute values
  and text are slices of that buffer, so data is only copied when it is
  stored in a field. Entities are decoded only when a value contains
  them.
* **Python** reads and writes through the Rust: its extension module,
  ``tcsxtce_parse._native``, runs the Rust reader and writer and converts
  between the Rust values and the Python binding's classes, so Python
  reports the same errors, at the same lines, as Rust. Its typed
  callbacks are the Rust reader's too: the binding generator writes an
  implementation of the Rust ``Observer`` whose callback for each element
  type converts the element and calls the Python handler's method of the
  same name, if it has one.
* **C and C++** read and write through the Rust too: libtcsxtce-parse
  reads with a handler that makes each element's C struct from its parts,
  children first, calling the callbacks of an ``xtce_observer`` as it
  goes, and writes a C tree by turning it into the Rust tree.
* **Writers** append directly to the output buffer. Attribute and text
  escaping is the same in every language.

Doubles must print identically in every language. They use the
shortest string that reads back to the same value, in Python ``repr``
style:

* Python uses ``repr``.
* Rust takes the shortest digit count from ``{:e}``, then re-formats at
  that precision.

The re-formatting step matters when two candidates of that length are
equally close to the exact value. Rust's shortest formatter may then
pick either one, while precision formatting rounds the exact binary
value half to even, as Python does. The packet tests found such a
case (the binary32 value -830.72296142578125), and a check of 200,000
random doubles gave identical output in every language.

Error handling
--------------

Malformed or schema-invalid input raises ``tcsxtce_parse::Error`` (Rust)
or ``tcsxtce.XtceError`` (Python), with a 1-based line number. In C, the
function fails, giving NULL or ``XTCE_PARSE_FAILED``, and fills in the
``xtce_parse_error`` it was given with the Rust message, line and column;
C++'s give it as the ``tcsxtce::Error`` of a ``std::expected``.


Managed buffers
===============

A ``Buffer`` (``ManagedBuffer`` in Python) owns one allocation, made in
advance:

* Clearing it resets the length but keeps the memory.
* Loading or writing reuses the existing capacity, and grows it only
  when needed.
* Rust builds ``Buffer`` on ``Vec<u8>``, whose ``clear()`` keeps
  capacity. Python uses a ``bytearray`` and its own length counter,
  writing with slice assignment.

Buffers are *owned*, never global:

* A ``Document`` owns an input and an output buffer.
* A packet ``Codec`` owns an input and an output buffer, sized from the
  generated ``MAX_BYTES``.

Their lifetime is therefore that of the owning object. Rust frees them
on ``Drop``, and Python on garbage collection or explicitly with
``close()`` / ``with``.

Results are **views into the buffers**: ``&[u8]`` and ``memoryview``. They stay valid until the owner
next changes. Python's ``ManagedBuffer`` refuses to grow while a view is
held, because a ``bytearray`` can't be resized while exported. This is
why the API hands out views for use in ``with`` blocks.

A test in each language checks that the capacity stays the same across
repeated loads and serializations. One such test found that Python's
``load_from`` grew the buffer on every reload; it now fills the existing
allocation first.


The packet codecs (tcs-xtce)
============================

Code generation or interpretation
---------------------------------

There were two ways to build a packet codec:

* **Interpret** a mission database at run time in each language.
* **Compile** it once into code.

``tcs-xtce`` compiles, for three reasons:

* **The difficult part is written once.** Name resolution, container
  inheritance, include flattening, criteria analysis and size bounds are
  done once, in Python. Each language only needs simple straight-line
  code and a small runtime. An interpreter would need all of that logic
  in each of the three languages.
* **The data structures are typed.** Users get ``Housekeeping { mode,
  temperature, ... }`` instead of a map of names to dynamic values.
  Mistakes in field names or types become compile errors in Rust and C++.
* **It fits the original goal** of "data structures and methods per
  language", and flight or ground software can use it without parsing
  XML at run time.

The cost is that a database change requires regenerating the code, as
for the XML binding.

The command line, ``rust/src/cli.rs``, writes one language per run
(``tcs-xtce INPUT... OUTPUT --lang LANG``). The emitters live in
``rust/src/emit``, and the reader, the model and the compiling of the
mission they work from in ``rust/tcsxtce-parse``.

One header for C and C++
------------------------

``--lang c`` and ``--lang c++`` write the same file: C11 that also
compiles as C++. A separate C++ API would be a second emitter and a
second runtime to keep bit-identical with the others, for little gain.
C++ can call a C API directly, but C can't call a C++ one. Writing that
header means:

* **Names** carry a prefix (``demo_``), because C has no namespaces.
  The generated names never contain ``_`` themselves (types are
  CamelCase, functions lowercase suffixes, labels upper case), so
  ``<prefix><Type>_<member>`` can't collide.
* **Errors** are returned codes plus an ``xtce_pk_error``, because C has
  no exceptions. Generated code propagates them with ``XTCE_PK_TRY``.
* **Storage** is fixed. Strings are ``{len, data[N + 1]}`` with ``N``
  the encoding's capacity, binary values are ``data[N]``, and optional
  fields have a ``has_`` flag. Encoding writes into a buffer the caller
  supplies, typically ``*_MAX_BYTES`` long. Nothing is allocated, which
  suits flight software.
* **Portability.** The header uses only constructs valid in both
  languages: no designated initializers, compound literals or implicit
  ``void*`` conversions. ``XTCE_PK_ZERO`` gives ``{0}`` in C and ``{}``
  in C++. The tests and the example build every C source both ways, and
  the cross-language check runs both builds.
* **Double formatting** can't use C++'s ``std::to_chars``. The C
  runtime takes the shortest ``%.*e`` precision that round-trips through
  ``strtod``. Like Rust, it then has ``printf`` round the exact value,
  which matches Python's ``repr``.

Parser pipeline
---------------

``rust/tcsxtce-parse/src/compile`` turns the mission's documents, loaded
with the Rust binding, into the model in ``model.rs``:

**Indexing and name resolution.**
   Parameter types, parameters, argument types, containers and
   meta-commands are indexed by SpaceSystem path. A mission may be split
   across several documents; the root SpaceSystem of each is indexed at
   the top of one tree, as Yamcs loads a list of documents, so a path's
   first name is a document's root SpaceSystem. References are resolved
   in the following order:

   * absolute paths;
   * relative paths, from the current SpaceSystem, and, as
     ``--resolve-open path-scope`` says, from each enclosing one too, as
     Yamcs looks them up (the default, by the user's decision), from the
     current one only, as the Element Description reads, or refused
     where only the search upward finds them;
   * unqualified names, from the current SpaceSystem, then, as
     ``--resolve-open name-scope`` says, from each enclosing one, as the
     Element Description says, or from the current one only, as the
     schema says, or refused where only the search upward finds them.

   The mission is named for its last document, so that the documents it
   builds on can be listed first; otherwise the order of the documents
   changes nothing.

   A type with a ``baseType`` is its base type with the attributes and
   child elements it gives replacing the base's, whole: nothing is merged
   below a child element, which keeps the rule simple to state and
   matches how the PUS mission uses it (a type that only renames
   another). A ``CommandContainer`` without a ``BaseContainer`` in a
   meta-command with a base extends the base meta-command's container, as
   Yamcs reads it; XTCE doesn't say, and the alternative, a command that
   drops its base's header, isn't useful.

**Types** (``VType``).
   Each parameter or argument type becomes an engineering kind (``int``,
   ``float``, ``enum``, ``bool``, ``string``, ``binary``), plus:

   * an encoding (``IntEnc``, ``FloatEnc``, ``StringEnc``,
     ``BinaryEnc``);
   * an optional calibrator (``Polynomial`` or ``Spline``).

   A calibrated integer keeps the ``int`` kind; ``eng`` holds the type's
   ``sizeInBits`` and ``signed``, which size the generated field instead
   of the encoding. A binary value with a negative XTCE size, under
   ``--match-implementation negative-size:yamcs``, has a ``BinaryEnc``
   with ``rest`` set, the size in ``negative`` and a bound of the
   mission's ``max_field_bits``: encoding writes all the value's bytes,
   and decoding reads the bytes Yamcs reads, none or a failure, as the
   runtimes' ``negative_bytes`` gives them; entries may follow it.

   Schema defaults are filled in here: 8-bit unsigned integers, 32-bit
   IEEE floats, ``previousEntry`` locations, a ``00`` terminator (a zero
   code unit in UTF-16 and UTF-32) and 16-bit size tags. Time types become ``float`` seconds, with
   ``scale``/``offset`` as a linear calibrator.

**Calibrators that use other values.**
   Context calibrators and math operations that read other values of the
   packet are compiled unbound, as part of their type, like sizes from
   other fields. Each packet entry binds a copy to the values decoded
   before it: criteria become terms on those values, and operands
   references to them. Types inside aggregates are shared by every packet
   that uses the aggregate, so a calibrator there can't be bound to one
   packet's values, and the parser rejects it.

**Items.**
   A container's entry list becomes a flat list of items:

   * ``Value`` reads or writes one parameter or argument, through a
     ``Local``;
   * ``Seek`` applies a location offset;
   * ``Mark`` records the start of an included container, for
     ``containerStart`` offsets;
   * ``Fixed`` is a constant bit pattern;
   * ``Pad`` is the padding up to a container's fixed size;
   * ``Cond`` is an ``IncludeCondition`` block.

   ``ContainerRefEntry`` is flattened in, so generated structs have no
   nesting to navigate. A repeated one is the exception: it becomes a
   ``Value`` holding an array of an aggregate (see Aggregates).

**Nodes.**
   Each container or meta-command becomes a ``Node`` with:

   * its base;
   * its own items;
   * the ``Criterion`` list that selects it relative to its base;
   * its children.

   Argument assignments become ``==`` criteria. This turns command
   inheritance into the same structure as telemetry inheritance, so one
   code path handles both.

**Fields.**
   For each concrete node:

   * Every ``==`` criterion along the chain *fixes* its local. Fixed
     locals are not fields: they are written automatically and checked
     when decoding.
   * The remaining locals, in packet order, are the struct's fields.
   * Names are deduplicated per struct.

**Bounds.**
   ``max_bits`` walks the items with the largest size of each value (the
   maximum for variable strings). This gives ``MAX_BYTES``, which
   ``Codec`` uses to preallocate.

**Unsupported constructs**
   raise ``Unsupported`` with the construct and where it occurs. The
   failure applies to that node and its descendants only.
   ``--skip-unsupported`` leaves those nodes out. Otherwise every failure
   is reported and generation stops.

Generated code
--------------

For each concrete node the emitters write:

* the struct;
* ``decode``, which reads the whole chain into numbered locals
  (``v12``), checks every criterion, then builds the struct;
* ``encode_into``, which checks the criteria that involve fields, then
  writes the chain, using fixed values where needed;
* the canonical text form.

For each tree they write a *kind*. Its ``decode`` reads the root's
items once, then descends through nested ``if`` blocks: one per child,
testing the child's criteria in document order. Each child's items are
read only after its criteria pass. Decoding therefore never reads a
field twice and never backtracks, and the first matching child wins.
This is the usual reading of XTCE when several children match.

Locals keep engineering values. Criteria are compared on those values.
Comparisons on raw values are accepted only where raw and engineering
values are numerically equal (uncalibrated integers, enumerations and
booleans).

Bit and byte order
------------------

XTCE itself says only that ``bitOrder`` describes "the bit ordering of
the encoded value" and that a byte order list views the value's bytes as
memory, first byte at address 0. Its CCSDS Element Description, CCSDS
660.1-G-2, says more: ``bitOrder`` says "whether the Most Significant Bit
(MSB) or Least Significant Bit (LSB) is the first bit in the stream", and
for a ``leastSignificantBitFirst`` value with bytes most significant
first, "Within each byte in this construction, the bits are ordered from
low-bit first to high-bit." tcs-xtce follows XTCE and the Element
Description first, then Yamcs where they are silent, and refuses what
none of them defines. So every field occupies the container bits its
location gives, numbered from the first sent, the most significant of
each octet; its bits are taken in groups of 8 from its start, each group
read in the bit order, and the groups combined in the byte order.

Neither document places the short group of a value of more than a byte
that isn't whole bytes, unless it is big endian and most significant bit
first, a plain bit string. Yamcs, the only implementation that defines
one, lays such little-endian values out as C bit fields on a
little-endian machine, numbering each octet's bits from its least
significant end, which moves the value off the bits its location gives;
it ignores ``bitOrder``. So the parser refuses those values, in
``byte_order``.

Decoding a test document with every order, at sizes of 1 to 32 bits
starting on and off byte boundaries, with Yamcs 5.14.1 and
space_packet_parser 6.2.0 (November 2026) gives, for the values tcs-xtce
accepts:

* big endian, most significant bit first: the same values in all three;
* little endian, most significant bit first: the same values in tcs-xtce
  and space_packet_parser; Yamcs agrees only on whole bytes that start on
  a byte boundary, since its C bit-field layout moves a byte or less, or
  bytes that start off a boundary, away from the first bits in the stream
  that the Element Description's byte order gives;
* ``leastSignificantBitFirst``: tcs-xtce alone follows the Element
  Description, as the other two ignore ``bitOrder``.

The runtimes keep the plain ``be`` and ``le`` for the common cases and
call the general ``ordered`` only for the others, so ordinary packets
pay nothing for it.

Containers
----------

A ``BinaryEncoding`` ``SizeInBits`` is padding when the entries' extent
is fixed, and otherwise a ``Fill`` item: pad from where the entries end
to the size, after checking they don't go past it, since XTCE says the
data is "always within that maximum size". The same item serves a size
that another value gives. A ``containerEnd`` location is resolved at
compile time into a location from the start, which is why it needs a
container of fixed size: with a varying size, the end would depend on the
entries being placed. The exception is the packet itself, whose end
decoding knows before it reads anything; a ``TailSeek`` moves there, and
encoding, which makes the end, places the entry so that the packet ends
on a byte boundary the offset after it, as decoding will find it. That
only works for the packet's last entry, so ``check_tail`` insists on it,
unless ``--resolve-open end-not-last:fit`` lets entries follow it: a
``Mark`` after the entry and a ``Fill`` to the offset from it, at the end
of the entry list, make the entries after it fit in the offset, and
``check_tail`` follows the entry to its ``Fill``. A ``TailSeek`` is
``ahead`` under ``overlap:runtime-error``, where a value gives its
distance or the entry's size (which ``overlap`` doesn't cover: the
user's decision, 2026-12-27), and where it only checks that an entry
already read ended in time; otherwise the runtimes'
``seek_end_back`` moves back over bits already read, as
``overlap:overwrite`` reads them, and ``may_overlap`` takes any such
``TailSeek`` with bits placed before it as one that may overlap, since
only the packet says where its end is.

In a container whose ``SizeInBits`` another value gives, ``end_seek``
binds that value and makes the entry a ``Seek`` from the container's
start of that size less ``back``, the entry's own bits and its offset.
It is ``ahead``: the runtimes' ``seek_ahead`` fails with ``BadPosition``
rather than move back over the entries before it, which a plain
``Seek`` would do for a size too small to hold them.

An entry whose own size varies can be placed from an end too, when
values decoded before it give that size: an array of fixed-size elements
(a repeated segment is one) whose count or ``Offset`` another value
gives, or a string or binary value whose size one does. ``span_of``
describes it as a ``Span``, ``count`` pieces of ``each`` bits with
``gap`` bits between, and the ``Seek`` or ``TailSeek`` goes back that
many bits as well, computed by the runtimes' ``span_bits`` from the bound
values. Such a ``Seek`` is ``ahead`` even in a container of fixed size,
since a large count could otherwise move it back over earlier entries,
and every pass that works out positions at compile time treats it, like
a ``Seek`` whose offset varies, as placing nothing it can know
(``Seek.varies``). An entry whose size only decoding it tells -- a
terminated string, say -- still can't be placed from an end: its start
would depend on itself.

A ``nextEntry`` location is an ``EndSeek`` in the other direction: the
parser holds a ``NextSeek`` until the next entry's location is known,
then makes it a place back from that entry's container-start or
container-end location; an entry that follows on, with no fixed address,
is refused (660.1-G-2 5.3.2.2.5). An entry whose size values give
goes back by a ``Seek.span``, as one placed from an end does; one whose
size only decoding tells, under ``next-self-sized:after-previous``,
stays where it is, and the next entry's ``Seek`` is made ``ahead``, so
it fails if the entry ran past it.

An included container with a ``BaseContainer`` is flattened, bases
first, like a packet's inheritance chain, and its ``RestrictionCriteria``
become a ``Require`` item checked where they stand, because an included
container is chosen by the document, not by dispatch, so the criteria
can only confirm it. ``NextContainer`` is a stream-level condition, and
XTCE leaves unsaid which packet must follow and what happens when
another does (contradictory 18), so the parser refuses it by default;
under ``--resolve-open next-container:direct-only`` it keeps the
container out of its base's dispatch rather than pretend to evaluate it.

A command container's ``IncludeCondition`` and ``RestrictionCriteria``
reuse the telemetry machinery: conditional items, and criteria that fix
the values they compare with ``==``, like argument assignments.
Containers a command includes, from a ``CommandContainerSet`` or from
telemetry, are flattened by ``tc_include`` the same way, with a ``Mark``
at their start and a ``Require`` for each base's criteria. The parser
looks them up in ``tc_containers``, which holds the
``CommandContainerSet``\ s' containers and then telemetry's. A
``CommandContainer`` whose ``BaseContainer`` names one of them, rather
than its base meta-command's container, starts with that container's
items. A ``SizeInBits`` adds the same ``Pad`` or ``Fill`` as in telemetry.
Each ``CommandContainerSet`` container is also compiled as a packet of
its own by ``tm_node``, after telemetry's containers, with the compiler's
``tc_family`` set so that its references may name ``tc_containers``;
``container_table`` gives the table a reference is looked up in. A node
whose base is telemetry's isn't adopted by it, and a node that fails
isn't listed among the unsupported roots, as commands may still include
the container.

A ``ContainerRefEntry`` naming another meta-command's container, which
``tc_containers`` doesn't hold, is flattened by ``mc_include``: the
container it extends first (recursively, for a base meta-command), then
its own entries, read with that meta-command's argument scope. Its
argument assignments become a ``Require`` marked ``fixes``. Outside a
``Cond``, ``_finish`` treats those like a command's own ``==`` criteria
and fixes the values, so callers needn't set what the included
meta-command assigns; inside one they stay checks, since a fixed value
of an optional field would have nowhere to be absent. Unlike a
command's own assignments they don't select the command when decoding:
the document chose the included container, so the assignments can only
confirm it.

A transformed container is a ``Transform`` item holding the items whose
bits it transforms. Decoding reads its bytes and swaps in a reader over
what the transform makes of them, so its items are read with the same
code as any others; encoding writes them in place, then replaces their
bytes with the transform's, working in the output buffer after them,
which ``max_bits`` counts. ``walk`` splices a Transform's items in for
everything that looks at values, and keeps it whole (``inner=False``)
for everything that places bits on the wire.

A repeated container's copies are aggregates (``container_type``),
whose members are the copy's values, for the struct each language
holds a copy in. ``aggregate_of`` also keeps the copy's entries with
the aggregate, as a ``CopyBody``: the items, from the Mark at the
copy's start, inside a Transform when the container has transform
algorithms (``copy_transform``); a ``CopyField`` for each member,
saying which Local among the items holds its value, or, for a
transformed container the copy includes, which members of its own; and
the copy's size, largest size and alignment, which ``static_end``,
``measure`` and ``copy_alignment`` work out from the items, and
``fixed_bits``, ``most_bits``, ``item_bits`` and the alignment check
use. Every codec decodes and encodes a copy by its items, as it does a
container's: ``walk_read`` and ``walk_write`` open a loop over the
copies (``open_copies``, ``open_write_copies``) and walk the items in
it; decoding builds each copy from the values its items decoded, and
encoding maps each item's value to the copy's member holding it, or to
what the copy is fixed at. The run-time codec does the same with the
values of the plan's Locals (``Dec::copies``, ``Enc::copies``). So a
copy's entries can be placed as a container's are: by locations that
vary or overlap, in containers whose size varies, in segments, and in
transformed data of any size. An entry an ``IncludeCondition`` holds
makes an ``optional`` member (``with_conds``), which the run-time codec
stores as a ``Val::Maybe`` made with the copy's storage, so that
decoding allocates nothing; ``gather`` marks it present when the copy's
entries gave a value, and ``scatter`` leaves its Locals absent when it
holds none, so the condition decides alone. ``walk_copies`` flattens items as ``walk``
does and goes on into copies' items, for what must see every value.
``container_type`` compiles a repeated container once, with nothing in
scope, unless its entries read a value outside it; then it compiles it
again for each container including it, with that container's values
before it in scope, and gives each such copy type after the first the
first as its ``origin`` (``copy_origins``), so that every language
holds all of them in one struct.

``wrap_transform`` also places a transformed container's checks: its own
``ErrorDetectCorrect``, from its start mark to a mark at the end of its
items, and those of the containers it includes, which it takes from
``included_checks``, all become ``Verify`` items at the end of the
Transform's items. Decoding verifies them with the reader over what the
transform made, and encoding computes them before the transform replaces
the bytes. ``node_checks`` refuses a check from outside whose field is
inside a Transform. ``end_seek`` makes an entry located from a
transformed container's end a ``TailSeek``, since the end of its bytes is
known as a packet's is, and ``check_tail`` requires it to be the last of
the Transform's items.

A transformed binary or time value is instead an ordinary ``Value``
whose encoding is an ``XformEnc``, so it can be optional, repeated or
inside an array or aggregate like any value. The runtimes' readers
*offer* the transform the bytes on the wire (a fixed number, or the
rest of a packet's own transformed container) without reading them,
and then move past as many as it says it took. A transformed value's
``SizeInBits`` of -1, which Yamcs reads as the size the transform
finds, is refused, as is ``_yamcs_ignore`` that
names no parameter, a reference such as ``P/m``, and binary data of a
negative size, with or without ``Yamcs:EmbeddedTc``, unless
``--match-implementation negative-size:yamcs`` reads it. A repeated container's
copy is an aggregate, so a size from an earlier entry of the copy binds
to that member, as one inside an aggregate type does
(``member_bound``).

Segments are kept in step with their parameter by counting them per
entry list. A ``RepeatEntry`` with a fixed count and no ``Offset`` is
expanded into that many segments, which can still assemble the value;
any other repeat makes the segments a raw array through ``repeat``, the
same path a repeated parameter takes. A repeated segment located from
the end gives ``end_seek`` its whole extent, from ``segment_bits``: the
repeats and the gaps between them when both are fixed, and otherwise the
raw array, whose ``Span`` its count and ``Offset`` give. The ``TailSeek``
of such an entry may be followed by several items before its ``TailPad``,
so ``check_tail`` looks for the ``TailPad`` rather than counting items.

Alarms
------

A parameter type's alarms compile into an ``Alarm``: a default
``AlarmDef`` and the contexts that replace it, each definition a list of
``Band``\ s, enumeration label levels, string patterns and conditions.
Criteria (contexts and ``AlarmConditions``) stay unbound in the type and
are bound per packet in ``bind_alarms``, against every value of the
packet, since an alarm is evaluated on a whole decoded packet. The
generated ``alarms()`` methods read the struct's fields, so a criterion on
a value the packet computes (a size, a length) leaves the alarm out, with
a note in the packet's documentation; so does anything that needs earlier
packets, which a codec doesn't keep.

A value that its inheritance fixes still has its alarm, of the constant,
so a derived packet such as a ``SafeStatus`` reports the mode it fixes.

``bind_alarms`` finds each alarm site of a field (``AlarmSite``): the
field itself, or a member or element inside it, however deep, whose type
has an alarm, with the steps that reach it (``SiteStep``: a member, or
every element of an array), a fixed pattern of names with ``[]`` for each
index, in generated identifiers and in XTCE names, its rank and its room,
the product of its arrays' largest counts. Every array in a packet has a
largest count, so ``ALARMS``, the sum of the rooms, bounds what a packet
reports and the caller's list is made once. An entry carries the pattern
and the indices, XTCE's (``pk::alarm_index``), never text: the name is
written only where it is shown. A site past 8 dimensions or 32-bit
indices, a change alarm inside an array, and criteria of a value in an
array that read an element of that array by index are unsupported. A member skipped
because a copy fixes it has no site.

A type's ``ValidRange`` (an argument's ``ValidRangeSet``) becomes Bands
too (``VType.valid``), and encoding checks each integer and float against
them where it writes it, failing with ``OutOfRange``. Sizes and counts that
encoding computes skip the check (``common.written``): what they size is
checked with a better error, ``BadSize``. Decoding doesn't check, since a
receiver should see what was sent.

Every runtime must give the same level, so integer ranges become whole,
inclusive bounds clamped to the field's type when they are compiled
(``int_band``): Python compares an integer with a float exactly, and Rust
and C would round through ``double``. Floats compare as doubles, with a
missing bound skipped rather than infinite, so that a NaN is outside
every range in every language.

Alarms that depend on earlier samples (``minViolations``,
``minConformance``, change ranges) are XTCE's per parameter, not per
packet, so their state lives in one mission-wide ``AlarmMonitor`` with a
field per such parameter, member or element (``Mission.monitored``,
each a ``Watched`` with the number of elements it holds a state for),
whatever packets hold it. Each field is an ``AlarmState``: the run of samples in and out of
alarm, the level last raised, and a ring of the last values and times, as
long as the longest span of the parameter's change ranges. The ring is a
fixed array (a const generic in Rust, arrays beside the state in C), so
monitoring doesn't allocate. ``monitor()`` computes the sample's own
level as ``alarms()`` does, adds the change ranges, remembers the value,
and lets the state decide what to report. The arithmetic of a change is
written the same way in each language, so the doubles agree.

String patterns can't count on a regular expression library in C, nor in
Rust without a dependency, so ``regex.rs`` parses each pattern with
``regex-syntax`` and compiles it into a Thompson automaton over UTF-8
bytes (code point ranges split into byte sequences as RE2 does),
determinizes it, and minimizes it. The runtimes walk its transition
table, a few lines in each language. Only regular constructs compile;
whole-string matching makes ``^`` and ``$`` at the ends redundant, and
anything else raises ``Unsupported`` for that alarm.

Algorithms
----------

A ``MathAlgorithm`` is a calibrator's postfix expression with an output,
so ``math_operation`` compiles it to the same tree and the emitters'
``math_expr`` renders it. ``bind_algorithms`` decides per packet whether
the packet triggers it (a parameter it holds, or a container in its
chain) and binds its inputs to the packet's fields, as alarms bind their
criteria. Unlike a calibrator's, an input may be absent: the output is
then absent, which the emitters test before computing it. The output is a
double whatever the output parameter's type, since there is no encoding
to round it to.

Custom algorithms
-----------------

A custom algorithm is the application's code, so the generated code only
calls it: each one becomes a ``Hook`` of the mission, with a typed place
for the function (a ``OnceLock`` in Rust, a variable in C, an entry of a
dictionary in Python), one signature per kind of hook. Criteria become
``Custom`` terms beside ``Criterion``, so every place that renders,
binds or scans terms handles them; algorithm outputs, alarm levels and
checksums are new cases of things the emitters already render.

A criterion hook is called in the middle of an expression, where C can't
return an error, so a missing hook is caught before anything is read:
each packet records the hooks that decoding or encoding it calls
(``Node.hooks``, from its criteria, conditions, lookups and checks), and
the generated functions check them first and fail with ``NoAlgorithm``.
Decoding a kind checks a member's hooks only when it gets to that member
(before its criteria, its entries and its checks), so that one packet's
custom algorithm doesn't keep the others from decoding. The calls
themselves then can't fail. ``alarms()`` and ``algorithms()``
return values, not errors, so for them a missing hook raises nothing and
gives nothing. Each criterion, ``CustomAlgorithm`` and ``CustomAlarm``
has an inputs type of its own, so a hook gets every input as the packet
holds it (text, bytes, arrays and aggregates borrowed, not copied, so
nothing allocates) rather than as doubles. In C a ``static inline``
caller per algorithm (``P_call_is_even``) fills the struct and calls the
hook, because a criterion is called in the middle of an expression and
C++ has no compound literals to build the struct there. C has no inline
variables, so one file defines the hook
variables, the way single-header libraries define their implementation.

Streams
-------

A stream isn't a packet but a way to find packets in a stream of bits, so
the parser reduces each one to the parameters of a synchronizer
(``model.Stream``) and each runtime has the synchronizers themselves:
``FrameSync`` for fixed frames and ``FlagSync`` for variable ones. The
generated stream types only name a synchronizer with its parameters and
buffer sizes (``common.stream_capacity``), so the logic exists once per
language and is checked across them by ``tests/stream_check.sh``.

``FrameSync`` keeps the decoded bits one to a byte, which keeps the
pattern search and the slip window simple at the cost of memory, and
compacts the buffer after each byte down to the earliest bit it may still
need: where Search resumes, the pattern that began Verify (which a failed
Verify searches again from), or the last pattern found. That bounds the
buffer by the frames Verify spans plus a frame or two, which is what the
fixed arrays of the Rust and C types hold. Auto-inversion flips the bits
as they are read rather than rewriting the buffer, so bits kept for a
later search flip with the rest.

``FlagSync`` follows HDLC, generalized to any flag size and to flags of
zeros: a flag is the run of flag bits ended by a bit of the other kind,
the frame is what came before it less the flag's leading bit, and a bit
of the other kind after one fewer than a flag's run is a stuffed bit.

Streams chain: a stream's feeder (from a ``StreamRef``, or a custom
stream's ``decodedStreamRef`` and ``encodedStreamRef``) gives it its
input, so each generated type holds its feeder's type and pushes what the
feeder gives into its own synchronizer. The application's functions for
custom streams and inversion are given when a type is made rather than
registered globally like custom algorithms', because a stream exists
only as the object the application pushes into; Rust takes plain
function pointers, so a stream type stays ``Clone`` and allocates
nothing.

Both take bits from a line decoder, which turns levels into data bits
before anything else sees them; a bi-phase decoder gives a bit for every
second level, pairing them from the start of the stream, since nothing
in XTCE says where a bit's halves begin. Sync patterns are bytes, so they
can be any length; the matcher already compared them a bit at a time.

Times
-----

Every time with a numeric encoding is a double of seconds. The encoding's
calibrator, ``scale``, ``offset`` and ``units`` compose into one
calibrator (an affine map applied to a polynomial is a polynomial, to a
spline a spline, and so on), so encoding inverts them the way it inverts
any calibrator, and nothing in the emitters or runtimes knows about time.
Seconds keep one meaning across a mission whatever units its documents
use; the cost is the precision of a double, which a 64-bit nanosecond
counter exceeds. Text and binary times are kept as they are, because
XTCE only describes their meaning through transform algorithms; with
those, the application's transforms give the seconds.

Error detection
---------------

XTCE says an ``ErrorDetectCorrect`` algorithm covers "all or part of"
its container, from its start or its end, and that ``parameterRef`` names
the parameter holding the value, but not where the covered bits end.
tcs-xtce takes the reading that fits the way checksums are laid out: from
the start, the bits run up to the value's own field (a trailing CRC
covers everything before it), and from the end, ``bitsFromReference``
bits are left out at the end (where the value sits). Fields are computed
in the order they appear, which lets later values cover earlier ones;
the opposite (a value covering one computed after it) would need the
computation order to be given, which XTCE has no way to say.

A checksum field is computed, not set: it is not in the generated
struct, and nothing else may depend on it. The encoder writes a zero
placeholder and patches it at the end. For a check declared on a base
container, the field is looked up per concrete packet, so that each
derived container may have its own, but it must be in the declaring
container or below: marking a field of a base container computed would
take it out of sibling packets that don't have the check.

A check in a container that is included only when an ``IncludeCondition``
holds can't wait for the end of the packet: the marks that bound it are
set inside the conditional block, and in Rust and C they don't outlive
it. Its bits all lie in the container, though, so the parser puts a
``Verify`` item where the container ends, inside the block: decoding
checks it there and encoding patches it there.

A checksum field may itself have an ``IncludeCondition`` (its own, or
that of a container holding it). Then the check is made, and the field
computed, only when the field is there: with nothing to compare or to
write, an absent field leaves the check out, as follows from what an
``IncludeCondition`` means. Its position is what says whether it is there. The codec plan
(``codec_plan.rs``) gives each include condition the checksum fields
inside it, whose positions the outermost condition declares before it,
empty until the field is read or written (``ReadCond::positions``,
``WriteCond::positions``, and ``Store::Assign`` for the position), and
``guarded`` says which checks to make only when the position is set:
in Rust an ``Option``, in Python ``None``, in C ``h<id>`` when decoding
and ``SIZE_MAX`` when encoding, and in the run-time codec an absent
value when decoding and ``ABSENT`` when encoding. The condition is
always known by then, as a condition on a later value is refused. Such a
field in transformed data is refused for now: its check is computed
before or after the transform at places noted whether or not the field
is there.

XTCE names the checksum algorithms without defining them, and the names
(``sum8``, ``unix_sum``, ``fletcher16``, ``luhn`` and the rest) aren't
those of any one tool. tcs-xtce offers a reading of a name only where a
published standard or a reference implementation defines it, and
refuses the rest (incomplete 24 to 26, ambiguous 115, undefined 141 and
142; see Error detection in the manual). Each reading is one
``tcsxtce::packet::Checksum`` variant, implemented once in the Rust
runtime from its published definition, which the C and Python bridges
and the generated code of every language call: ``Sum`` adds octets, as
Jacksum's sums do, and ``SumOnes`` is RFC 1071's Internet checksum;
``UnixSum`` and ``UnixSumSysv`` are BSD and System V ``sum``, which
``tests/float/known.txt`` checks against GNU ``sum``'s output;
``FletcherAFirst`` is RFC 1146's Fletcher checksum, and ``Fletcher`` and
``FletcherLe`` give the published Fletcher-16 and Fletcher-32 values.
Each refuses bits that aren't whole octets with ``BadSize``. The check
digits (``Luhn``, ``Verhoeff``, ``Damm``) stay in the runtime for code
generated earlier, but no reading gives them. CRCs follow the parameter
model of the CRC catalogue, so the catalogue's check values test them.

Determinism across languages
----------------------------

The three emitters produce the same structure. The runtimes are written
to give bit-identical results:

* **Rounding** an engineering value to a raw integer is half away from
  zero. Rust uses ``f64::round``, C ``round``, and Python an
  explicit ``trunc``-based function, because Python's ``round`` rounds
  half to even.
* **Polynomials** are evaluated term by term, in document order. Powers
  above 1 go through the C library ``pow`` in all three languages
  (``powf``, ``pow``, ``math.pow``).
* **Splines** use the same interpolation expression with the same
  evaluation order.
* **binary32** conversion rounds to nearest. Overflow gives infinity in
  all three languages; Python's ``struct`` would raise, so it is caught.
* **Other float formats** are converted with integer arithmetic only:
  a double is split into a 53-bit significand and an exponent, rounded to
  the target format's precision half to even, and put together again;
  decoding rounds the format's significand (up to 113 bits) to a double
  the same way. Python's reference uses ``fractions.Fraction``, whose
  conversion to ``float`` is correctly rounded; Rust uses ``u128``; C,
  which has no 128-bit integer in C11, keeps the top 64 bits and a sticky
  bit, which rounds identically. ``tests/float_check.sh`` holds all four
  builds to the standards' examples and to each other on 60,000 random
  conversions. No library float conversion is used for these formats, so
  nothing depends on the platform's ``long double``.
* **Math operations** are compiled, not interpreted: the parser turns
  a ``MathOperationCalibrator``'s postfix expression into a tree,
  applying ``swap``, ``drop``, ``dup`` and ``over`` as it goes, and each
  emitter writes it as an expression. ``+``, ``-`` and ``*`` are plain
  arithmetic, identical everywhere; every other operator calls the
  runtime's ``math`` function, which pins down what the schema leaves
  open (the sign of a modulo, NaN in ``min`` and ``max``, out-of-range
  shifts) and what languages do differently (Python raises where C
  returns NaN or infinity, and loses the sign of zero when rounding to an
  integer). The elementary functions -- powers, logarithms, the
  trigonometric and hyperbolic functions -- are the one runtime's in
  every language, since C, C++ and Python bridge to it: by default the
  ``libm`` crate's, in Rust; with ``--resolve-open
  calibration-precision:correctly-rounded``, CORE-MATH's, correctly
  rounded, which are C and are built only with the runtime's
  ``coremath-c`` feature, and which generated code calls by names that
  exist only then. ``tests/float_check.sh`` checks every operator on
  special and random operands in all four builds.
* **Character sets** are converted by each runtime's own code (Python's
  codecs, Rust's ``char`` conversions and C's tables), with the same
  rules for invalid bytes. Windows-1252's five undefined bytes are
  errors, as in Python's ``cp1252``.
* **UTF-8** is strictly validated in all three: C has its own
  validator that matches Rust and Python, rejecting overlong forms,
  surrogates and values beyond U+10FFFF.
* **Errors** have the same kinds in every language, and ``describe()``
  output is identical. This makes cross-language testing a simple text
  comparison.

Enumerations keep the raw value: a Rust newtype, a C ``int64_t``
typedef with a macro per label, and a Python ``IntEnum`` with
pseudo-members. On an integer encoding of more than 64 bits, the
newtype and the typedef hold the wide integer of that encoding instead.
Unlisted values therefore round-trip instead of failing. Telemetry from
newer flight software decodes even when the database is out of date.

Arrays and sizes from other fields
----------------------------------

Arrays and repeated entries share one representation: a ``VType`` of
kind ``array`` whose ``ArrayEnc`` holds the element type, a count and
the gap between elements. A multi-dimensional array is flattened into
one list in encoding order, because the dimensions add nothing to the
wire format, and nested lists would differ between the languages.

A ``DynamicValue`` becomes a ``DynSize``: ``factor * (slope * value +
intercept)``. Types hold it unbound, because an argument reference only
means something inside a particular meta-command. When an entry is
compiled, the size is bound to the value it reads, which must be decoded
earlier in the packet, and given a bound:

* from the referenced value's ``ValidRange``, or its encoding (through
  its calibrator, for a calibrated integer);
* capped at the parser's ``max_field_bits``.

``max_field_bits`` is ``MAX_FIELD_BITS`` (64 KiB), one value for the
whole mission, because a type's bound is cached with the type and a type
can be used from any document. A size in bytes
is limited to 32 bits. The runtimes count positions in
bits in a ``size_t`` or ``usize``, so for a packet whose ``MAX_BYTES``
is over ``NARROW_MAX_BYTES`` (512 MiB) the C emitter adds a
``SIZE_MAX`` check with ``#error``, and the Rust emitter a ``const``
assertion, so a 32-bit build fails instead of overflowing.

The bound becomes ``N`` in the C storage types and in ``MAX_BYTES``.
That is how C keeps fixed-size structs and no allocation while counts
vary.

Binding copies the ``VType``, so the C emitter, which keys constants by
type identity, sees distinct types when two packets bound the same type
differently. ``EndingIndex - StartingIndex + 1`` and several dimensions
fold into the intercept and factor, so one runtime function,
``dynamic_size``, covers every case. It works in ``double`` in every
language, so the three runtimes accept and reject exactly the same
values.

Criteria are lists of terms that must all hold. A term is a
``Criterion`` (one comparison) or, from a ``BooleanExpression``, an
``AllOf`` or ``AnyOf`` of further terms, so ``ComparisonList`` and the
expression trees share one representation. A ``Criterion`` compares a
value with a constant or, with ``other``, with a second value. Each
emitter renders a term recursively with a callback that gives the
expression for a value: the decoded local, the struct field, or the
fixed constant when encoding. Only a top-level ``==`` against a
constant fixes a field, since nothing else pins down one value.

A value that may be absent can be compared with a constant. Absent
compares below every value, as ``std::optional`` does in C++. The
emitters give an absent value the result of that comparison directly
(``EMPTY`` in the Rust and Python emitters, and the presence flag in C)
instead of reading it. Two-value comparisons keep both values' types
(``target`` and ``other_target``), so an integer of one signedness can
be compared with one of the other: Rust widens both to ``i128``, Python
integers are exact, and C calls ``xtce_pk_cmp_iu`` or
``xtce_pk_cmp_ui``, which order a negative value first.

A comparison with ``useCalibratedValue="false"`` reads the raw value.
Where that is the value itself (an uncalibrated integer, float or
string), the criterion is an ordinary one. Otherwise the compiler marks
the ``Criterion`` ``raw`` (or ``other_raw`` for the second value), gives
it the raw value's type (``VType::raw_type``) as ``target``, and sets
the compared ``Local``'s ``raw`` to that type. Every emitter then
declares a local ``raw<id>`` for each such value, fills it in the
expression that reads or writes the value's bits (after BCD decoding,
signed by the encoding, or the float before its calibrator), and
renders the criterion on ``raw<id>``; ``codec_plan::kept_raws`` lists
the locals for encoding. The run-time codec keeps the raw value in
``Values::kept`` beside the slot, a vector sized when the plan is made.
As a raw value exists only while a packet is coded, a raw criterion
fixes nothing, encoding checks one that reads a packet's field after
writing the values (``Term::checked_after``), and alarms and validity,
which read the record, refuse one. A boolean held as text is compared
raw by lowering the comparison to terms on the boolean.

A reference to an aggregate member (XTCE's ``P.a.b``) is split into the
parameter or argument and the member names; names can't contain dots,
so that is unambiguous. Binding a ``DynSize``, or compiling a
``Criterion``, walks the names through the aggregate types to the
members' field names (``path``) and the member's type. Emitters append
``.field`` for each to the expression for the value, which works in
every language because generated aggregates are plain structs. An
``==`` criterion on a member doesn't fix the value, since there is no
field that holds only the member.

A ``ParameterSegmentRefEntry`` becomes a ``Segment`` item. When the
segments of a parameter in one entry list add up to its encoding (at most
64 bits), the parser gives each one the ``shift`` of its bits within
the encoding, marks the first in document order, and puts an
``assembled`` ``Value`` after the last; that value occupies no bits, so
the size functions count only the segments. Decoding ORs each segment's
bits into ``s<id>`` and decodes the value from a reader over those bits
at the start of an 8-byte array (``segment_reader``). Encoding encodes the
value at its first segment and writes each segment's share. C and Python
encode it into a scratch writer on an 8-byte array. Rust's writer only
writes into a managed ``Buffer``, so ``BitWriter::stash`` moves to the
byte boundary at or before the position, the value is encoded there, and
``unstash`` reads its bits back and restores what it overwrote, without
allocating. Either way the value is encoded at a byte boundary, as
decoding reads it. Segments the entry list doesn't complete, and
stream segments, are replaced by ``Value``\ s of raw fields, since the
rest is in other packets.

``ContainerSegmentRefEntry`` segments that add up to exactly their
container, of fixed size, need no item of their own
(``compile/container_segments.rs``). Before an entry list's entries are
compiled, each such container is compiled once, as a ``ContainerRefEntry``
would include it, and its items are laid out from its start. Each
segment, ranked by its ``order`` or else by its place in the packet,
holds the next of the container's bits, and the items of the fields
within those bits take the segment's place: a parameter wholly inside it
as a ``Value``, padding as a ``Pad``, and a parameter split between
segments as one ``Segment`` in each, with its ``shift`` and the first in
packet order marked, and an ``assembled`` ``Value`` after the last, just
as for a parameter's own segments. The ``Require`` items of the
container's ``RestrictionCriteria`` follow the last segment. So the
generators and the run-time codec need nothing new. Segments of a
container that the entry list holds only part of stay raw fields.

``check_aligned`` walks a packet's items tracking the position modulo 8
(unknown after a size or location that another value gives, or after a
conditional block whose size isn't a whole number of bytes). Transformed
data must start at 0, as a transform works on whole bytes.

A string or binary value with ``bitOrder="leastSignificantBitFirst"``
may start anywhere. The emitters wrap its read and write in the reader's
and writer's ``set_lsb`` (``xtce_pk_read_set_lsb`` and
``xtce_pk_write_set_lsb`` in C), which make the one place each runtime
reads or writes the bytes of strings and binary data, and a string's size
tag, take them as groups of 8 in ``ordered``'s least significant bit
first order. On a byte boundary the bytes are copied as they are, which is
what that order gives there, so only unaligned values pay for it.

A ``Message`` becomes a node whose base is its container and whose
criteria are its ``MatchCriteria``, with no items: in the generated code
it is a derived packet like any other. Its node is kept apart from the
containers' in the parser's table, since a message and a container may
share a name.

A reference's ``instance`` picks among the values with its key in the
scope, latest first (``instance_of``); a size keeps it in its
``DynSize`` until binding. Only values already decoded in the packet can
be named, so a positive instance, or one that reaches past the start of
the packet, is unsupported.

An ``IndirectParameterRefEntry`` needs no item of its own: each
parameter its selector can name (by an enumeration label, by an alias
in its ``aliasNameSpace``, or for a string without one, by its name or
path: ``named_by``) becomes a ``Cond`` on ``selector == name`` holding
that parameter, so the generated code is an optional field per choice,
as for an ``IncludeCondition``. A choice that can't be compiled there
holds instead a ``Require`` that never holds, so naming it fails
decoding rather than misreading the packet. For a name, a ``Require``
before the choices fails when it names no parameter. The choices are
compiled against the values before the entry, since only one of them is
there: the selector can name itself, and a choice that is a copy of it
must not stand in for it.

The choices' Conds share a ``group``: at most one holds, so each starts
where the first does. ``alternatives`` gathers them for ``max_bits``,
which counts the largest, and ``check_aligned`` starts each at the same
place. ``_finish`` names the packet's own fields before the choices
(``chosen_locals``), so a choice that shares a name gets the suffix.

An ``ArrayEnc`` keeps each dimension's first index (``starts``) and,
when all are fixed, its size (``shape``). An array entry with a
``DimensionList`` replaces the value's type with one for the subset,
built by the same code as array types, so the subset is just a shorter
array to every later stage. Its ``starts`` stay in the full array's
index space, so element references mean the same with or without one.

Array elements (``P[2]``, ``P[1][2]``) extend the same paths with
``Index`` steps, one per reference and flattened over the dimensions,
which emitters render as ``[i]`` (``.data[i]`` in C). Only fixed counts
are allowed, so an index is checked against the count when compiling,
and decoded arrays always have every element. Encoding indexes the
caller's data, though, and restriction criteria run before anything is
written. ``term_indexes`` lists the arrays a criterion indexes, and
encoding checks their lengths first, failing with the same ``BadSize``
that writing them would. Every other reference is to a value written
earlier, whose length has already been checked.

A ``DiscreteLookupList`` is a ``DynSize`` too: instead of a ``local``,
binding compiles its comparisons into ``lookup`` (criteria and a value
per case, plus ``default``), and that value is ``x``. The emitters
render it as a chain of conditions where they would use the field, so
the size checks stay in ``dynamic_size``. A location from another value
is a ``Seek`` whose ``offset`` is such a ``DynSize`` rather than a
number, with ``unit`` 1 and a bound that ``max_bits`` uses. Layouts that
must be known when compiling (repeated and fixed-size containers) reject
it.

A referenced field that does nothing but count an array or size a
binary value is computed when encoding and left out of ``Node.fields``,
like a packet length, so it can't disagree with the data and ``encode``
never changes its input. ``derived_sizes`` finds these: an uncalibrated
integer outside any include condition, every use of which is the
``DynSize`` of a whole array or binary field, also unconditional. Any
other use (a criterion, a location, a lookup, a string's size, a member
or element path, a size inside another type) keeps it a field, since the
encoder could not tell what value the application wants there.
``Node.derived`` maps each to the field it sizes. Encoding first computes
it with ``size_source``, the inverse of ``dynamic_size``: it rounds
``((n / factor) * unit - intercept) / slope`` to an integer and accepts
it only if the forward formula gives ``n`` back exactly, so a decoded
value always round-trips. The emitters then use the result wherever they
would use the field, including when writing it, and the size check that
follows catches data above the field's bound.

A referenced field that stays a field is set by the caller. The encoder
checks that the data matches it and fails with ``BadSize`` if not.

Aggregates
----------

An aggregate is a ``VType`` of kind ``aggregate`` whose
``AggregateEnc`` lists its members. Generated code reads and writes the
members in place, recursing through member types, so aggregates nest in
arrays and in each other without new runtime functions. Each language
gets a named struct, so values can be built and compared as a unit.
``Mission.aggregates`` lists them inner first, which is the order C
needs to declare them in.

A member's size or count comes from a parameter or argument, as XTCE's
references name them, bound where the aggregate is used. Yamcs reads a
command's reference to a member's name as that member of the same value,
or of an aggregate around it, for an array's count, and its test
document ``array-in-array-arg.xml`` depends on it; with
``--match-implementation member-reference:yamcs`` the parser does the
same: in a command's aggregate, an array's ``DynamicValue`` whose
``ArgumentInstanceRef``, as written, is the name of a member before the
member holding the array binds to that member (``Compiler::member_refs``
and ``member_count``), even if an argument has the same name. Types are
compiled once, so each aggregate binds the counts still unbound in its
members' types, inner aggregates first; ``DynSize::up`` counts the
aggregates between the array and the member's, and the emitters and the
run-time codec pass each aggregate's members out to those inside it. A
plain-integer member counting an array of its own aggregate gets
``Member::fill`` and is optional: encoding fills it in from the array's
length when it is left out. Without the departure, such a count is
marked with ``DynSize::names_member``, so that binding names the option
when the command has no argument of that name.

A member's calibrator that uses other values is bound per packet, as a
parameter's is, so a packet that uses the aggregate gets a copy of its
type with the members' calibrators bound to its own values. The copy
keeps the original in ``origin``; only originals are declared, and copies
take their names, so every packet shares one struct.

The bound ``DynSize`` has ``member`` (the member's field name) rather
than ``local``. The emitters pass the whole ``DynSize`` to the callback
that gives a size's value, and an aggregate wraps that callback, mapping
its members to the value being read or written. Reading stores the
members in locals (Rust) or names them with ``:=`` (Python), since the
struct doesn't exist until all of them are read. C reads into the struct
in place.

A repeated ``ContainerRefEntry`` reuses this. The included container's
entries are compiled on their own, then turned into members, each with
the bits to skip before it (from locations), and the aggregate gets the
padding after its last member (from a container size). That keeps the
emitters' item code unchanged: an array of aggregates already reads and
writes in a loop. It needs the layout of one copy to be known when
compiling, which rules out overlapping entries and include conditions,
as it does for a fixed container size. ``static_end`` works out that
layout, and ``Pad`` covers the rest of a fixed-size container that is
not repeated.

Packet length fields
--------------------

XTCE 1.3 can say that a field's size comes from another value, but not
that a value is the size of its packet. Its algorithms could compute
one, but have no operand for the packet's size, and tools such as Yamcs
fill in the CCSDS length with code written for that header. tcs-xtce
reads only what XTCE states, so a length field is an ordinary field
that the application sets, and decoding stops after the packet's last
entry without reading it. ``refuse_own_ancillary`` refuses any
``AncillaryData`` whose name starts ``tcs-xtce.``, names kept for
tcs-xtce's own use, of which it defines none, so a document that uses
one fails instead of meaning something else. Where a
``DynamicValue`` sizes an entry from the length field, it is a size
field like any other, computed from that entry when encoding.

Runtime
-------

``BitReader`` and ``BitWriter`` handle fields of 1–64 bits, most
significant bit first, at any bit position (wider integers are read and
written a bit at a time; see `Integers of more than 64 bits`_):

* Little-endian fields are read big-endian and then byte-swapped, so
  they must be a whole number of bytes.
* The writer zero-fills the buffer as it grows, and overwrites bits
  under a mask. Backward ``containerStart`` seeks therefore work.
* In Rust and Python the writer always writes into a managed ``Buffer``.
  ``Packet::encode`` takes the buffer to fill, and ``Codec`` supplies its
  own. In C the writer fills a caller-owned array and fails with
  ``NoSpace`` rather than grow it.
* In Rust every type of the runtime is ``Send`` and ``Sync``: the reader
  holds no cells, so its reads take ``&mut self``. Each generated module
  ends with a constant that refuses to build unless all of its types
  are ``Send`` and ``Sync`` too (``tcsxtce::assert_send_sync``); its
  hooks are ``OnceLock`` statics of function pointers, which Rust makes
  ``Sync``.

Integers of more than 64 bits
=============================

XTCE gives an integer any number of bits; tcs-xtce holds them to 128,
a limitation of its own (see Limitations in the manual), so that each
fits two 64-bit words. Python's ``int`` holds them, and Rust's ``u128``
and ``i128``, which the runtime and generated Rust use directly.

C and C++ have no standard 128-bit integer (GCC and Clang's
``__int128`` is an extension, which MSVC lacks), and the libraries for
bigger ones, GMP and mini-gmp, allocate. ``tcsxtce.h`` declares
``xtce_u128`` and ``xtce_i128``, each two 64-bit words, and a small set of
functions on them, defined by ``libtcsxtce`` in Rust on ``u128`` and
``i128``, so that the languages agree by construction: the C functions
are Rust's own arithmetic, comparisons, conversions and decimal text.
Fixed at 128 bits, they take and return integers by value, so generated
C needs no buffers, sizes or scratch room for them. Earlier versions
held integers of any width in C as byte arrays, with a library of 268
functions mirroring the bnum crate; the 128-bit limit made that
unnecessary.

``cpp/tests/int128_test.c``, built as C and as C++, checks the header's
structs, literals and macros against the library, at the carries and
limits.

What computes with a wide integer does it through those conversions or
exactly. A float, a time or a calibrated integer with a wide integer
encoding, and a wide operand of a calibrator or input of an algorithm,
go through a double (``wide_int_to_f64``, ``f64_to_wide``, and Rust's
``as`` or ``xtce_u128_to_f64``); so do a size, count or location, whose bound is far below
where a double loses precision, so a value past it fails exactly as an
exact one would. An alarm's ranges become whole bounds (``int_band``)
compared with literals of the field's type. An enumeration holds the
same wide integer, so every raw value survives, and its labels, alarms
and comparisons use literals of that type; a packet length or
checksum field holds its value with zeros above it, written by the
writers' ``be`` and ``le`` past 64 bits and read back through
``u64::try_from`` (``xtce_u128_to_u64`` in C). A size field of more than 64 bits is never computed when
encoding, which keeps ``size_source`` and its kin to 64 bits.

As values, packets read and write these integers a bit at a time into
a ``u128`` (``BitReader::wide``, ``xtce_pk_read_wide``), in the same bit
and byte orders as narrower ones, convert them between raw fields and
values, compare and describe them; the uses that compute
with them go through the conversions above, so sizes, offsets,
calibrators and algorithms stay in 64-bit integers and doubles.
Fields of 65 to 128 bits are ``u128`` and ``i128`` in Rust, which hold
them natively, and ``xtce_u128`` and ``xtce_i128`` in C; a comparison
between a signed and an unsigned integer compares their values across
the sign (``pk::CmpInt`` in Rust, ``xtce_u128_cmp_i128`` in C).


CCSDS standards (tcsccsds)
==========================

Knowledge of CCSDS standards, such as what a CUC P-field means, is kept out
of tcs-xtce: XTCE doesn't define it, and a document reaches it only through
algorithms the application supplies. tcsccsds holds it, as functions over
bytes shaped like tcs-xtce's hooks but depending on nothing, so an
application wires one into the other and anyone can use either alone. It
lives in this repository, released separately, for the shared tooling and
cross-language checks.

The time codes compute with IEEE doubles in the same order in every
language, truncating with casts rather than calling ``floor`` (which
``core`` lacks), so the three implementations give the same bits. Encoding
rounds to the layout's unit, halves up, because truncation turns a time
like 3.004005 s, which no double holds exactly, into 4 microseconds. Fine
CUC octets beyond what a double holds are exact, so only up to six are
rounded.

The calendar codes, CCS and ASCII A and B, are dates and times, usually of
UTC, so they are held as dates and times -- ``CalendarTime`` -- and never as
a count of seconds: turning one into seconds needs to know which days had
leap seconds, and that is kept apart, in ``utc``, with the table as data a
mission can replace. The built-in table is the IERS's
``leap-seconds.list``, and conversion refuses times before 1972 and from
the table's expiry rather than guessing, as the TCS projects fail on data
they cannot interpret: a converter that assumed no further leap seconds
would be silently wrong by a second the day one was inserted.

A double cannot hold every time a layout can: at today's times its unit
is about a quarter of a microsecond, coarser than four or more fine CUC
octets or CDS microseconds and picoseconds. So each code has an exact
form too, in the code's own integers -- a CUC time's seconds and an 80-bit
binary fraction, a CDS time's day, milliseconds and picoseconds. There is
no one exact form for both, because a CUC fraction is binary and a CDS one
decimal, and only an unnatural unit holds both exactly. The double
decoders are built on the exact ones, which keeps one decoder per code and
leaves their results bit for bit as they were.


The digest (xtce-digest)
========================

Packets carry no field names, tags or lengths, so two programs can read
each other's packets only if they were built from documents that define
the same packets. ``xtce-digest`` gives them a way to check: a SHA-256
digest of what a document means, which they can compare once, when they
start talking, instead of describing the data in every message.

The digest is computed over a canonical encoding of the document's
elements, attributes and text, with comments and processing instructions
dropped and elements and attributes named by namespace URI rather than
prefix. Whitespace around text is dropped, attributes
are sorted, and the children of elements that hold unordered collections
(``UNORDERED``: the ``…Set`` elements, ``ComparisonList`` and the like)
are sorted by their encoding, so reordering a ``ParameterSet`` changes
nothing. Everything else keeps its order, since entry and member order
is the packet layout. Each item of the encoding is length-prefixed, so
different documents can't run together into the same bytes.

The digest errs on the side of changing: anything that changes the
document's meaning changes it, and so do some edits that change nothing
tcs-xtce generates, such as a description. A false alarm costs a look at
the document; a missed change would cost corrupted data. The hash is SHA-256
(FIPS 180-4), which is widely implemented; it detects accidental
differences and, unlike MD5, which it replaced, resists deliberate
collisions too.

A program in any language can compute its digest and check the one it
receives: ``tcsxtce_parse::digest`` in Rust, and the same Rust through
``tcsxtce_parse.digest`` in Python, by the extension module, and through
``libtcsxtce-parse`` in C and C++. It is operational code, because
programs that are operational code compute it as they initialize; one
that must not read XTCE, such as one that flies, can be given its digest
as a constant computed when it is built instead. The encoding is
specified in the Rust module's documentation. The Rust has its own small
XML reader for it, since the reader the XML binding uses is driven by
the schema and doesn't keep namespaces; the hash itself is the RustCrypto
``sha2`` crate's, which allocates nothing.

Byte-identical digests need every reader to agree on details XML leaves
to the parser, so the encoding pins them down: the document must be
UTF-8 or UTF-16, which are decoded to the same text, and may not declare
another encoding; DOCTYPEs are rejected, so no
reader has to expand entities from a DTD; text is trimmed of the four XML
whitespace characters only, not of everything a language calls
whitespace; and line ends and attribute values are normalized as XML
requires. A comment is held to XML's rule for one (production 15 of XML
1.0): one that holds ``--`` or ends in ``-`` is refused, as Yamcs and
any other strict reader refuse it, rather than read past. ``tests/digest_check.sh`` runs Rust, C, C++ and Python on the test
documents, including edge cases in ``tests/digest``, and checks them
against each other and against known digests. The ``UNORDERED`` list is
written out in each runtime and must stay the same in all of them.

A mission split across several documents has one digest for the set:
the SHA-256 hash of the documents' encodings, sorted by their bytes and
joined. Each encoding is self-delimiting (it is one length-prefixed
element), so joining them is unambiguous; sorting makes the order of the
files irrelevant, as it is to the parser; and a set of one document has
that document's digest, so nothing changes for single-document missions.
``tests/digest/sets.txt`` pins sets' digests, which every runtime must
reproduce.

The runtimes don't check documents against the schema; the
``xtce-digest`` command, ``rust/src/bin/xtce-digest.rs``, does, then
digests each file with ``tcsxtce_parse::digest``. Computing a digest
allocates memory, so it belongs at start-up, not in code that must not allocate.

Testing strategy
================

**Schema coverage**
   21 generated sample documents cover every element slot and every
   choice alternative. All are validated with ``xmllint``. Each language
   round-trips each sample (deserialize, serialize, deserialize and
   compare). ``tests/cross_check.sh`` requires the three outputs to be
   byte-identical, and to validate too.

**Packet vectors**
   ``tests/mission/demo.xtce`` uses every supported feature, and is
   checked with ``xmllint``. ``vectors.txt`` holds packets built by an
   independent bit-string packer rather than by the generated code.
   ``vectors.expected`` holds their decoded text and re-encodings, and
   for packets with alarms or algorithms, their alarm levels (from
   ``alarms()``, and from one ``monitor()`` kept across the vectors when
   it differs) and outputs. Every language must reproduce
   ``vectors.expected`` exactly. The tools register the demo's custom
   algorithms the same way in every language.

**Streams**
   ``tests/stream_check.sh`` feeds the demo's streams hand-built lines,
   whose frames ``streams.expected`` holds, and random streams of frames
   among noise, with bit errors, slips, inversions, stuffed bits and
   aborts, cut at random places, on which all four builds must find the
   same frames.

**Float formats**
   ``tests/float_check.sh`` decodes and encodes every float format and
   size in all four builds: the conversions in ``tests/float/known.txt``
   must give the results the formats' standards give, and random values
   must give the same results in every build.

**Random packets**
   ``random_vectors.py`` produces packets with valid headers and random
   payloads. They reach every success path and every error kind. All
   three languages must agree byte for byte. Successful re-encodings are
   fed back in, and must decode to the same values and the same bytes.

**Unit tests**
   Each language tests encoding from structs:

   * constants inherited from criteria;
   * dispatch;
   * range, criteria, calibration and string errors;
   * include conditions;
   * commands;
   * arrays, repeated entries and sizes from other fields, including
     data that doesn't match its count or size;
   * aggregates, nested and in arrays;
   * that codec buffers keep their capacity over many packets.

   The C tests (``cpp/tests/packet_test.c``) are built and run both as
   C and as C++.

**Public documents**
   ``make samples-check`` runs the binding and parser on 60 public
   XTCE documents from Yamcs, its quickstart, yamcs-cfs and the XTCE
   Toolkit, pinned by commit and
   SHA-256. Generated code is compiled in every language, every runtime
   digests each document, and each document's summary, digest included,
   is compared with ``tests/external/expected.txt``. The missions in
   ``tests/external/missions.txt``, each split across several of the
   documents, are compiled and digested as sets the same way.
   This catches crashes and disagreements with ``xmllint``, which
   hand-written tests can miss, and shows which unsupported constructs
   real documents use.

**Formatting**
   Every ``make rust`` runs ``cargo fmt --check``. A Claude Code
   ``PostToolUse`` hook runs ``rustfmt --check`` on each ``.rs`` file
   as it is written, and rejects the edit if formatting differs.
   Code keeps its lines within 80 columns, so that it reads the same in
   any editor or terminal and side by side in a diff:

   * Rust: ``rustfmt`` with ``max_width = 80`` (``rustfmt.toml``), and by
     hand where ``rustfmt`` leaves a line long, such as string literals
     and macro bodies.
   * C and C++: tabs 8 columns wide for indentation, spaces only for
     alignment within a line, and 80 columns, set by ``.clang-format``.
   * Python: laid out by ``pyalign``, from ``rust/tcs-xtce-format``, with
     continuation lines lined up under the bracket they continue, by
     ``make fmt`` and checked by ``make fmt-check``. Black and
     ``ruff format`` aren't used, since they would put every item on its
     own line.
   * Makefiles and scripts: wrapped by hand.
   * Generated code: wrapped after the emitters run, by ``wrap.py`` for
     the XML binding and ``rust/tcs-xtce-format`` for the packet codecs,
     so that it needs no formatting. ``rust/tcs-xtce-format/tests`` checks
     that wrapped code fits in 80 columns and keeps its meaning.

   ``tests/line_width.py``, the last step of ``make test``, enforces the
   limit: it checks every source file, Makefile and script in git, and
   the generated code, and fails naming each line that is too wide.
   Prose and data (reStructuredText, Markdown, XML, TOML) aren't
   checked.

**Function headers**
   Every function whose body is more than three lines, hand-written or
   generated, starts with a header: what it does, its parameters with
   what each means, and what it returns, left out for a function that
   returns nothing. Each parameter's description, continuation lines
   included, starts in one column. The headers follow each language's
   conventions:

   * Rust: rustdoc, as RFC 1574 and the standard library write it: a
     third-person summary, ``# Arguments`` (``* `name` - Meaning``) and
     ``# Returns`` sections, and ``# Errors``, ``# Panics`` and
     ``# Safety`` where they apply. Receivers aren't listed.
   * C and C++: Doxygen's ``/** ... */`` comments with ``@param`` and
     ``@return``. A C++ member function is documented where its class
     declares it.
   * Python: PEP 257 docstrings in Google's style, with ``Args:``,
     ``Returns:`` (``Yields:`` for a generator) and ``Raises:``.

   Tests, Rust trait implementations, C++ overrides and Python special
   methods other than ``__init__`` are exempt, since their names, the
   trait, the base class or the language document them. The emitters
   build each generated function's header from the model, naming the
   XTCE item it handles. ``tests/doc_headers.py``, run by ``make test``
   beside ``tests/line_width.py``, checks the code in git and the
   generated code, and names each function whose header is missing or
   wrong.

Limitations and future work
============================

* **XML binding:**

  * The binding is strict XTCE 1.3. An XTCE 1.2 document is converted to
    1.3 before the binding reads it; XTCE 1.1 isn't read.
  * Namespace URIs aren't checked.
  * Facet and ``xs:key`` constraints are left to ``xmllint``.

* **Packet codecs** — the constructs the manual lists under "Not
  supported" are still missing; among them, references to elements of
  arrays whose count varies in a dimension other than the first, which
  would need the flattened index computed at run time. The model has
  room for them: new ``Item`` kinds, and ``VType`` kinds for structured
  values, as arrays have.

  A reference to an element of an array whose count varies (in its
  first dimension) can't be checked when the code is generated, as one
  to a fixed-size array is: the element may be missing. Rust and Python
  read it through ``element()``, which fails with ``BadSize``; C, which
  has no way to leave an expression early, checks with
  ``xtce_pk_element()`` before each statement that reads it.

* **Computed fields:** sizes and counts are computed when what they size is a
  whole value that is always present; criteria, locations and lookups
  that read them see the computed value. A size or count that also sizes
  a string, a member or an element, or a value that may be absent, is
  still set by the application, which must make it agree with the data:
  a string's size can't be worked out from its content, and a member's
  field is part of an aggregate the application builds.

Embedded Documentation
======================

The documentation made from the comments in the code, as HTML. Only
``make embedded-docs`` in the top directory makes it, into ``docs/api``,
which isn't committed, so these links work in a checkout once it has
run, not on the project's site.

`tcs-xtce <api/rust/tcs_xtce/index.html>`__
    The parser, which reads a mission's XTCE and generates its Rust, C/C++
    and Python definitions, and ``xtce-digest``.

`tcs-xtce-binding <api/rust/tcs_xtce_binding/index.html>`__
    The binding generator, which writes the XML binding from the XTCE
    schema.

`tcs-xtce-format <api/rust/tcs_xtce_format/index.html>`__
    The formatter of the generated Python.

`tcsxtce <api/rust/tcsxtce/index.html>`__
    The packet runtime that generated code packs and unpacks with.

`tcsxtce-c <api/rust/tcsxtce_c/index.html>`__
    The packet runtime's C ABI, ``libtcsxtce``.

`tcsxtce-python <api/rust-tcsxtce-python/_native/index.html>`__
    The packet runtime's Python extension module.

`tcsxtce-parse <api/rust/tcsxtce_parse/index.html>`__
    The XML binding, the resolved model, the run-time codec and the
    digest.

`tcsccsds <api/rust-ccsds/tcsccsds/index.html>`__
    The CCSDS time codes.

`The C and C++ interfaces <api/c/html/index.html>`__
    ``tcsxtce.h``, the header of ``libtcsxtce`` and ``libtcsxtce-parse``,
    and ``tcsccsds-time.h``, tcsccsds's.

`The Python package tcsxtce <api/python/tcsxtce.html>`__
    The packet runtime for generated Python.

`The Python package tcsccsds <api/python/tcsccsds.html>`__
    The CCSDS time codes in Python.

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

`The tcs-xtce design documents <design.html>`__
    What each of tcs-xtce's design documents covers.

`The tcs-xtcee design <tcs-xtcee-design.html>`__
    The XTCE editor.

`tcs-xtce manual <https://vomlehn.github.io/tcs-xtce/docs/tcs-xtce.html>`__
    tcs-xtce turns an XTCE description of telemetry and command packets
    into Rust, C, C++ and Python code that encodes and decodes them. The
    manual says how to generate that code and use it.

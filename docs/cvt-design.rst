===========================================
tcs-xtce Design: The Current Value Table
===========================================

Status: a design for review, 2026-12-26. Nothing here is built. The
user approved writing it on 2026-12-26. Its design choices
(`Decisions for the user`_, D1-D9) each give a recommendation and wait
for the user; its UAC points (`Open points`_, O1-O7: where XTCE is
undefined, incomplete, ambiguous or contradictory) each give readings
and a recommendation, and are decided by no one but the user. It
belongs with the processor design of pull request #241
(``docs/processor-design.rst`` on its branch), and `Fit with the
processor design`_ says what that design would change.

.. contents:: Contents
   :depth: 2
   :local:

What it is for
==============

tcs-xtce decodes one packet at a time and forgets it once the program
has the values. XTCE documents, though, often judge one packet by values
that came in another: a context alarm whose context is a mode reported
in a housekeeping packet; a ``ValidityCondition`` that says a sensor's
reading means nothing while its power switch, reported elsewhere, is
off; a derived container told apart by a value from an earlier frame; a
context calibrator chosen by a range setting; a session variable that
no packet holds at all. Each of these is a reference to a parameter that
the packet being decoded doesn't carry.

On the main branch, tcs-xtce refuses every such condition as not yet
supported. Pull request #310 lists the point as undefined 168 ("A
condition on a parameter its packet doesn't carry",
``docs/issues/undefined-168`` on its branch) and says why: the
specification and the schemas leave open what such a reference gives,
and the Green Book settles it, so the document is valid and the refusal
is tcs-xtce's gap, not the document's fault. The settlement, in short:

- A ``ParameterInstanceRef`` names a value that lives either in the
  container being processed or in a value table the Green Book calls
  conceptual (it describes no implementation), and the container's value
  wins where the container holds the parameter. An ``instance`` of 0,
  the default, is the parameter's last recorded value; negative
  instances are values recorded before it (660.1-G-2, 3.4.4, pp. 3-17
  and 3-18).
- Its example of ``AlarmConditions`` reads the compared parameter the
  same way, as instance 0, the last recorded value (4.3.2.3.6, p. 4-56).
- An unqualified reference of instance 0 in a container's
  ``RestrictionCriteria`` looks first at the container's own entries,
  then at what the Green Book calls a conceptual received telemetry
  table, and may also name a session variable (5.8.3, p. 5-29); an
  ``IncludeCondition``'s references are scoped the same way, except that
  they may not reach forward past their own entry (5.8.4, p. 5-29).

What all of these need is a table holding the latest value of every
parameter, kept from one packet to the next: what ground systems call a
current value table. This document designs it. Once it is built, the
refusals of undefined 168 go, for every condition #310 lists:

- a telemetry entry's ``IncludeCondition`` and a container's
  ``RestrictionCriteria``, as a packet is decoded;
- a command container entry's ``IncludeCondition`` on a parameter, as a
  command is packed or decoded;
- a context calibrator's ``ContextMatch`` and a ``DiscreteLookup``'s
  criteria;
- an alarm's ``AlarmConditions`` and ``ContextMatch``, and a parameter's
  ``ValidityCondition``.

It also gives storage to readings already planned that wait for values
kept across packets: ``--resolve-open forward-condition:history``
(`contradictory 79 <xtce-issues.html#contradictory-79>`__),
``instance-past``'s history reading (`undefined 90
<xtce-issues.html#undefined-90>`__) and ``absent-initial``'s planned
last-value reading (`undefined 37 <xtce-issues.html#undefined-37>`__);
and it is the fix for known fault 13, a valid document refused because
its alarm context, validity condition or criterion reads a parameter
decoded in another container.

Terms in use
============

What the fields this touches already call the thing, before a name is
chosen (`D1`_):

Conceptual value table; conceptual received telemetry table
    The Green Book's two names (660.1-G-2, 3.4.4, p. 3-18; 5.8.3, p.
    5-29). "Conceptual" says that XTCE describes the behaviour, not a
    data structure; no XTCE document names the structure itself.

Last recorded value
    The Green Book's name for the value instance 0 refers to (3.4.4, p.
    3-18; 4.3.2.3.6, p. 4-56), which it also describes as the value
    decommutated last. A reader from data archiving may hear "recorded"
    as "written to an archive"; here it means only "received and kept".

Current value table (CVT)
    The usual ground-system name. OpenC3 COSMOS uses it in its telemetry
    documentation, where a packet marked as stored (replayed rather than
    live) leaves the current value table as it was, and its Ruby API's
    class for the table is ``CvtModel``. "Current" can mislead: the
    value is the latest one received, which may be old; nothing in XTCE
    makes a value expire.

Parameter cache; last value cache
    Yamcs's names. Its server manual describes a parameter cache that
    keeps the most recently received values of parameters in memory,
    configured by ``enabled``, ``cacheAll``, ``duration`` and
    ``maxNumEntries``; its Java class ``LastValueCache`` keeps the last
    known value of each parameter, can keep several values for
    parameters that algorithms and match criteria need, guards its data
    with a read-write lock, and lists the values of parameters flagged
    to persist. "Cache" misleads here: a cache can drop an entry and
    fetch it again from somewhere else, but this table is the only place
    an earlier packet's values are kept, so nothing in it may be
    dropped.

The run-time codec already uses the idea: its ``Store`` is documented
as "the current value of every slot of a mission, as a ground system's
table of current values holds them" (``dynxtce/api.rs``), though no
decoding reads it today.

What XTCE asks of it
====================

Facts from XTCE's documents, in this document's words; the sources are
under `References`_.

1. **Where a value comes from.** A reference to a parameter reads the
   container being processed where the container holds the parameter,
   and the table otherwise (660.1-G-2, 3.4.4, p. 3-18; 5.8.3, p. 5-29).
   The XTCE 1.3 schema's annotation of ``ParameterInstanceRefType``
   (line 1035) calls instance 0 the parameter's current value, or its
   first value in a container; the Green Book calls it the value
   decommutated last. They differ for a parameter that one container
   holds twice, which is `contradictory 28
   <xtce-issues.html#contradictory-28>`__ (see `O1`_).
2. **Earlier values.** A negative ``instance`` is a value recorded
   before the latest; a positive one is a value still to come, which
   the Green Book advises against (3.4.4, p. 3-18). tcs-xtce refuses a
   positive instance; #241's U46 is the point.
3. **Raw or calibrated.** Every reference says, by
   ``useCalibratedValue`` (default true), whether it reads the
   calibrated value or the raw one (schema line 1040; 660.1-G-2, 3.4.4,
   p. 3-18). So the table keeps both where a reference can ask for the
   raw one.
4. **Session variables.** A parameter whose type has no data encoding
   is a session variable, supplied by the processing system by means
   XTCE doesn't specify (660.1-G-2, 5.10, p. 5-30); ``dataSource`` of
   ``local`` marks one (4.3.3.6, p. 4-127). No packet carries it, so the
   table is the only place its value can be.
5. **Initial values.** A parameter's ``initialValue``, or its type's,
   is the value it starts with (660.1-G-2, 4.3.3.4, p. 4-125), applied
   first even for a ``readOnly`` parameter (4.3.3.7, p. 4-127).
6. **Who may set a value.** A ``readOnly`` parameter may be set only by
   what represents its data source (schema line 1077); tcs-xtce already
   refuses a ``ParameterToSet`` of one (`incomplete 28
   <xtce-issues.html#incomplete-28>`__).
7. **Persistence.** The ``persistence`` attribute, true by default,
   asks that a parameter's latest value survive a reset or restart as
   far as the implementation can or defines (schema line 1080); the
   Green Book calls it implementation-specific (4.3.3.8, p. 4-128).
8. **Validity.** A ``ValidityCondition`` is a condition that must hold
   for a parameter's value to be valid (schema line 1054; 660.1-G-2,
   4.3.3.10, p. 4-128); what an invalid value does to its readers is
   `undefined 119 <xtce-issues.html#undefined-119>`__.
9. **Time.** XTCE gives a parameter a time only through
   ``TimeAssociation``, an offset from a time parameter (660.1-G-2,
   4.3.3.12, p. 4-130), which tcs-xtce reads and ignores today. Nothing
   in XTCE gives the time a value was received; that is the program's.

Two rulings by the user, recorded in the conformance suite's
``issue-names.toml`` under ``instance-past`` (2026-12-22, Q151 and
Q206), settle more: outside the container's area a reference reads the
table, with no option, as 3.4.4 says; and the table's history counts
every recorded value, a value an algorithm gave or the ground set
counting as one, as a packet's value does.

What exists
===========

The run-time codec (``tcsxtce_parse::dynxtce``) has most of the
storage already:

- ``Store`` (``dynxtce/api.rs``): a value for every *slot* -- each
  scalar of each parameter and argument, a member or element of a
  structured value being a slot of its own -- including parameters no
  packet holds; the raw value beside the engineering value where
  unpacking or ``set_raw`` gave one; whether each slot holds its
  ``initialValue``; and the whole values of fields that have no slots.
  ``Mission::store`` makes one, every slot holding its
  ``initialValue`` where it has one.
- ``Scratch``: a packet decoded and not yet committed, with the list of
  the slots it set; ``Mission::unpack`` fills it, setting nothing unless
  the whole packet decodes; ``Store::commit`` copies its values into the
  store.
- Room: a string or binary slot has room for its type's largest value,
  from its encoding, or the maximum field size where the size is
  dynamic; an array has a slot for each element of its largest size,
  and an array with no largest size has no slots and is kept whole.
  Under ``Options::dynamic_allocations``, a designation made when the
  mission is read and off by default, values with no largest size start
  empty and grow (`the manual, Code without dynamic allocation
  <tcs-xtce.html#code-without-dynamic-allocation>`__).
- ``Monitor``: alarm state carried across packets, sized when it is
  made.
- The interpreter reads a condition's values through the ``Look``
  trait, which gives a value by the number of the packet's ``Local``
  holding it. Where no ``Local`` of the packet holds a referenced
  parameter, the compiler refuses the condition; that is the refusal
  undefined 168 lists.

What is missing: decoding never reads the store; nothing records when a
value came, from where, or whether it was valid; nothing keeps an
earlier value; and nothing says which thread may read while another
commits.

Design
======

Where it lives
--------------

In ``tcsxtce-parse``, beside ``Store``, as part of the run-time codec.
Decoding reads it, and decoding is the codec's; the processor of #241,
in a crate of its own (#241's decision 2), depends on
``tcsxtce-parse`` and so can use a type defined there, while the codec
could not use one defined in the processor's crate. The table is
behaviour in the sense of `--allow-behaviour
<tcs-xtce.html#structure-and-behaviour-allow-behaviour>`__ only where it
judges something (alarms and validity already are); holding values and
reading them while decoding is structure, as the store is today.

The proposal (`D2`_) is a type of its own, called ``ValueTable`` here
pending `D1`_, that holds a ``Store`` for its values and adds what a
store lacks. The values are kept once, in the store's storage, so
nothing about storing a value is written twice; the table's own fields
are the record of each value. A program that only packs and unpacks
packets, as today, uses a ``Store`` and never meets the table.

An entry
--------

The table has one entry per slot. Each holds:

.. list-table::
   :header-rows: 1
   :widths: 22 78

   * - Field
     - What it holds, and why
   * - value
     - The engineering (calibrated) value, as ``Store`` holds it now:
       what a reference with ``useCalibratedValue`` true reads.
   * - raw value
     - The raw value where one is known, as ``Store`` holds it now:
       what a reference with ``useCalibratedValue`` false reads. A value
       given by an algorithm, a ``ParameterToSet``, the program or an
       ``initialValue`` has none until something encodes it; what a raw
       reference reads then is `O5`_. Kept only for slots that some
       reference reads raw, or that a packet carries (packing needs it).
   * - state
     - ``Unset`` (no value yet), ``Initial`` (its ``initialValue``,
       nothing having replaced it), or ``Recorded``. ``Store``'s
       ``from_initial`` flag is the first two told apart.
   * - origin
     - What gave a ``Recorded`` value: a packet (with the container's
       node), an algorithm's output, a ``ParameterToSet``, the program
       speaking for the data source, an operator, or a restore
       (`Persistence`_). Reported to programs; used by the readOnly
       check; never read by a condition.
   * - time
     - The time the program gave when the value was recorded
       (`Time`_), or none for ``Unset`` and ``Initial``.
   * - validity
     - ``Valid``, ``Invalid`` or ``Unjudged``: the outcome of the
       parameter's ``ValidityCondition`` for this value, ``Unjudged``
       where it has none or it wasn't evaluated. See `Validity`_.
   * - sequence
     - A count of the values recorded in the slot, which grows by one
       with each; a reader compares two to see whether the slot
       changed, and the history (`Instances and history`_) is indexed
       by it. 64 bits, which can't wrap in any mission's life.

Of these, value, raw value and the ``Initial`` state exist; origin,
time, validity and sequence are new, about 24 bytes a slot, all in
arrays sized when the table is made. As an estimate only, a mission of
10,000 slots adds about 240 kB.

Sizing and allocation
---------------------

The user's rule: once the software runs, nothing allocates unless a
designation made at setup allows it. The table follows the store:

- **One entry per slot, made with the table.** The slots are the
  store's: every parameter, a packet's or not, with an entry for each
  member and each element of its largest size. A program carries a
  ``SlotId`` (an index), never a name, and the conditions compiled
  into the mission carry slot indices too: a reference that reaches
  the table is bound to its slot when the mission is read, so nothing
  is looked up by name while packets are decoded.
- **Strings and binary values** have the room their encoding gives,
  as now. A string or binary *session variable* has no encoding to
  give one; today its room is zero, so it can hold nothing. Room for
  it comes from, in order: its type's ``SizeRangeInCharacters``
  maximum, under ``--resolve-open size-range:characters`` only (four
  bytes a character in UTF-8); else a size the program states in the
  table's limits for that parameter; else dynamic allocations. Without
  any of them, a condition or set that reaches such a value is refused
  when the table is made, naming the parameter and the three ways
  (`D5`_). A value longer than its room is refused when it is
  recorded, as ``Store::set`` refuses one now, and never cut short.
- **Arrays with no largest size** have no slots and are kept whole, as
  now. A reference into one from outside its packet is refused when the
  mission is read unless the mission is read with dynamic allocations;
  with them, its whole value grows as it needs.
- **History** (`Instances and history`_): a ring per slot that needs
  one, of the depth the mission needs, made with the table.
- **Snapshots** for readers (`Thread safety`_) are tables of the same
  mission, made at setup; copying into one allocates nothing.

Making the table can fail -- a limit not given, a mission of another
table -- and says why, as ``Mission::store`` cannot today; so it
returns a ``Result`` (`The interface`_).

When entries change
-------------------

Within one packet
~~~~~~~~~~~~~~~~~

The order follows from 3.4.4's rule that the container's value wins
where the container holds the parameter, and from the codec's rule that
nothing is set unless the whole packet decodes:

1. **Decode** into a ``Scratch``. Each condition met on the way -- an
   ``IncludeCondition``, a derived container's ``RestrictionCriteria``,
   a ``DiscreteLookup``'s criteria, a context calibrator's
   ``ContextMatch`` -- reads each parameter it names from one of three
   places, decided when the mission is read, not while decoding:

   a. the packet, where an entry before the condition holds the
      parameter (``instance-zero`` and ``instance-past`` say which
      copy, as now);
   b. a later entry of the same packet: `contradictory 79
      <xtce-issues.html#contradictory-79>`__'s ``forward-condition``,
      whose planned ``history`` reading is the table's entry;
   c. the table, where nothing in the container holds it: undefined
      168, settled by the Green Book.

   The table is only read here. A packet whose decoding fails leaves it
   as it was.
2. **Judge validity and alarms** for the packet's values, with the
   packet's values first and the table's behind them (a ``Look`` over
   both). A ``ValidityCondition`` or an alarm that reads a parameter of
   another packet reads the table's entry, when the alarm is evaluated
   as ``alarm-reevaluation`` says (`incomplete 17
   <xtce-issues.html#incomplete-17>`__). Whether an output an algorithm
   computes from this packet is read before or after it is recorded is
   `O6`_.
3. **Commit**: every slot the packet set is recorded at once, with the
   time the program gives, the origin "packet", the validity step 2
   found, and one more in its sequence. Slots the packet didn't set
   (an entry left out by its ``IncludeCondition``, a parameter of
   another packet) keep their entries; that a left-out entry keeps its
   old value is what ``absent-initial:absent`` already says. A
   parameter the packet holds more than once is `O1`_.
4. **Afterwards** -- algorithms triggered by the packet, alarms over
   time, verifiers -- is the processor's (#241); each output it records
   is a value like a packet's.

Committing after judging, rather than before, matters only for values
the packet doesn't hold: for those it holds, the packet's value comes
first either way.

Across packets
~~~~~~~~~~~~~~

Instance 0 is the value decommutated last (660.1-G-2, 3.4.4, p. 3-18):
the last committed, in the order the program commits, whatever the
values' own times. The specification and schema say "current value"
and no more; the Green Book's words decide it, so the table follows
them with no option, as `the manual says of such points
<tcs-xtce.html#where-the-element-description-settles-a-point>`__. A program
reprocessing archived packets, which COSMOS keeps out of its current
value table with its "stored" flag, uses a table of its own for them
(`D6`_).

Other writers
~~~~~~~~~~~~~

Besides a packet's commit, a value is recorded by:

- the program, for a session variable or as an operator's setting;
  a ``readOnly`` parameter is refused unless the program says it
  speaks for the data source (schema line 1077);
- an algorithm's output, a ``ParameterToSet`` and a restore, all
  through the processor (#241); the user's ruling under
  ``instance-past`` makes each a recorded value like a packet's. Which
  stands when a packet and an algorithm both write one parameter is
  #241's U11.

Every write goes through one function of the table, so the record
(origin, time, sequence, history) is kept in one place.

No value yet, and initial values
--------------------------------

An entry is ``Unset`` until something records a value, unless the
parameter has an ``initialValue``, which the table starts with, as the
store does (state ``Initial``). XTCE doesn't say what a condition reading
an ``Unset`` entry gives: `undefined 129
<xtce-issues.html#undefined-129>`__. tcs-xtce's options for it, one per
context, are ``no-value-yet-alarm``, ``-criterion``, ``-input``,
``-constraint``, ``-significance`` and ``-time``; most of their
readings other than ``reject`` are refused today as needing a processor
or values across packets, and the table is what they need. The
conformance suite has, as the user decided on 2026-12-22 (Q179, with
Q316 dividing them on 2026-12-23), two more not yet in tcs-xtce's list:
``no-value-yet-context`` for an alarm's ``ContextMatch`` and
``no-value-yet-validity`` for a ``ValidityCondition``, each with
``reject``, ``not-evaluated``, ``false`` and ``true``. They come with the
table. The decode-time conditions -- ``IncludeCondition``,
``RestrictionCriteria``, a calibrator's ``ContextMatch``, a lookup --
have no such option on either list: `O2`_.

Whether an ``initialValue`` counts among the recorded values that a
negative instance reaches is `O4`_.

Validity
--------

The entry keeps the outcome of the value's ``ValidityCondition`` beside
the value, so that a reader in a later packet can act on it as one in
the same packet does. Under ``validity-effect:mark-only`` and
``no-alarm`` that is all; under ``withhold`` and
``withhold-calibration``, a withheld value is absent to its readers "as
though the packet didn't hold it" (`undefined 119
<xtce-issues.html#undefined-119>`__); across packets that wording has
two meanings, `O3`_.

A ``ValidityCondition`` judged for a value no packet brings (one set by
a command, or an ``initialValue``) is the suite's
``validity-without-packet`` point (Q472, Q480), the processor's to
judge; the table records the outcome.

Instances and history
---------------------

Instance 0 is the entry. An instance of -*k* is the value recorded *k*
values before it, counting every recorded value from any origin (the
user's ruling under ``instance-past``). The table keeps a ring of
earlier values only for the slots that need one, as deep as the most
negative instance of any reference that reaches the table for that
parameter, found when the mission is read; ``ParameterValueChange`` and
``ThisParameterOperand`` add their needs when the processor is built
(#241's "(c) Sizing everything at load", which this replaces for
values). A ring holds values, raw values where kept, times and
validity, each in room made with the table; a string or binary value
has its slot's room in every place of the ring.

A negative instance read before that many values have come has no
value yet (`No value yet, and initial values`_). Inside a container,
``instance-past``'s readings stay as they are; its planned ``history``
reading, an earlier packet's value, reads the ring.

Positive instances stay refused (#241's U46).

The alarm monitor keeps its own samples, which count only the values
an alarm judged; it does not share the ring, as the two count
different things.

Time
----

Each write carries the time the program gives, which the table stores
and never reads a clock for: a live program passes the time a packet
arrived, a program reprocessing an archive passes each packet's time,
and a test passes a virtual clock. Its type is #241's ``Time``, integer
nanoseconds from an epoch the program names (#241's decision 6), which
moves into ``tcsxtce-parse`` so that the table and the processor share
it (`D7`_). A packet's slots all get the one time. When
``TimeAssociation`` is built, a value's own time (from its time
parameter and offset) becomes a second field; until then nothing
claims a value's generation time.

Thread safety
-------------

``ValueTable`` is ``Send`` and ``Sync``, with no ``Rc``, ``Cell``,
``RefCell`` or raw pointer; a compile-time assertion keeps it so.

- **One writer.** Recording takes ``&mut self``: a packet's commit,
  each other write, a restore. So one thread at a time writes, which
  Rust's borrow rules enforce without a lock of the table's own.
- **Readers.** Decoding with the table, judging validity and alarms,
  and reading entries take ``&self``, so any number of threads read at
  once while nothing writes.
- **Sharing.** A program that reads on other threads while one thread
  decodes and commits wraps the table in ``std::sync::RwLock``, as
  Yamcs's ``LastValueCache`` guards its own (see `Terms in use`_). A
  reader then holds a commit off only while it reads. A reader that
  must not hold one off at all, such as a display, asks the writing
  thread to copy the table into a snapshot made at setup
  (``copy_into``), and reads that; the copy allocates nothing.
- **Decoding in parallel.** Two packets decoded against one table at
  once both see the table as it was before either; decoded one after
  the other, the second sees the first's values. To keep the results
  those of the order the packets came in, decode and commit each packet
  in one step on the writing thread, as #241's ``packet`` step does.
  Decoding in parallel stays possible for packets whose conditions read
  nothing the others write; the table doesn't check that, and says so
  in its documentation.

Why no lock inside the table: a lock per entry costs on every read,
and a lock-free scheme for values of any size (a sequence lock, or
swapping whole copies) needs either ``unsafe`` code, which the run-time
codec has none of, or an allocation per swap (`D4`_).

C: an ``xtce_dyn_table`` may be read by several threads at once through
the functions taking a ``const`` pointer while no thread writes; a write
needs the only reference. The C++ wrapper says the same.

Persistence
-----------

``persistence``, true by default, asks for values to survive a restart
as far as the implementation can or defines (schema line 1080; 660.1-G-2
4.3.3.8). The table has no storage of its own and does no I/O, so its
extent, which this document defines, is: the program may save the
table into a buffer and restore it, and when it does,

- a save writes the entries of the parameters whose ``persistence`` is
  true, with their state, origin, time, validity and sequence, after a
  header naming the format's version and the mission's digest
  (``xtce-digest``'s);
- a restore refuses bytes of another digest or format version, naming
  both, and bytes that don't parse exactly; restored entries have the
  origin "restore"; every other entry keeps its ``initialValue`` or
  stays ``Unset``;
- the most bytes a save can take is known when the table is made, so a
  program can make the buffer at setup.

Whether to build it with the table or later, and whether a save should
survive a changed document, are `D8`_. Yamcs's ``LastValueCache`` lists
the values of the parameters flagged to persist in the same way.

The interface
-------------

A sketch, not final; names follow ``dynxtce``'s and wait on `D1`_.

Rust::

    /// What the mission can't say about the table's room.
    pub struct TableLimits {
        /// Room for session strings and binary values (see D5),
        /// given at setup.
        pub session_room: Vec<(SlotId, usize)>,
        ...
    }

    impl Mission {
        /// Makes a table with every entry and ring it will need.
        pub fn value_table(&self, limits: &TableLimits)
            -> Result<ValueTable, TableError>;
        /// Decodes as unpack does, reading the table where the
        /// packet doesn't hold a parameter.
        pub fn unpack_with(&self, node: NodeId, bytes: &[u8],
            table: &ValueTable, scratch: &mut Scratch)
            -> Result<NodeId, RunError>;
        // and classify_with, pack_with, validity_with,
        // alarms_with and monitor_alarms_with, the same way
    }

    impl ValueTable {
        pub fn commit(&mut self, scratch: &Scratch, t: Time)
            -> Result<(), TableError>;
        pub fn set(&mut self, slot: SlotId, v: Datum<'_>, t: Time,
            by: Origin) -> Result<(), TableError>;
        pub fn entry(&self, slot: SlotId) -> Entry<'_>;
        pub fn earlier(&self, slot: SlotId, back: u32)
            -> Option<Entry<'_>>;
        pub fn copy_into(&self, out: &mut ValueTable)
            -> Result<(), TableError>;
        pub fn save_into(&self, out: &mut [u8])
            -> Result<usize, TableError>;
        pub fn restore(&mut self, bytes: &[u8])
            -> Result<(), TableError>;
        pub fn store(&self) -> &Store;
    }

``Entry`` gives the value as a ``Datum`` borrowed from the table, the
raw value as a ``RawValue``, and the state, origin, time, validity and
sequence. ``TableError`` carries numbers and handles, never text
(``Foreign``, ``ReadOnly { slot }``, ``TooLong { slot, room }``,
``Digest``, ``Format { at }``), and ``Mission::describe_into`` writes
its message into the caller's buffer, as for ``RunError``. ``unpack``
and the other existing functions keep their signatures; given a
packet whose conditions read the table, they fail with
``RunError::Unsupported`` naming the ``_with`` function to use, so no
existing program's results change silently.

C, in ``libtcsxtce-parse``, declared in the one header ``tcsxtce.h``:
every fallible function returns an ``xtce_dyn_result`` by value, values
through out-parameters, messages through ``xtce_dyn_describe`` into the
caller's buffer; no errno, no "last error"::

    xtce_dyn_result xtce_dyn_table_new(const xtce_dyn_mission *m,
            const xtce_dyn_table_limits *limits,
            xtce_dyn_table **out);
    xtce_dyn_result xtce_dyn_unpack_with(const xtce_dyn_mission *m,
            xtce_dyn_node n, const uint8_t *data, size_t len,
            const xtce_dyn_table *t, xtce_dyn_scratch *s,
            xtce_dyn_node *out);
    xtce_dyn_result xtce_dyn_table_commit(xtce_dyn_table *t,
            const xtce_dyn_scratch *s, int64_t time);
    xtce_dyn_result xtce_dyn_table_entry(const xtce_dyn_table *t,
            xtce_dyn_slot slot, xtce_dyn_entry *out);
    void xtce_dyn_table_free(xtce_dyn_table *t);

C++ wraps it as ``tcsxtce::ValueTable``, each fallible call returning
``std::expected`` and never throwing. Python gets
``tcsxtce_parse.dynxtce.ValueTable`` from the existing extension, a
bridge to the Rust type, raising the package's existing exceptions as
its other classes do (Python is not embedded).

Refusals it lifts
=================

.. list-table::
   :header-rows: 1
   :widths: 24 76

   * - Issue
     - What changes
   * - undefined 168 (#310)
     - Every condition #310 refuses as not yet supported reads the
       table: telemetry ``IncludeCondition`` and ``RestrictionCriteria``,
       a command container's ``IncludeCondition`` on a parameter, a
       calibrator's ``ContextMatch``, a ``DiscreteLookup``'s criteria,
       ``AlarmConditions``, an alarm's ``ContextMatch`` and a
       ``ValidityCondition``. Its "Not implemented" entry goes. The
       generated codecs keep refusing (`D9`_).
   * - contradictory 79
     - ``forward-condition:history`` becomes buildable: an
       ``IncludeCondition`` on a later value reads the table, and, as
       planned, a derived container's ``RestrictionCriteria`` on its
       own entries too.
   * - incomplete 17
     - ``alarm-reevaluation:own-update`` reads the latest value of a
       parameter from another packet instead of refusing it (known
       fault 13). ``any-named`` still needs the processor, which
       evaluates again when another parameter changes; the sequence
       numbers tell it which did.
   * - undefined 129
     - The readings other than ``reject`` of ``no-value-yet-alarm`` and
       ``no-value-yet-criterion`` can be built for values across
       packets; the suite's ``no-value-yet-context`` and
       ``no-value-yet-validity`` join tcs-xtce's list. ``-input``,
       ``-constraint``, ``-significance`` and ``-time`` still wait for
       the processor, which evaluates those contexts.
   * - undefined 90
     - ``instance-past``'s planned history reading reads the rings.
   * - undefined 37
     - ``absent-initial``'s planned ``last-value`` reading reads the
       entry (and see `O7`_).
   * - known faults
     - 13 (alarm context, validity or criterion from another
       container); 16's ``seq-context-calibrator-other-packet``; and the
       2026-12-25 fault in which an ``IncludeCondition`` on a local
       parameter with no encoding is refused (suite
       ``named-raw-no-encoding``).

Fit with the processor design
=============================

#241's "Proposed shape" already has the parts: its *Values* module is
"the ``Store`` with time, source and history per slot", read through a
``Look`` with the packet on top, and its requirement R10 is this
table's purpose. The table is that module, designed in full and built
first, because the codec needs it before the processor exists. #241
would change in these places, none of which this document edits:

1. **Where the values live.** *Values* moves from the processor crate
   to ``tcsxtce-parse`` (`Where it lives`_); the processor owns a
   ``ValueTable`` and calls the codec's ``_with`` functions. Its
   decision 2 stands for everything else.
2. **Phase 1.** "The values with history" leaves phase 1 for a phase
   before it, this table, which also lifts undefined 168 in the codec
   alone; the processor's phase 1 builds on it.
3. **Time.** ``Time`` (decision 6) moves to ``tcsxtce-parse`` with
   the table.
4. **The step's order.** #241 commits a packet's values, runs its
   algorithms, then checks alarms. Here validity and alarms are judged
   before the commit, with the packet over the table, which gives the
   same values for the packet's own parameters; for an algorithm's
   output derived from the same packet the two orders differ, which is
   `O6`_, and #241's step should follow its decision.
5. **U14** (a value from another packet never received) is overtaken
   by undefined 129's options and the suite's ``no-value-yet-context``
   and ``no-value-yet-validity`` (Q179, Q316), and, for decode-time
   conditions, by `O2`_.
6. **U15** (a value the packet holds later) is ``forward-condition``
   (contradictory 79), whose ``history`` reading reads this table; and
   where the packet holds the value earlier, 3.4.4's container
   precedence settles it. U15 can point to those and close.
7. **U16** (what an instance counts across packets) is settled by the
   user's ruling under ``instance-past`` (Q151, Q206): every recorded
   value, from any origin. U16's "reject where a parameter has more
   than one source" no longer applies.
8. **Its line "the last recorded value"** (U32, ``ParameterValueChange``)
   and **"no current value"** (U50, ``ThisParameterOperand`` in a
   ``Derivation``) read the table's ``Unset`` state and ring; nothing
   in their readings changes.
9. **(c) Sizing everything at load**: the slot and the history per
   parameter are the table's, sized as `Sizing and allocation`_ says,
   including room for session strings (`D5`_).

Decisions for the user
======================

Design choices, not points of XTCE; each gives a recommendation.

.. _D1:

D1. **The name.** (1) ``ValueTable``, "the current value table" in the
    documentation, with the Green Book's "conceptual value table" named
    beside it; (2) ``CurrentValues``; (3) ``Cvt``, short but opaque to a
    reader outside ground systems; (4) ``LastValues``, after Yamcs.
    Recommended: 1.

.. _D2:

D2. **Its own type or more of Store.** (1) A ``ValueTable`` holding a
    ``Store``, adding the record of each value; (2) the record added to
    ``Store`` itself, every store keeping time and history; (3) a table
    with storage of its own. Recommended: 1: a store made to pack one
    command carries none of it, and no storage code is written twice.

.. _D3:

D3. **The codec's functions.** (1) New ``_with`` functions taking the
    table, the existing ones unchanged and refusing what needs it; (2)
    a table argument, optional, added to the existing functions, which
    breaks every caller. Recommended: 1.

.. _D4:

D4. **Sharing between threads.** (1) No lock inside; the program's
    ``RwLock``, and ``copy_into`` snapshots for readers that mustn't
    hold off a commit; (2) a ``RwLock`` inside the table; (3) a
    lock-free double buffer. Recommended: 1 (`Thread safety`_ says
    why); 2 hides a cost every single-threaded program pays, and 3
    needs ``unsafe`` or allocation.

.. _D5:

D5. **Room for session strings and binary values**: from
    ``SizeRangeInCharacters`` under ``size-range:characters``, else a
    size in ``TableLimits``, else dynamic allocations, else refused when
    the table is made, the refusal naming all three. Recommended: as
    stated; the alternative, room for the longest literal the document
    gives the parameter, would let a later set fail at run time.

.. _D6:

D6. **Archived data.** (1) No flag: a program reprocessing archived
    packets makes a second table; (2) a "stored" flag on ``commit``
    that leaves the table as it was, as COSMOS's interface flag does.
    Recommended: 1; under 2, a stored packet's conditions would read
    live values, mixing two timelines.

.. _D7:

D7. **Time.** #241's ``Time``, moved into ``tcsxtce-parse``, one per
    commit; ``i64`` or ``i128`` settled when it is built.
    Recommended: as stated.

.. _D8:

D8. **Persistence.** (1) Save and restore as `Persistence`_
    describes, bound to the mission's digest, built in a phase after
    the table; (2) the same, built with the table; (3) none: the
    documentation says tcs-xtce keeps nothing across a restart.
    Recommended: 1. Keying saved entries by name, so that a save
    survives an edited document, is possible later; it needs rules for
    a parameter whose type changed, which are new design points.

.. _D9:

D9. **Generated codecs.** (1) They keep refusing a condition that
    reads the table, until #241's decision 8 (option 2, a processor fed
    the packet's bytes) gives them one; (2) a table in each generated
    runtime (Rust, C, Python). Recommended: 1; 2 is a second
    implementation of the table in each language.

Open points
===========

Points where XTCE's documents leave the table's behaviour undefined,
incomplete, ambiguous or contradictory, which the design needs read. None
is decided: each waits for the user. "Reject" means the default refuses
what the readings treat differently, naming the option that relaxes it.

.. _O1:

O1. **A parameter one packet holds more than once**: which copy the
    table records, and whether the others enter its history. The
    schema's annotation makes instance 0 a container's first value, the
    Green Book the value decommutated last (`contradictory 28
    <xtce-issues.html#contradictory-28>`__, whose ``instance-zero``
    reads only references inside the packet). Readings: (a) ``reject``
    such a packet's commit where a reference reaches the table for that
    parameter; (b) ``each-in-order``: each copy is recorded in order,
    so the last is instance 0 and the earlier ones are its history, as
    the Green Book reads instance 0; (c) ``first``: only the first is
    recorded. Recommendation: reject by default; offer (b) and (c).
    Today a second copy has no slot and is kept whole, so the store
    holds the first.

.. _O2:

O2. **A decode-time condition reading a parameter with no value yet.**
    An ``IncludeCondition``, ``RestrictionCriteria``, calibrator
    ``ContextMatch`` or lookup reads a table entry that is ``Unset``:
    undefined 129, but none of its contexts covers these. Readings: (a)
    ``reject``: refuse a document where such a condition can read a
    parameter with no ``initialValue`` from the table; (b) ``false``:
    the comparison doesn't hold (the entry is left out, the derived
    container doesn't match, the next context or the default calibrator
    applies, the lookup takes its next entry); (c) ``true``: it holds;
    (d) ``packet-error``: decoding the packet fails, naming the
    parameter. A ``wait`` reading doesn't fit: decoding can't wait for
    a later packet. Recommendation: reject by default; offer (b), (c)
    and (d), as a new context of undefined 129.

.. _O3:

O3. **A withheld value across packets.** Under ``validity-effect``'s
    withhold readings, a value whose ``ValidityCondition`` doesn't hold
    is absent to its readers as though the packet didn't hold it. A
    reader in another packet then reads the table, and "as though the
    packet didn't hold it" could mean either: (a) ``reject``: refuse
    a withhold reading where a reference from another packet reads
    such a parameter; (b) ``no-value``: the entry reads as having no
    value, so that the context's ``no-value-yet`` option decides; (c)
    ``last-valid``: the reader gets the latest value that was valid,
    the table keeping it beside the latest value. Recommendation: reject
    by default; offer (b) and (c). (c) needs a second value per slot
    with a ``ValidityCondition``, sized at setup.

.. _O4:

O4. **An initialValue in the history.** Before any value comes, instance
    0 is the ``initialValue`` (it is the parameter's value, and
    undefined 129's ``reject`` already treats it as one). Once one
    comes, nothing says whether instance -1 is the ``initialValue`` or
    has no value. Readings: (a) ``reject``: refuse a negative instance
    from the table on a parameter with an ``initialValue``; (b)
    ``counts``: the ``initialValue`` is the first recorded value; (c)
    ``not-counted``: only values recorded after setup count.
    Recommendation: reject by default; offer (b) and (c).

.. _O5:

O5. **The raw value of a value no packet gave.** A reference with
    ``useCalibratedValue`` false reads the raw value; a value set by the
    program, an algorithm, a ``ParameterToSet`` or an ``initialValue``
    has none until it is encoded (``RawValue::NotYetEncoded``). For a
    type with no encoding the suite's ``raw-no-encoding`` already
    decides; this is a type with one. Readings: (a) ``reject``: refuse
    such a reference where a value without a raw value can reach it;
    (b) ``encode``: work out the raw value as packing would, through the
    type's calibrator and encoding, refusing the value where that
    isn't exact; (c) ``no-value``: read it as no value yet.
    Recommendation: reject by default; offer (b) and (c).

.. _O6:

O6. **A packet's alarms and validity, and outputs derived from it.**
    An alarm or ``ValidityCondition`` of a packet's parameter
    that reads a parameter an algorithm computes from that packet: XTCE
    doesn't say whether it reads the output computed from this packet
    or the one before. Readings: (a) ``reject``: refuse such an alarm
    or condition; (b) ``after-derivation``: algorithms run, and their
    outputs are recorded, before the packet's alarms and validity are
    judged (#241's order); (c) ``before-derivation``: judged first, with
    the outputs from earlier packets. Recommendation: reject by default;
    offer (b) and (c). Related to, but not the same as, #241's U3-U5.

.. _O7:

O7. **A parameter of the container that this packet left out.** A
    condition names a parameter that an entry before it holds, but the
    entry's ``IncludeCondition`` left it out of this packet. 3.4.4 makes
    the container take precedence where it holds the parameter, which
    it doesn't this time. Readings: (a) ``reject``; (b) ``absent``: the
    packet's value is absent, as tcs-xtce reads it today; (c)
    ``last-value``: the table's entry, the value from the last packet
    that held it. This extends `undefined 37
    <xtce-issues.html#undefined-37>`__, whose ``absent-initial`` plans a
    ``last-value`` reading for parameters with an ``initialValue``.
    Recommendation: reject by default, as an option of undefined 37's;
    offer (b) and (c). (b) is today's behaviour, which accepts such a
    document without a word; making reject the default would refuse
    documents accepted now, so it is the user's to choose.

Testing
=======

The conformance suite
---------------------

The suite's tests that would change outcome for tcs-xtce, by group:

- **Values from another packet** (undefined 168):
  ``alarm-context-other-packet``, ``alarm-validity-other-packet``,
  ``seq-context-calibrator-other-packet``, and the parts of
  ``named-reevaluation-count`` under ``own-update``: refused today,
  each to pass.
- **No value yet**: ``named-no-value-yet-context`` and
  ``named-no-value-yet-validity``, "unstated" for tcs-xtce today,
  selectable once the two options join tcs-xtce's list;
  ``named-no-value-yet-alarm`` and ``named-no-value-yet-criterion``'s
  readings other than ``reject``.
- **Forward conditions**: ``forward-condition`` and
  ``forward-condition-include`` under ``history``, which tcs-xtce lacks
  (``ics/tcs-xtce.toml``).
- **Session variables and local parameters**: ``named-raw-no-encoding``
  (the 2026-12-25 fault); ``excmd-local-no-encoding`` and
  ``named-validity-without-packet`` and ``-initial`` once the processor
  sets values. ``session-scope`` stays untestable, for the reason its
  test gives.
- **Instances**: ``named-instance-past`` and ``alg-instance-past`` for
  references that reach the table, with the history reading.
- **Each open point**: a test per reading of `O1`_-`O7`_ once decided,
  each where its readings differ, and its ``reject``.

tcs-xtce's own tests
--------------------

- **Each entry field**: state, origin, time, validity and sequence after
  a commit, a set, a left-out entry and a failed decode (which changes
  nothing).
- **Precedence**: a condition reading a parameter the packet holds
  earlier, later (each ``forward-condition`` reading) and not at all,
  with the table holding a different value each time.
- **Order**: two packets committed in either order give instance 0 of
  the later commit, whatever their times.
- **History**: rings at their depth; a negative instance before enough
  values have come; the ring of a string at its room.
- **Room**: a session string with each source of room, and refused with
  none, naming the three; a value too long refused, never cut.
- **No allocation**: a counting allocator over every call after
  ``value_table``, as the run-time codec's check does, with and without
  dynamic allocations.
- **Threads**: ``Send`` and ``Sync`` asserted at compile time; readers
  on several threads under a ``RwLock`` while one commits, the results
  those of the commits' order.
- **Persistence**: a save restored gives the same entries for
  ``persistence`` true and initial ones for the rest; a save of another
  digest, another format version, or cut short, refused, naming why.
- **Existing functions**: ``unpack`` given a packet that needs the table
  fails, naming ``unpack_with``; every existing test's results
  unchanged.
- **Bridges**: the same cases through C, C++ and Python.

Each fault found gets a test that fails without its fix.

Phases
======

A guess, from the size of the store and of #310:

1. The table: entries, room, commit, set, entry reading, ``Time``;
   decoding, packing, validity and alarms reading it; undefined 168's
   refusals lifted; the bridges. About 1.5 weeks.
2. The readings: ``no-value-yet-context`` and ``-validity``,
   ``forward-condition:history``, ``alarm-reevaluation:own-update``
   across packets, and the open points as decided. About 1 week,
   depending on the decisions.
3. History rings and ``instance-past``'s history reading. About 3
   days.
4. Snapshots and persistence (`D8`_). About 3 days.

About 3 weeks in all, a guess; phases 3 and 4 can run beside 2. The
open points of each phase must be decided before it starts.

References
==========

- CCSDS, *XML Telemetric and Command Exchange (XTCE)---Element
  Description*, CCSDS 660.1-G-2 (an Informational Report, the Green
  Book), issue of August 2021.
  https://public.ccsds.org/Pubs/660x1g2.pdf (checked
  2026-12-26). Sections 3.4.4 (pp. 3-17, 3-18), 4.3.2.3.6 (p. 4-56),
  4.3.3.4 (p. 4-125), 4.3.3.6 and 4.3.3.7 (p. 4-127), 4.3.3.8 and
  4.3.3.10 (p. 4-128), 4.3.3.12 (p. 4-130), 5.8.3 and 5.8.4 (p. 5-29),
  5.10 (p. 5-30).
- CCSDS, *XML Telemetric and Command Exchange (XTCE)*, Recommended
  Standard CCSDS 660.0-B-2 (the Blue Book), issue of February 2020,
  which adopts XTCE 1.2.
  https://public.ccsds.org/Pubs/660x0b2.pdf (checked 2026-12-26).
- Object Management Group, *XML Telemetric and Command Exchange
  (XTCE)*, version 1.3, formal/26-06-09, March 2026, and its schema
  ``SpaceSystem.xsd`` of 20250214 (``xtce-1.3.xsd`` here):
  ``ParameterInstanceRefType`` (lines 1033-1043), ``ValidityCondition``
  (line 1054), ``readOnly`` (line 1075), ``persistence`` (line 1080).
  https://www.omg.org/spec/XTCE/1.3/About-XTCE and
  https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd (both checked
  2026-12-26).
- OpenC3, Inc., *Telemetry*, OpenC3 COSMOS documentation, section
  "Received Time and Packet Time", on the current value table and the
  stored flag. https://docs.openc3.com/docs/configuration/telemetry
  (checked 2026-12-26).
- OpenC3, Inc., *Class: OpenC3::CvtModel*, API documentation of the
  ``openc3`` Ruby gem, version 6.9.1.
  https://www.rubydoc.info/gems/openc3/6.9.1/OpenC3/CvtModel (checked
  2026-12-26).
- Space Applications Services, *Parameter Retrieval*, Yamcs Server
  Manual, "Parameter Cache options": `the manual's page
  <yamcs-cache_>`_ (checked 2026-12-26).
- Space Applications Services, *Class LastValueCache*, Yamcs Java API
  documentation (``org.yamcs.parameter``), latest version: `the
  class's page <yamcs-lvc_>`_ (checked 2026-12-26).
- tcs-xtce pull request #241, ``docs/processor-design.rst``, the
  processor design, and #310, undefined 168: open for review.
  https://github.com/vomlehn/tcs-xtce/pull/241 and
  https://github.com/vomlehn/tcs-xtce/pull/310.

.. _yamcs-cache: https://docs.yamcs.org/yamcs-server-manual/
   services/instance/parameter-retrieval/
.. _yamcs-lvc: https://docs.yamcs.org/javadoc/yamcs/latest/
   org/yamcs/parameter/LastValueCache.html

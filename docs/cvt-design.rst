===========================================
tcs-xtce Design: The Current Value Table
===========================================

Status: a design, 2026-12-26; building began 2026-12-27. Built so far,
part of phase 1 (`Phases`_): the table, its entries, its lock,
``commit``, ``set``, reading entries, ``Time`` and ``Mission::judge``,
which the manual's `The current value table (CVT)
<tcs-xtce.html#the-current-value-table-cvt>`__ describes, and decoding
and encoding reading it through ``Mission::unpack_with``,
``classify_with``, ``measure_with`` and ``pack_with`` (undefined 168),
with the readings of O1, O2, O4 and O7 (and of
``no-value-yet-context`` and ``no-value-yet-validity``, which the
conformance suite names), of phase 3 the rings of earlier values
that a negative instance outside the container reads, and of phase 4
saving and restoring (`D8`_), as ``Mission::cvt_restored``, which makes
a table from a save, rather than the sketch's ``Cvt::restore``, with
the C, C++ and Python interfaces (`The interface`_; the C entry is
``xtce_dyn_table_entry``, as ``xtce_dyn_entry`` names a container's
entry already, and the C table keeps its mission, so its functions
take no mission but the ``_with`` ones and ``xtce_dyn_cvt_restored``);
and, after the user's decisions of 2026-12-28, the points O3, O5 and O6
as ``--resolve-open`` options (undefined 119, incomplete 35 and
undefined 185), with ``withheld-across-packets:no-value`` and
``raw-of-unencoded:no-value`` built and the other readings refused as
not implemented, the room of session variables as `D5`_ now says, a
bound on how far back the rings reach (`Instances and history`_), and
saves bound to the ``--resolve-open`` readings too (`D8`_). The
user approved writing it on 2026-12-26 and, the same day, decided its
design choices (`Design decisions`_, D1-D9) and its UAC points
(`Points decided`_, O1-O7: where XTCE is undefined, incomplete,
ambiguous or contradictory). It belongs with the processor design of pull request #241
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
supported. Pull request #310, merged on 2026-12-26, lists the point as
`undefined 168 <xtce-issues.html#undefined-168>`__ ("A condition on a
parameter its packet doesn't carry") and says why: the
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
current value table (CVT), and what the Green Book calls a conceptual
value table. This document designs it, as the type ``Cvt`` (`D1`_).
Once it is built, the refusals of undefined 168 go, for every condition
#310 lists:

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
the history reading of a negative ``instance`` (`undefined 90
<xtce-issues.html#undefined-90>`__) and ``absent-initial``'s planned
last-value reading (`undefined 37 <xtce-issues.html#undefined-37>`__);
and it is the fix for known fault 13, a valid document refused because
its alarm context, validity condition or criterion reads a parameter
decoded in another container.

Terms in use
============

What the fields this touches already call the thing; the name chosen
from them is `D1`_'s:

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
    makes a value expire. This document takes this name: the type is ``Cvt``,
    and the documentation calls it "the current value table (CVT)".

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

The table is a type of its own (`D2`_), ``Cvt`` (`D1`_), that holds a
``Store`` for its values and adds what a store lacks. The values are
kept once, in the store's storage, so nothing about storing a value is
written twice; the table's own fields are the record of each value. A
program that only packs and unpacks packets, as today, uses a ``Store``
and never meets the table.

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
       reference reads then is ``raw-of-unencoded``'s (`O5`_). Kept only
       for slots that some reference reads raw, or that a packet carries
       (packing needs it).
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
   * - last valid value
     - Only under ``withheld-across-packets:last-valid`` (`O3`_), and
       only for a slot whose parameter has a ``ValidityCondition``: the
       latest value that was ``Valid``, its raw value, time and
       sequence, in room made with the table.

Of these, value, raw value and the ``Initial`` state exist; origin,
time, validity and sequence are new, about 24 bytes a slot, all in
arrays sized when the table is made. As an estimate only, a mission of
10,000 slots adds about 240 kB. The last valid value, where it is kept,
doubles the room of the slots that keep it.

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
  it comes from, in order: a size in bytes the program states
  for that parameter when the mission is read (``Options::session_room``);
  else dynamic allocations. Without any of them, the mission is refused
  when it is read, naming every such parameter and the two ways
  (`D5`_). A value longer than its room is refused when it is
  recorded, as ``Store::set`` refuses one now, and never cut short.
- **Arrays with no largest size** have no slots and are kept whole, as
  now. A reference into one from outside its packet is refused when the
  mission is read unless the mission is read with dynamic allocations;
  with them, its whole value grows as it needs.
- **History** (`Instances and history`_): a ring per slot that needs
  one, of the depth the mission needs, made with the table.
- **Snapshots** for readers (`Thread safety`_) are copies of the
  table's entries and rings, made at setup; copying into one allocates
  nothing.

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

   a. the packet, where an entry before the condition holds the parameter
      (``instance-zero`` says which copy, and a negative instance counts back
      from it, as now); where that entry's own ``IncludeCondition`` left
      it out of this packet, ``left-out-read`` decides (`O7`_);
   b. a later entry of the same packet: `contradictory 79
      <xtce-issues.html#contradictory-79>`__'s ``forward-condition``,
      whose planned ``history`` reading is the table's entry;
   c. the table, where nothing in the container holds it: undefined
      168, settled by the Green Book.

   The table is only read here, under a read lock (`Thread safety`_).
   A packet whose decoding fails leaves it as it was.
2. **Judge validity and alarms** for the packet's values, with the
   packet's values first and the table's behind them (a ``Look`` over
   both). A ``ValidityCondition`` or an alarm that reads a parameter of
   another packet reads the table's entry, when the alarm is evaluated
   as ``alarm-reevaluation`` says (`incomplete 17
   <xtce-issues.html#incomplete-17>`__). Where one reads an output that
   an algorithm computes from this packet, ``derivation-order``
   decides (`O6`_): under ``after-derivation`` the processor runs the
   algorithms the packet triggers before this step, their outputs
   placed over the table with the packet's values and committed with
   them; under ``before-derivation`` this step reads the outputs the
   table holds from earlier packets, and the algorithms run in step 4.
   The codec alone runs no algorithms, so without the processor
   ``after-derivation`` is refused as needing it.
3. **Commit**: every slot the packet set is recorded at once, under the
   write lock, with the time the program gives, the origin "packet",
   the validity step 2 found, and one more in its sequence. Slots the
   packet didn't set (an entry left out by its ``IncludeCondition``, a
   parameter of another packet) keep their entries; that a left-out
   entry keeps its old value is what ``absent-initial:absent`` already
   says. A parameter the packet holds more than once is recorded as
   ``instance-zero`` says (`O1`_).
4. **Afterwards** -- algorithms triggered by the packet (all of them
   under ``before-derivation``, those not run in step 2 otherwise),
   alarms over time, verifiers -- is the processor's (#241); each output
   it records is a value like a packet's.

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
<tcs-xtce.html#where-the-element-description-settles-a-point>`__. A
program reprocessing archived packets, which COSMOS keeps out of its current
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
have no such option on either list; the user added
``no-value-yet-decode`` for them (`O2`_).

Whether an ``initialValue`` counts among the recorded values that a
negative instance reaches is ``initial-in-history``'s point (`O4`_).

Validity
--------

The entry keeps the outcome of the value's ``ValidityCondition`` beside
the value, so that a reader in a later packet can act on it as one in
the same packet does. Under ``validity-effect:mark-only`` and
``no-alarm`` that is all; under ``withhold`` and
``withhold-calibration``, a withheld value is absent to its readers "as
though the packet didn't hold it" (`undefined 119
<xtce-issues.html#undefined-119>`__); across packets that wording has
more than one meaning, which ``withheld-across-packets`` chooses among
(`O3`_).

A ``ValidityCondition`` judged for a value no packet brings (one set by
a command, or an ``initialValue``) is the suite's
``validity-without-packet`` point (Q472, Q480), tcs-xtce's `undefined
192 <xtce-issues.html#undefined-192>`__: the processor's to judge, the
table recording the outcome. Until the processor is built, the
document is refused by default, and ``validity-without-packet:never``
reads it, such values recorded unjudged.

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

How deep a ring may be is bounded when the mission is read, as the
user decided on 2026-12-28 (Q-342-2): ``Options::history_depth``, 1024
by default (``HISTORY_DEPTH``), so that a ring of the largest field the
codec lays out, 64 KiB, stays within 64 MiB, and a slip such as
``instance="-1000000"`` is refused, naming the option that raises the
bound, rather than made.

A negative instance read before that many values have come has no
value yet (`No value yet, and initial values`_); whether an
``initialValue`` is one of those values is ``initial-in-history``'s
(`O4`_). Inside a container,
a negative instance counts back from instance 0 within the packet, as
now; its planned history reading, an earlier packet's value, reads the
ring.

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

``Cvt`` is ``Send`` and ``Sync``, with no ``Rc``, ``Cell``,
``RefCell`` or raw pointer; a compile-time assertion keeps it so. It
holds its entries, rings and store behind one ``std::sync::RwLock`` of
its own (`D4`_), so a program shares it between threads as an
``Arc<Cvt>`` and needs no lock of its own; Yamcs's ``LastValueCache``
guards its values with a read-write lock in the same way (see `Terms in
use`_). Every method takes ``&self``; which lock each takes:

- **Readers take the read lock.** ``Cvt::read`` returns a guard,
  ``CvtRead``, holding the read lock until it is dropped; reading
  entries and earlier values, decoding a packet (``unpack_with`` and
  the other ``_with`` functions take a ``CvtRead``) and judging
  validity and alarms go through one. Any number of guards may be held
  at once, on any threads. One guard for a whole decode means every
  condition of the packet reads one state of the table, never a mix of
  two commits.
- **Writers take the write lock, for the write only.** ``commit``,
  ``set`` and ``restore`` take it and give it back before they return.
  Decoding a packet and committing it are two steps: the decode, under
  a read lock, does all the work of reading the packet into its
  ``Scratch``; the commit holds the write lock only while it copies
  the scratch's values and their records into the table. So a reader
  waits at most for one commit's copy, and a commit waits for the
  readers holding guards at that moment.
- **Snapshots stay, for one need.** A reader that wants a consistent
  view of many entries -- a display drawing a page -- and must not hold
  off commits while it works copies the table into a ``CvtSnapshot``
  made at setup (``snapshot_into``, under one read lock, allocating
  nothing), and reads the snapshot without locks. A reader of a few
  entries takes a guard instead.
- **Order between packets.** The lock keeps each commit whole; it does
  not order commits. Instance 0 is the last committed (`Across
  packets`_), so a program that wants results in the order its packets
  came decodes and commits each packet in turn on one thread, as #241's
  ``packet`` step does. Packets decoded at once on several threads all
  see the table as it was before any of them commits; that is correct
  only for packets whose conditions read nothing the others write,
  which the table doesn't check, and its documentation says so.
- **One thread, two locks.** A thread that holds a ``CvtRead`` and
  then commits waits for itself: ``std::sync::RwLock`` may panic or
  deadlock when the thread holding it locks it again (`Rust's
  documentation of RwLock <rust-rwlock_>`_), and Rust's borrow rules
  can't catch it, as both calls take ``&self``. A second guard taken
  while one is held can deadlock too, where a writer is waiting
  between them. The documentation of ``read`` and ``commit`` says to
  hold one guard at a time and to drop it before writing. A lock left
  poisoned by a panic while it was held is reported as
  ``CvtError::Poisoned``, never by a panic.

The cost, honestly: a program with one thread pays for a lock it
doesn't need. Each guard and each write takes and gives back an
uncontended lock, a few atomic operations -- on the order of tens of
nanoseconds, an estimate, not measured -- once or twice per packet, small
beside decoding it, but paid by every program, where a table without a
lock inside would have cost such a program nothing. The lock's room is
a few words. Which of a waiting reader and a waiting writer goes first
is the operating system's choice: Rust's documentation of ``RwLock``
promises no policy (`the same page <rust-rwlock_>`_), so the table's results don't depend on one. A
program that must never wait for a commit reads a snapshot.

C: every ``xtce_dyn_cvt`` function may be called from several threads
at once; each takes the lock it needs and gives it back before it
returns, so a C program holds no guard and can't wait for itself. A
read of several entries that must agree uses a snapshot. The C++
wrapper says the same, and Python's class, a bridge to the Rust type,
may be shared between Python threads.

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

A sketch, not final; names follow ``dynxtce``'s and `D1`_'s.

Rust::

    impl Mission {
        /// Makes a table with every entry and ring it will need, the
        /// room of session strings and binary values (see D5) given
        /// when the mission was read.
        pub fn cvt(&self) -> Result<Cvt, CvtError>;
        /// Decodes as unpack does, reading the table where the
        /// packet doesn't hold a parameter.
        pub fn unpack_with(&self, node: NodeId, bytes: &[u8],
            cvt: &impl CvtLook, scratch: &mut Scratch)
            -> Result<NodeId, RunError>;
        // and classify_with, pack_with, validity_with,
        // alarms_with and monitor_alarms_with, the same way
    }

    impl Cvt {
        pub fn read(&self) -> Result<CvtRead<'_>, CvtError>;
        pub fn commit(&self, scratch: &Scratch, t: Time)
            -> Result<(), CvtError>;
        pub fn set(&self, slot: SlotId, v: Datum<'_>, t: Time,
            by: Origin) -> Result<(), CvtError>;
        pub fn snapshot(&self) -> CvtSnapshot;  // at setup
        pub fn snapshot_into(&self, out: &mut CvtSnapshot)
            -> Result<(), CvtError>;
        pub fn save_into(&self, out: &mut [u8])
            -> Result<usize, CvtError>;
        pub fn restore(&self, bytes: &[u8]) -> Result<(), CvtError>;
    }

    /// Reading the table: a read guard, or a snapshot.
    pub trait CvtLook {
        fn entry(&self, slot: SlotId) -> Entry<'_>;
        fn earlier(&self, slot: SlotId, back: u32)
            -> Option<Entry<'_>>;
        fn store(&self) -> &Store;
    }
    // implemented by CvtRead<'_> and CvtSnapshot

``Entry`` gives the value as a ``Datum`` borrowed from the guard or
snapshot, the raw value as a ``RawValue``, and the state, origin, time,
validity and sequence. ``CvtError`` carries numbers and handles, never
text (``Foreign``, ``ReadOnly { slot }``, ``TooLong { slot, room }``,
``Digest``, ``Format { at }``, ``Poisoned``), and
``Mission::describe_into`` writes its message into the caller's buffer,
as for ``RunError``. ``unpack`` and the other existing functions keep
their signatures; given a packet whose conditions read the table, they
fail with ``RunError::Unsupported`` naming the ``_with`` function to
use, so no existing program's results change silently.

C, in ``libtcsxtce-parse``, declared in the one header ``tcsxtce.h``:
every fallible function returns an ``xtce_dyn_result`` by value, values
through out-parameters, messages through ``xtce_dyn_describe`` into the
caller's buffer; no errno, no "last error". Each function takes and
gives back the lock it needs (`Thread safety`_); an entry is copied
out, a string's or binary value's bytes into the caller's buffer::

    xtce_dyn_result xtce_dyn_cvt_new(const xtce_dyn_mission *m,
            xtce_dyn_cvt **out);
    xtce_dyn_result xtce_dyn_unpack_with(const xtce_dyn_mission *m,
            xtce_dyn_node n, const uint8_t *data, size_t len,
            const xtce_dyn_cvt *t, xtce_dyn_scratch *s,
            xtce_dyn_node *out);
    xtce_dyn_result xtce_dyn_cvt_commit(const xtce_dyn_cvt *t,
            const xtce_dyn_scratch *s, int64_t time);
    xtce_dyn_result xtce_dyn_cvt_entry(const xtce_dyn_cvt *t,
            xtce_dyn_slot slot, xtce_dyn_entry *out,
            uint8_t *buf, size_t buf_len);
    void xtce_dyn_cvt_free(xtce_dyn_cvt *t);

C++ wraps it as ``tcsxtce::Cvt``, each fallible call returning
``std::expected`` and never throwing. Python gets
``tcsxtce_parse.dynxtce.Cvt`` from the existing extension, a
bridge to the Rust type, raising the package's existing exceptions as
its other classes do (Python is not embedded).

Refusals it lifts
=================

.. list-table::
   :header-rows: 1
   :widths: 24 76

   * - Issue
     - What changes
   * - undefined 168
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
   * - contradictory 28
     - ``instance-zero`` reaches the table too: which copies of a
       parameter one packet holds more than once the commit records
       (`O1`_).
   * - undefined 129
     - The readings other than ``reject`` of ``no-value-yet-alarm`` and
       ``no-value-yet-criterion`` can be built for values across
       packets; the suite's ``no-value-yet-context`` and
       ``no-value-yet-validity`` join tcs-xtce's list, and so does the
       new ``no-value-yet-decode`` (`O2`_). ``-input``,
       ``-constraint``, ``-significance`` and ``-time`` still wait for
       the processor, which evaluates those contexts.
   * - undefined 90
     - The planned history reading of a negative ``instance`` reads the
       rings.
   * - undefined 37
     - ``absent-initial``'s planned ``last-value`` reading reads the
       entry; the new ``left-out-read``'s ``last-value`` reading is
       built (`O7`_).
   * - known faults
     - 13 (alarm context, validity or criterion from another
       container); 16's ``seq-context-calibrator-other-packet``; and the
       2026-12-25 fault in which an ``IncludeCondition`` on a local
       parameter with no encoding is refused (suite
       ``named-raw-no-encoding``).

The three new points the user decided on 2026-12-26,
``withheld-across-packets``, ``initial-in-history`` and
``raw-of-unencoded`` (`O3`_-`O5`_), and ``derivation-order`` (`O6`_),
come with the table, each refusing by default.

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
   ``Cvt`` and calls the codec's ``_with`` functions. Its
   decision 2 stands for everything else.
2. **Phase 1.** "The values with history" leaves phase 1 for a phase
   before it, this table, which also lifts undefined 168 in the codec
   alone; the processor's phase 1 builds on it.
3. **Time.** ``Time`` (decision 6) moves to ``tcsxtce-parse`` with
   the table.
4. **The step's order.** #241 commits a packet's values, runs its
   algorithms, then checks alarms, a fixed order. It must instead
   follow ``derivation-order`` (`O6`_), the order being the user's
   choice: by default (``reject``) it refuses an alarm or
   ``ValidityCondition`` of a packet's parameter that reads an output
   an algorithm computes from that packet; under ``after-derivation``
   it runs the packet's algorithms first, their outputs placed over the
   table with the packet's values, then judges, then commits all of
   them; under ``before-derivation`` it judges with the outputs the
   table holds from earlier packets, commits, then runs the algorithms,
   as Yamcs does. Either way validity and alarms are judged before the
   commit, with the packet over the table (`Within one packet`_), which
   gives the same values for the packet's own parameters as #241's
   commit-first order.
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

Design decisions
================

Design choices, not points of XTCE. The user decided all nine on
2026-12-26; each gives the choice, then the options it was taken from.

.. _D1:

D1. **The name.** Decided 2026-12-26: ``Cvt`` (option 3). The
    documentation calls it "the current value table (CVT)", naming
    beside it the Green Book's "conceptual value table" and COSMOS's
    "current value table" (`Terms in use`_), so that a reader outside
    ground systems learns what the three letters stand for. The options
    were (1) ``ValueTable``; (2) ``CurrentValues``; (3) ``Cvt``; (4)
    ``LastValues``, after Yamcs. The types around it take the name too:
    ``CvtError``, ``CvtRead``, ``CvtSnapshot``, and
    ``xtce_dyn_cvt`` in C.

.. _D2:

D2. **Its own type or more of Store.** Decided 2026-12-26: (1), a
    ``Cvt`` holding a ``Store`` and adding the record of each value: a
    store made to pack one command carries none of it, and no storage
    code is written twice. The other options were (2) the record added
    to ``Store`` itself, every store keeping time and history, and (3) a
    table with storage of its own.

.. _D3:

D3. **The codec's functions.** Decided 2026-12-26: (1), new ``_with``
    functions taking the table, the existing ones unchanged and refusing
    what needs it. The other option was (2) a table argument, optional,
    added to the existing functions, which breaks every caller.

.. _D4:

D4. **Sharing between threads.** Decided 2026-12-26: (2), a
    ``RwLock`` inside the table, which `Thread safety`_ describes with
    its cost. The other options were (1) no lock inside, the program
    wrapping the table in a ``RwLock`` of its own, which costs a
    program with one thread nothing but leaves every program with
    threads to lock correctly by itself; and (3) a lock-free double
    buffer, which needs ``unsafe`` code, of which the run-time codec has
    none, or an allocation per swap.

.. _D5:

D5. **Room for session strings and binary values.** Decided 2026-12-26,
    as recommended: from ``SizeRangeInCharacters`` under
    ``size-range:characters``, else a size the program states, else
    dynamic allocations, else refused, the refusal naming all three.
    Since 2026-12-31 the first is gone: a ``SizeRangeInCharacters``
    restricts a string's character set, not its length (contradictory
    8), and the refusal names the other two.
    The alternative, room for the longest literal the document gives the
    parameter, would let a later set fail at run time. Where the stated
    size lives was decided on 2026-12-28 (Q-D5-room, option 2), and is
    built: in the read-time ``Options::session_room``, by the
    parameter's path, in bytes (of UTF-8 for a string), not in a
    ``CvtLimits`` given when the table is made. The scratch stores,
    which are made when the mission is read, need the room too, and so
    a size given only to the table would have left them to allocate as
    a value arrived. Every unbounded session variable without a room is
    refused when the mission is read, whether or not anything reads or
    sets it, as the table gives it an entry either way; a room for a
    path that names no parameter, or for one that takes its room from
    elsewhere, is refused too. ``CvtLimits``, left with nothing to say,
    is gone, and ``Mission::cvt`` and ``Mission::cvt_restored`` take no
    limits.

.. _D6:

D6. **Archived data.** Decided 2026-12-26: (1), no flag; a program
    reprocessing archived packets makes a second table. The other option
    was (2) a "stored" flag on ``commit`` that leaves the table as it
    was, as COSMOS's packet flag does; under it a stored packet's
    conditions would read live values, mixing two timelines.

.. _D7:

D7. **Time.** Decided 2026-12-26, as recommended: #241's ``Time``,
    moved into ``tcsxtce-parse``, one per commit; ``i64`` or ``i128``
    settled when it is built.

.. _D8:

D8. **Persistence.** Decided 2026-12-26: (1), save and restore as
    `Persistence`_ describes, bound to the mission's digest, built in a
    phase after the table. On 2026-12-28 the user decided (Q-343-2) that
    a save is bound to the ``--resolve-open`` readings the mission was
    read with as well: the save's header names each point's reading,
    and whether a ``tcsxtce-<major>`` pin chose it, and a restore under
    any other reading is refused (``CvtError::Readings``), as a reading
    can change what a saved value means. Format version 2 carries them. The other options were (2) the same, built
    with the table, and (3) none, the documentation saying tcs-xtce
    keeps nothing across a restart. Keying saved entries by name, so
    that a save survives an edited document, is possible later; it
    needs rules for a parameter whose type changed, which are new design
    points.

.. _D9:

D9. **Generated codecs.** Decided 2026-12-26: (1), they keep refusing a
    condition that reads the table, until #241's decision 8 (option 2, a
    processor fed the packet's bytes) gives them one. The other option
    was (2) a table in each generated runtime (Rust, C, Python), a
    second implementation of the table in each language. Narrowed
    2027-01-01 (Q-dp-10, Q-dp-13): the generated codecs keep the values
    that a condition reading a value its packet left out and a
    calibrator reading its previous value need, in a fixed table of
    their own (`Values the generated codecs keep, and the following
    packet`_); every other read of the table stays refused.

Points decided
==============

Points where XTCE's documents leave the table's behaviour undefined,
incomplete, ambiguous or contradictory (UAC issues). Two words are used
here as tcs-xtce's manual uses them:

- A **point** is one place where XTCE leaves the behaviour open,
  handled under one name that ``--resolve-open`` takes, such as
  ``instance-zero``. One issue in ``xtce-issues`` may have several
  points, one per context it reaches.
- A **reading** is one way of handling a point, chosen as
  ``--resolve-open <point>:<reading>``, such as
  ``instance-zero:last``. Each point's default reading is the most
  restrictive one, ``reject``: it refuses a document that relies on
  the point, naming the option that relaxes it.

The user decided all seven on 2026-12-26. Each below gives the point,
its readings with the default first, and its sources. The issue each
new point belongs to was decided on 2026-12-28 (Q-340-1): O3 a point
of undefined 119, O4 one of undefined 37, O5 the new incomplete 35,
and O6 the new undefined 185. What Yamcs does is from
the sources of Yamcs 5.14.2 (tag ``yamcs-5.14.2``, `References`_),
named by file and method, in this document's words; it is given as
another implementation's behaviour, which tcs-xtce follows only where a
reading the user chose agrees with it.

.. _O1:

O1. **A parameter one packet holds more than once.** No new point:
    ``instance-zero`` (`contradictory 28
    <xtce-issues.html#contradictory-28>`__), which today settles which
    copy a reference inside the packet reads, extends to which copies
    the commit records. The XTCE 1.3 schema's annotation of
    ``ParameterInstanceRefType`` (line 1035) makes instance 0 a
    container's first value; the Green Book makes it the value
    decommutated last (660.1-G-2, 3.4.4, p. 3-18). Readings:

    - ``reject`` (default): refuse such a packet's commit where a
      reference reaches the table for that parameter.
    - ``last``: every copy is recorded, in the packet's order, so the
      last is instance 0 and the earlier copies are its history, as the
      Green Book reads instance 0. Yamcs does the same:
      ``LastValueCache.addAll`` adds a packet's values one by one, in
      order, under one write lock, so a parameter with a history buffer
      gets each copy and one without keeps the last.
    - ``first-in-packet``: only the first copy is recorded, as the
      schema's annotation has it.

    Today a second copy has no slot and is kept whole, so the store
    holds the first.

.. _O2:

O2. **A decode-time condition reading a parameter with no value yet.**
    A new context of `undefined 129 <xtce-issues.html#undefined-129>`__,
    ``no-value-yet-decode``: an ``IncludeCondition``,
    ``RestrictionCriteria``, a calibrator's ``ContextMatch`` or a
    ``DiscreteLookup``'s criteria reads a table entry that is ``Unset``.
    None of undefined 129's other contexts covers these. Readings:

    - ``reject`` (default): refuse a document where such a condition
      can read a parameter with no ``initialValue`` from the table.
    - ``false``: the comparison doesn't hold: the entry is left out, the
      derived container doesn't match, the next context or the default
      calibrator applies, the lookup takes its next entry. This is
      Yamcs's reading for an ``IncludeCondition``:
      ``MatchCriteriaEvaluatorFactory.resolveParameter`` finds no value
      where neither the packet nor the last-value cache holds the
      parameter, ``AbstractComparisonEvaluator.evaluate`` then gives
      neither true nor false but undefined, and
      ``SequenceContainerProcessor.extract`` leaves out an entry whose
      condition is anything but true.
    - ``true``: the comparison holds.
    - ``packet-error``: decoding the packet fails, naming the
      parameter.

    A ``wait`` reading doesn't fit: decoding can't wait for a later
    packet.

.. _O3:

O3. **A withheld value across packets.** New point
    ``withheld-across-packets``. Under ``validity-effect``'s withhold
    readings (`undefined 119 <xtce-issues.html#undefined-119>`__), a
    value whose ``ValidityCondition`` doesn't hold is absent to its
    readers "as though the packet didn't hold it". A reader in another
    packet reads the table, and that wording doesn't say what it finds
    there. Readings:

    - ``reject`` (default): refuse a withhold reading where a reference
      from another packet reads such a parameter.
    - ``no-value``: the entry reads as having no value, and the
      reader's context's ``no-value-yet-*`` point decides what that
      gives.
    - ``last-valid``: the reader gets the latest value that was valid.
      The table keeps it beside the latest value, a second value per
      slot of a parameter with a ``ValidityCondition``, sized at setup
      (`An entry`_).

    Yamcs gives no reading to follow: ``XtceStaxReader``'s
    ``readParameterProperties`` reads a ``ValidityCondition`` and
    discards it, and nothing in its processing judges one.

.. _O4:

O4. **An initialValue in the history.** New point
    ``initial-in-history``. Before any value comes, instance 0 is the
    ``initialValue`` (660.1-G-2, 4.3.3.4, p. 4-125: it is the value the
    parameter starts with). Once one comes, nothing says whether
    instance -1 is the ``initialValue`` or has no value. Readings:

    - ``reject`` (default): refuse a negative instance from the table
      on a parameter with an ``initialValue``.
    - ``counts``: the ``initialValue`` is the first recorded value. This
      is Yamcs's reading: ``ProcessorData``'s constructor puts each
      parameter's initial value (its own, else its type's) into the
      last-value cache, and ``LastValueCache.enableBuffering`` keeps a
      value already held as the first value of the history it starts.
    - ``not-counted``: only values recorded after setup count; until
      one has, a negative instance has no value yet.

.. _O5:

O5. **The raw value of a value no packet gave.** New point
    ``raw-of-unencoded``. A reference with ``useCalibratedValue`` false
    reads the raw value (schema line 1040; 660.1-G-2, 3.4.4, p. 3-18); a
    value set by the program, an algorithm, a ``ParameterToSet`` or an
    ``initialValue`` has none until it is encoded
    (``RawValue::NotYetEncoded``). For a type with no encoding the
    suite's ``raw-no-encoding`` already decides; this is a type with
    one. Readings:

    - ``reject`` (default): refuse such a reference where a value
      without a raw value can reach it.
    - ``encode``: work out the raw value as packing would, through the
      type's calibrator and encoding, refusing the value where that
      isn't exact.
    - ``no-value``: read it as no value yet, which the context's
      ``no-value-yet-*`` point decides. This is how Yamcs comes out:
      ``MatchCriteriaEvaluatorFactory.resolveParameter`` takes the raw
      value for such a reference, and where there is none the
      comparison is undefined (``AbstractComparisonEvaluator.evaluate``).

.. _O6:

O6. **A packet's alarms and validity, and outputs derived from it.**
    New point ``derivation-order``. An alarm or ``ValidityCondition`` of
    a packet's parameter reads a parameter that an algorithm computes
    from that packet; XTCE doesn't say whether it reads the output
    computed from this packet or the one before. Readings:

    - ``reject`` (default): refuse such an alarm or condition.
    - ``after-derivation``: the packet's algorithms run first, their
      outputs placed over the table with the packet's values, and the
      alarms and validity are judged after (`Within one packet`_).
    - ``before-derivation``: the alarms and validity are judged first,
      with the outputs the table holds from earlier packets, and the
      algorithms run after the commit. This is Yamcs's order:
      ``ParameterProcessorManager.process`` checks the alarms of the
      packet's values before it hands them to the parameter processors,
      the algorithms among them, and adds everything to the last-value
      cache at the end.

    #241's processor follows the chosen reading (`Fit with the
    processor design`_, item 4). The point is related to, but not the
    same as, #241's U3-U5.

.. _O7:

O7. **A parameter of the container that this packet left out.** A new
    option of `undefined 37 <xtce-issues.html#undefined-37>`__,
    ``left-out-read``. A condition names a parameter that an entry
    before it holds, but that entry's ``IncludeCondition`` left it out
    of this packet. 3.4.4 makes the container take precedence where it
    holds the parameter (660.1-G-2, p. 3-18), which this time it
    doesn't. Readings:

    - ``reject`` (default): refuse a document where a condition can
      read such a parameter. This is a change: today tcs-xtce reads the
      value as absent without a word, so documents accepted now will be
      refused. The change log entry that brings the option must name
      the reading ``left-out-read:absent``, given to ``--resolve-open``,
      as the way to keep the old behaviour. Since ``absent`` was the
      default before 1.0, ``all:tcsxtce-0`` and
      ``left-out-read:tcsxtce-0`` give it too, as the manual's version
      pins do for every issue whose default changed.
    - ``absent``: the packet's value is absent, today's behaviour.
    - ``last-value``: the table's entry, the value from the last packet
      that held it. This is Yamcs's reading:
      ``MatchCriteriaEvaluatorFactory.resolveParameter`` looks for the
      parameter first among the values of the packet being processed,
      then in the last-value cache. It needs the table, so it is
      refused as not yet implemented until the table is built.

    ``absent-initial``'s planned ``last-value`` reading, for a
    parameter with an ``initialValue``, is the same idea for the value
    the packet itself gives such a parameter.

Values the generated codecs keep, and the following packet
==========================================================

Written 2027-01-02 for the user's decisions of 2027-01-01 (Q-dp-10,
Q-dp-12, Q-dp-13 and Q-dp-22), which narrow `D9`_: the generated
codecs still refuse a condition that reads the table because the packet
doesn't carry a parameter (undefined 168), but they keep the few values
that three settled or decided readings need, and read the packet that
follows. This section is the implementation design; it decides no
reading of XTCE.

What needs a kept value
-----------------------

- **A condition reading a value its packet left out.** A condition
  names a parameter that an entry before it holds, and that entry's
  ``IncludeCondition`` left it out of this packet: the condition reads
  the value from the last packet that held it, with no option
  (undefined 37; the ``left-out-read`` point is settled and gone).
- **A calibrator reading its parameter's previous calibrated value.**
  Under ``--resolve-open calibrated-self:previous-value`` a
  ``MathOperationCalibrator``'s ``ThisParameterOperand``, or its
  ``ParameterInstanceRefOperand`` naming the calibrated value of the
  parameter it calibrates, reads the value the table holds for that
  parameter before the instance being decoded is recorded: the value
  calibrated for the previous instance, not instance -1 of the ring.
  The first instance reads the parameter's ``initialValue``, its own
  before its type's, with no option; with none, the new point
  ``no-value-yet-calibrator`` refuses the document (``reject``, the
  default) or fails the packet with ``NoValueYet``
  (``packet-error``), as ``no-value-yet-decode:packet-error`` does
  (ambiguous 23, undefined 129).
- **A ``NextContainer``.** Under ``--resolve-open
  next-container:immediate`` a packet is the container only if the
  packet immediately after it in the stream is the named container
  (contradictory 18). This needs the next packet, not a kept value.

Both kinds of kept value are the table's instance 0, read the way the
run-time codec reads a ``TableRead``: the compiler makes each such
reference a ``Local`` whose ``table`` is set, the same record the
run-time codec binds to its slot, so the rules of ``table_ref``
(``raw-of-unencoded``, ``withheld-across-packets``, the no-value-yet
readings) are written once and hold for every codec.

The table in the generated codecs
---------------------------------

One table per mission, a type the generator writes, with a field for
each parameter that a kept read names, and nothing else: no rings, no
lock, no origin, time or sequence. It follows the run-time ``Cvt``'s
design and names where they apply:

- **Its slots are fixed when the code is generated.** The compiler
  lists them in the model (``Mission::kept``, one ``Kept`` per
  parameter, sorted by the parameter's qualified name), and each
  generator writes one field per entry, the parameter's value type, as
  ``AlarmMonitor`` is written from ``Mission::monitored``. Generated
  code reaches a slot by its field, fixed at generation, as the
  run-time codec reaches its slots by index; nothing is looked up by
  name and nothing allocates once the table is made. A string or
  binary slot has the room its encoding gives, as a packet's field
  does; a kept value with no largest size is refused when the mission
  is read, naming it.
- **Its state is "no value yet" or a value.** A slot starts with its
  parameter's ``initialValue`` (its own before its type's), as the
  run-time ``Store`` does, and otherwise empty, the run-time's
  ``Unset``: ``None`` in Rust and Python, a ``has_`` flag beside the
  value in C, as the generated packets mark a value left out.
- **Decoding reads, committing writes, as in the run-time codec.** A
  packet whose decoding or encoding reads a kept value, itself or a
  container derived from it that dispatching may reach, gets functions
  of the same names ending in ``_with``, which take the table to read;
  the functions without it fail with ``NeedsTable``, naming the
  ``_with`` function, as the run-time ``unpack`` fails naming
  ``unpack_with``, so no result changes silently. A packet that holds a
  kept parameter gets ``commit``, which records its values into the
  table once decoding has succeeded, as ``Cvt::commit`` records a
  scratch: a slot the packet left out keeps its value. The table isn't
  changed while a packet is decoded, so every read of one packet sees
  one state of it, and a packet that fails to decode changes nothing.
- **What isn't built.** A raw value kept beside the value
  (``useCalibratedValue`` false), a value a ``ValidityCondition`` may
  withhold across packets, a member or element of a parameter, and a
  parameter one packet holds more than once are refused when the
  mission is read for the generated codecs, as not yet supported,
  naming the run-time codec, which reads them. A calibrator's previous
  value of a parameter a packet holds more than once is refused in
  every codec: which copy is the previous instance, and which the
  table keeps, then depend on ``instance-zero``, and building that
  isn't needed yet.
- **Thread safety.** The Rust table is a plain struct of owned values,
  ``Send`` and ``Sync``, asserted like every generated type; decoding
  takes ``&Cvt`` and committing ``&mut Cvt``, so Rust's borrow rules
  keep a commit apart from every read, and a program that shares one
  between threads puts it in a ``Mutex`` or ``RwLock`` of its choice.
  In C, any number of threads may decode with one ``const`` table at
  once; ``commit`` needs the table to itself, which the caller
  arranges, as the header says. Python's is an ordinary object.
- **Errors.** Decoding returns errors as values, as every generated
  function does: ``NoValueYet`` and ``NeedsTable`` are new kinds of the
  runtimes' existing packet error (``PacketError`` in Rust, an
  ``XTCE_PK_`` code with the error struct in C, whose C++ use throws
  nothing, and the package's existing exception in Python).

The following packet
--------------------

``NextContainer`` is kept as the container's own requirement (``Node``'s
``next``), checked after its ``RestrictionCriteria``'s comparisons, so
a packet whose other criteria fail never needs the next one. The named
container is matched when the next packet decodes as it, by name, as
decoding a container by name checks its own criteria and its bases'.
Where decoding the named container itself needs a following packet or
the table, the document is refused as not yet supported: one packet of
lookahead can't check it.

- **One packet of lookahead.** This is the usual way to decide on one
  item from the one after it: a predictive parser decides each step
  from one symbol of lookahead (Aho, Lam, Sethi and Ullman, *Compilers:
  Principles, Techniques, and Tools*, 2nd ed., Addison-Wesley, 2006,
  section 4.4, "Top-Down Parsing"; ISBN 978-0-321-48681-3; no link).
- **Decoding one packet.** The run-time codec's ``unpack_followed`` and
  ``classify_followed``, and the generated ``decode_followed`` (and
  ``decode_with_followed`` where the table is needed too), take the
  following packet as an optional argument: the bytes of the packet
  that follows, or none where the stream has ended. The functions
  without it fail with ``NoFollowing``, naming the function that takes
  it, when decoding reaches a ``NextContainer``.
- **Streams.** A lookahead holder, one in each runtime, keeps the
  latest frame in a buffer sized when it is made (the largest packet
  the mission's root container can be) and hands the caller each frame
  with the one after it; at the end of the stream the last frame is
  handed over with none after it, where the ``NextContainer`` doesn't
  hold and the packet is its base. It copies into its buffer and
  allocates nothing after it is made.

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
- **Each point decided**: a test per reading of `O1`_-`O7`_, each
  where its readings differ, and its ``reject``; for ``left-out-read``,
  a test that a document accepted today is refused by default and
  accepted under ``left-out-read:absent``.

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
  ``Mission::cvt``, as the run-time codec's check does, with and without
  dynamic allocations.
- **Threads**: ``Send`` and ``Sync`` asserted at compile time; readers
  on several threads holding ``CvtRead`` guards while one thread
  commits, every guard seeing one whole commit or none, the results
  those of the commits' order; a poisoned lock reported as
  ``CvtError::Poisoned``; the C functions called from several threads
  at once.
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

1. The table: entries, room, its lock, commit, set, entry reading,
   ``Time``; decoding, packing, validity and alarms reading it;
   undefined 168's refusals lifted; the bridges. About 1.5 weeks.
2. The readings: ``no-value-yet-context``, ``-validity`` and
   ``-decode``, ``forward-condition:history``,
   ``alarm-reevaluation:own-update`` across packets, and the points
   decided that don't need history: ``instance-zero`` at the commit,
   ``withheld-across-packets``, ``raw-of-unencoded``,
   ``derivation-order`` and ``left-out-read``. About 1 week.
   ``left-out-read``'s ``reject`` and ``absent`` don't need the table
   and could come before phase 1, its ``last-value`` refused as not yet
   implemented until then.
3. History rings, the history reading of a negative ``instance`` and
   ``initial-in-history``. About 3 days.
4. Snapshots and persistence (`D8`_). About 3 days.

About 3 weeks in all, a guess; phases 3 and 4 can run beside 2.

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
- Space Applications Services, Yamcs 5.14.2, source code, tag
  ``yamcs-5.14.2``: `the tag's tree <yamcs-tag_>`_ (checked
  2026-12-26). The files cited, under
  ``yamcs-core/src/main/java/org/yamcs/``: ``parameter/``
  ``LastValueCache.java`` (``addAll``, ``enableBuffering``),
  ``parameter/ParameterProcessorManager.java`` (``process``),
  ``mdb/ProcessorData.java`` (its constructor),
  ``mdb/MatchCriteriaEvaluatorFactory.java`` (``resolveParameter``,
  ``AbstractComparisonEvaluator.evaluate``) and
  ``mdb/SequenceContainerProcessor.java`` (``extract``); and
  ``yamcs-xtce/src/main/java/org/yamcs/xtce/xml/XtceStaxReader.java``
  (``readParameterProperties``).
- The Rust Project Developers, *Struct RwLock*, the Rust standard
  library's documentation, ``std::sync``: `the struct's page
  <rust-rwlock_>`_ (checked 2026-12-26).
- tcs-xtce pull request #241, ``docs/processor-design.rst``, the
  processor design, open for review, and #310, undefined 168, merged
  on 2026-12-26. https://github.com/vomlehn/tcs-xtce/pull/241 and
  https://github.com/vomlehn/tcs-xtce/pull/310.

.. _yamcs-cache: https://docs.yamcs.org/yamcs-server-manual/
   services/instance/parameter-retrieval/
.. _yamcs-lvc: https://docs.yamcs.org/javadoc/yamcs/latest/
   org/yamcs/parameter/LastValueCache.html
.. _yamcs-tag: https://github.com/yamcs/yamcs/tree/yamcs-5.14.2
.. _rust-rwlock: https://doc.rust-lang.org/std/sync/struct.RwLock.html

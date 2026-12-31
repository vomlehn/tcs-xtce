======================================================
tcs-xtce Design: Machinery for XTCE-defined Actions
======================================================

Status: a design under review, 2026-12-18, brought up to date with the
main branch on 2026-12-30 (main at 8436a521). The processor itself is
not built. Parts it builds on have been built since, each said where it
is used below: the current value table (`the current value table design
<cvt-design.html>`__, decided 2026-12-26 and partly built since
2026-12-27), which takes over this design's *Values* and its ``Time``;
the one alarm state shared by every runtime (`Code to merge first`_);
durations in place of ``xs:duration`` text (#249); a fixed frame
stream's sync state (#247); and a failure channel for the program's own
functions (#353, #363). The architecture (decisions 1-10) was decided by
the user on 2026-12-18, each as recommended; the alternatives stay below
as the record of why. Of the UAC points, U1-U6, U23-U27 and U43-U45 were
decided on 2026-12-18, and U7, U9, U13, U21, U32, U33 and U52-U61 on
2026-12-19 (which also superseded parts of U1, U2, U4 and U5); the rest
(decisions 11 and 12) are still open: each gives its readings and a
recommendation, and waits for the user. The user asked for it on
2026-12-18: "tcs-xtce needs to have all the additional machinery
required to support XTCE-defined actions. This will need to be designed,
documented, implemented, and tested." This document is the design step.

The request reverses part of the manual's "Not planned" list (`the
manual, Not a codec's work <tcs-xtce.html#not-planned>`__): algorithms
across packets and on a timer, values from other packets, change alarms
over a span of seconds, the commanding system's verifiers, constraints,
interlocks, significance, parameters to set and alarm suspension. Each
of those is something XTCE defines as happening over time, which a
codec, given one packet at a time, can't do.

.. contents:: Contents
   :depth: 2
   :local:

Decisions
=========

Each decision is laid out in full under `Architecture`_ and the later
sections; this is the summary. The UAC points (where XTCE is undefined,
incomplete, ambiguous or contradictory) are listed separately, in
batches, under `UAC points`_.

Batch 1: the architecture (decided)
-----------------------------------

1. **Engine or evaluators** (`(a) What drives the work`_). (1) A sans-I/O
   engine that holds all state over time and is fed packets, commands
   and the time; (2) only more evaluators on the run-time codec's
   data-only API, the application running the state machines; (3) the
   evaluators first, as public functions, and the engine built from
   them. **Decided 2026-12-18: 3**, layered; decision B1 of 2026-12-12
   (the application drives, tcs-xtce evaluates) still holds.
2. **Where it lives** (`(b) Which crate`_). (1) A new operational crate,
   ``tcsxtce-processor``, with C/C++ and Python bridges; (2) a module of
   ``tcsxtce-parse`` beside ``dynxtce``, behind the ``behaviour``
   feature. **Decided 2026-12-18: 1**, a new crate
   ``tcsxtce-processor``, once `Code to merge first`_ has moved what
   both need out of ``dynxtce``'s private modules. It is part of
   tcs-xtce's run-time support. The values and their history are not
   in it: they are the current value table, ``Cvt``, in
   ``tcsxtce-parse`` beside ``Store``, since the codec reads them while
   decoding (the CVT design's "Where it lives", decided 2026-12-26);
   the processor owns a ``Cvt``.
3. **Its bridges** (`Bridges`_). C: (1) its functions in
   ``libtcsxtce-parse``, or (2) a library of its own; either way
   declared in the one header, ``tcsxtce.h``. Python: (1) a module of the
   ``tcsxtce_parse`` package, or (2) a package of its own. **Decided
   2026-12-18: C 2**, a library of its own declared in ``tcsxtce.h``;
   **Python 1**, a module of ``tcsxtce_parse``.
4. **Allocation** (`(c) Sizing everything at load`_). Everything sized
   when the processor is made, nothing allocated after, with limits the
   program states (commands in flight, history by rate). **Decided
   2026-12-18: yes**, with the limits of `Limits`_.
5. **How a ``spanOfInterestInSeconds`` history is bounded**
   (`Limits`_): (1) from ``DefaultRateInStream``'s maximum, refusing a
   parameter without one; (2) from a limit the program gives; (3) both,
   the rate first; (4) growing, only under the mission's dynamic
   allocations. **Decided 2026-12-18: 3**, the rate first, then the
   program's limit; 4 as before for programs that asked for dynamic
   allocations.

Batch 2: time, generated code, naming and order (decided)
---------------------------------------------------------

6. **The clock's type** (`Time`_): (1) seconds as an ``f64``, as
   ``monitor_alarms`` takes today; (2) integer nanoseconds (``i64``,
   or ``i128``) from an epoch the program names. **Decided 2026-12-18:
   2**, integer nanoseconds, with ``monitor_alarms`` given a variant
   taking it. Built with the current value table (its D7): ``Time`` is
   an ``i64`` in ``tcsxtce-parse`` (``dynxtce::cvt``), shared by the
   table and the processor; ``monitor_alarms`` still takes ``f64``
   seconds.
7. **How events come out** (`The Rust interface`_): (1) a callback per
   call, as ``alarms`` and ``derived`` do today; (2) a fixed-size queue
   drained with ``next_event``, as h11 does. **Decided 2026-12-18: 1**,
   callbacks.
8. **Generated code** (`(d) Generated code`_): (1) none: only the
   run-time codec's programs get the processor; (2) programs with
   generated codecs feed it the packet's bytes; (3) generate a processor
   per mission. **Decided 2026-12-18: 2 now**, fed the packet's bytes;
   3 only if a flight program needs it.
9. **The name** (`Terms in use`_): ``processor``, as Yamcs names the
   same thing, or another (``engine``, ``monitor``). **Decided
   2026-12-18: processor.**
10. **The order of the phases** (`Phases`_), and whether the manual's
    "Not planned" items move to "Not implemented", each naming its
    phase, now. **Decided 2026-12-18:** the phases in the order given;
    the "Not planned" items move to "Not implemented" now, in a change
    of their own, ahead of the first phase (recommended was with the
    first phase's pull request). Not yet done: on the main branch the
    manual's "Not planned" list still has "Not a codec's work"
    (2026-12-30).

Batch 3: the UAC points (30 decided, the rest open)
---------------------------------------------------

11. **The 61 new UAC points** of `UAC points`_, in ten batches, each
    with readings, sources and a recommendation. Batch U-1 (U1-U6) was
    decided on 2026-12-18 as recommended, and U23-U27 and U43-U45 the
    same day with the review session's batches 4 and 5; U7, U9, U13,
    U21, U32, U33 and U52-U61 on 2026-12-19, superseding parts of U1,
    U2, U4 and U5; the rest are open.
12. **Listed issues that now need a reading.** Five issues the manual
    settles today by reporting data without acting on it (contradictory
    64, 65 and 68: "no reading needed"; 63 and 67: reported as given,
    their meaning the application's) need a reading that acts once
    tcs-xtce does; `Issues already listed`_ names each.

What it is for
==============

tcs-xtce decodes and encodes packets. An XTCE document says more than
how packets are laid out: it says what is done with values over time.
An algorithm runs when a parameter is updated or a timer fires; a
command is checked against the telemetry that follows it, stage by
stage, each in a window of time; a command may be held until a
condition clears, or until an earlier command reaches a stage; a
parameter may be set, or its alarms suspended, once a command reaches a
stage. A program given XTCE -- a ground system, a test tool such as
expectb, the conformance suite's adapter -- today has to build all of
that itself, from the data the run-time codec reports (decision B1 of
2026-12-12: the application drives, tcs-xtce evaluates).

That has two costs. Every such program writes the same machinery again,
and the machinery is where XTCE's UAC points bite: a program that reads
one of them its own way departs from tcs-xtce's ``--resolve-open``
readings without saying so. And the conformance suite can't test
tcs-xtce's behaviour over time at all: an adapter that holds the
meaning of XTCE tests the adapter (see `Testing`_).

Terms in use
============

What the fields this touches already call these things, before names
are chosen:

Processor
    Yamcs calls the part that does this a *processor*: it takes packets
    in, keeps parameter values, runs algorithms, checks alarms and
    verifies commands. The word is the plain one for the job, but a
    reader from computing may hear a CPU; the document says "the
    processor" only for this component.

Sans-I/O
    A protocol implementation that does no input or output of its own:
    the program hands it the bytes that arrived and the current time, and
    asks it what to send and when it next needs to be called. h11 (HTTP
    in Python) and quinn-proto (QUIC in Rust) are the best-known; the
    term comes from the Python community's "sans-I/O" protocol
    libraries.

Virtual clock
    In discrete-event simulation, a clock that jumps from one event's
    time to the next instead of following the wall clock: the tests and
    the conformance suite's timelines run on one.

Command verification
    Yamcs's term for checking a command's stages against telemetry; ESA's
    PUS calls the reports a spacecraft sends about a command's stages
    *request verification* (service 1). XTCE's verifier stages
    (``TransferredToRange`` to ``Complete`` and ``Failed``) are the
    ground's checks, not those reports, though a verifier may read
    them.

Release
    XTCE's word, in ``timeWindowIsRelativeTo="commandRelease"`` and
    ``verifierToTriggerOn="release"``, for the moment a command leaves
    the ground system; see `U22`_.

Topological order
    The order of a directed acyclic graph's nodes in which each comes
    after everything it depends on; Kahn's algorithm finds it and finds
    a loop when there is one. The order in which algorithms that feed
    each other run.

Requirements
============

The behaviours, by the groups of the conformance suite's plan for
dynamic behaviour (A to H; "Rn" numbers them here). "XTCE 1.3" is the
specification (OMG formal/26-06-09), "the schema" its ``xtce-1.3.xsd``
by line, and "the Green Book" CCSDS 660.1-G-2, the XTCE Element
Description, by section. The gap numbers are the review session's list
of what tcs-xtce lacks (`What exists`_).

E. Algorithms and triggers
--------------------------

R1. Run each algorithm of every ``AlgorithmSet`` when one of its
    triggers fires, across packets: an ``OnParameterUpdateTrigger``
    when its parameter is updated, an ``OnContainerUpdateTrigger``
    when its container is received, an ``OnPeriodicRateTrigger`` every
    ``fireRateInSeconds`` (XTCE 1.3 6.1.2.6.5; schema lines 2677-2715,
    2758-2787). Gaps 10, 11.

R2. Take inputs from the latest values of parameters wherever they came
    from, and from earlier instances (schema ``InputParameterInstanceRef``;
    Green Book 4.3.7). Gap 10.

R3. Write outputs as parameter updates: into the values, checked for
    alarms, and able to trigger other algorithms. Gap 10.

R4. Keep each trigger set within its ``triggerRate`` (schema line 2783).
    Gap 11.

R5. Act on ``priority`` and ``triggerContainer`` (schema lines
    2624-2633) and ``thread`` (line 2611), as `U2`_, `U3`_ and `U12`_
    read them.

R6. ``ThisParameterOperand``: the output's own earlier value, across
    packets (`U6`_).

F. Alarms over time
-------------------

R7. ``ChangeAlarmRanges`` with ``spanOfInterestInSeconds`` (schema
    lines 5918-5927; Green Book 4.3.2.3.7.3): the change over a span of
    time, not of samples.

R8. Context alarms, context calibrators and ``ValidityCondition``\s
    whose context is a value from another packet (Green Book 4.3.2.3.4,
    4.3.3.10; manual's Alarms and Validity conditions). Gap 12. The
    codec reads such a value from the current value table now
    (undefined 168), each refusing by default where a reading is
    needed (``alarm-reevaluation``, ``derivation-order`` and the
    ``no-value-yet-`` options); what is left to the processor is
    judging an alarm again when a value it reads is updated (`U53`_)
    and running a packet's algorithms before its alarms are judged
    (`The step`_).

R9. The alarm state of a parameter carried across packets, as
    ``Monitor`` does today, now including values computed by algorithms
    and set by commands.

H. Values from other packets
----------------------------

R10. Keep each parameter's latest value, with its time, from whatever
     packet, algorithm or command gave it. This is the current value
     table's purpose (`the current value table design
     <cvt-design.html>`__), built in ``tcsxtce-parse``; the processor
     records its algorithms' outputs and the parameters it sets in it.

R11. Keep as many earlier values as the mission's negative
     ``instance``\s, change spans and ``ParameterValueChange``\s need
     (contradictory 28, undefined 90). The table keeps a ring of earlier
     values for each parameter a negative instance reaches, bounded by
     ``Options::history_depth``; ``ParameterValueChange`` and
     ``ThisParameterOperand`` add their needs when the processor is
     built.

R12. A ``CustomStream``'s ``DecodingAlgorithm`` outputs, which XTCE
     says may set decoding quality parameters: write them as updates
     (`U41`_).

R13. A ``CommandContainer``'s ``NextContainer`` (contradictory 18): hold
     the commands that follow to the container named (`U40`_).

A. Commanding: verifiers
------------------------

R14. Track each command sent through its stages: release, then
     ``TransferredToRange``, ``SentFromRange``, ``Received``,
     ``Accepted``, ``Queued``, ``Execution`` and ``Complete``, with
     ``Failed`` watched alongside (XTCE 1.3 6.1.3.2.8; schema
     ``VerifierSetType`` lines 2420-2465; Green Book 4.4.5.3.6). Gap 3.

R15. Evaluate each verifier's condition -- a ``Comparison``,
     ``ComparisonList``, ``BooleanExpression``, ``ContainerRef``,
     ``ParameterValueChange`` or ``CustomAlgorithm`` -- against the
     values, within its ``CheckWindow`` (schema lines 1890-1960,
     2146-2153; Green Book 4.4.5.3.6.3-4.4.5.3.6.9). Gaps 1, 4, 5.

R16. Every ``Complete`` verifier must pass for the command to complete
     (schema annotation of ``CompleteVerifier``, line 2455).

R17. Report each stage's result: passed, timed out, failed, cancelled,
     with ``PercentComplete`` and ``ReturnParmRef`` values.

R18. Honour ``ArgumentRestrictionList``: a verifier applies only to a
     command sent with those argument values (schema line 1943;
     `U43`_).

B. Transmission constraints
---------------------------

R19. Hold a command while a ``TransmissionConstraint`` says so, fail it
     when its ``timeOut`` passes (XTCE 1.3 6.1.3.2.4; schema lines
     2365-2400; Green Book 4.4.5.3.2), as contradictory 64 and 65 are
     read. Gap 6.

R20. Constraints in order, each base's after the command's own
     (undefined 57), each only for the argument values its
     ``ArgumentRestrictionList`` names.

C. Significance and interlocks
------------------------------

R21. Report a command's significance at send time, the matching
     ``ContextSignificance``'s first (schema lines 2116-2200; Green Book
     4.4.5.3.3-4.4.5.3.4), and hold it until the program confirms it
     where the level calls for it (contradictory 63). Gap 7.

R22. ``Interlock``: block later commands to its SpaceSystem
     (``scopeToSpaceSystem``, undefined 58) until the command reaches
     ``verificationToWaitFor``, or the percentage given (XTCE 1.3
     6.1.3.2.7; Green Book 4.4.5.3.5; contradictory 67; `U44`_). Gap 7.

R23. ``suspendable`` constraints and interlocks: the program may
     suspend them, and tcs-xtce refuses to for one that isn't.

D. Parameters to set and alarm suspension
-----------------------------------------

R24. ``ParameterToSet``: once a command reaches ``setOnVerification``,
     set the parameter to ``NewValue`` or to its ``Derivation``'s result
     (XTCE 1.3 6.1.3.2.9; Green Book 4.4.5.3.7; contradictory 75,
     undefined 56; `U42`_). Gap 8. A ``NewValue`` is checked against the
     parameter's type at setup by the check the commanding model already
     makes (``compile/commanding.rs``, ``check_value``); a
     ``Derivation`` is run by the ``MathOperation`` evaluator the
     algorithms use, its ``ParameterInstanceRefOperand`` with an
     ``instance`` of -1 reading the history of R11 (gap 4), its
     ``ThisParameterOperand`` and ``ArgumentInstanceRefOperand`` as
     `U50`_ and `U51`_ read them. When to set waits on the verification
     machine of R14 (`U38`_ for a stage never reached); the order of
     and between a base command's settings is contradictory 75's.

R25. ``ParameterToSuspendAlarmsOn``: once a command reaches
     ``verifierToTriggerOn``, suspend the parameter's alarms for
     ``suspenseTime`` (XTCE 1.3 6.1.3.2.6; schema lines 2284-2296; Green
     Book 4.4.5.3.8). Gap 9.

Not in scope here
-----------------

Stream synchronization and lock (group G but for R12) was built by
#247 (gap 13), durations as values rather than ``xs:duration`` text by
#249 (gap 2), and the positive ``instance`` was the ``dyn-streams``
agent's analysis (gap 15; now `U46`_). This uses their results and
doesn't repeat them. A ``CustomAlgorithm`` verifier and a
``CustomAlarm`` run the program's own functions, as custom algorithms
do today; since #353 and #363 such a function (a custom criterion, a
``CustomAlarm``, a custom checksum, a ``DecodingAlgorithm``, an
``InvertAlgorithm``) can report that it can't answer, and the codec
gives that as an error naming the algorithm (``CriterionFailed``,
``AlarmFailed`` and the like), never a value made up in its place. A
``CheckWindowAlgorithms`` is refused (`U59`_).

What exists
===========

The run-time codec (``tcsxtce_parse::dynxtce``) already reports all of
this as data, and evaluates what one packet can. The review session's
gap list (evidence at 281532dd; re-checked against 30a8c805 where cited;
the line numbers are of those commits, and the files are in the crates
under ``rust/``). Rows 2, 4, 12 and 13 were brought up to date on
2026-12-30:

.. list-table::
   :header-rows: 1
   :widths: 5 55 40

   * - #
     - Gap
     - Where today
   * - 1
     - No public evaluation of a verifier's, constraint's or
       significance's condition against stored values.
     - ``model.rs`` 4130-4175; ``dynxtce/mod.rs`` 3768-3940
   * - 2
     - Windows, ``timeOut`` and ``suspenseTime`` are ``xs:duration``
       text.
     - closed by #249: ``model::Duration``
   * - 3
     - No verification state machine.
     - --
   * - 4
     - ``ParameterValueChange`` has no baseline: ``Store`` keeps one
       value per slot.
     - ``api.rs`` 1323, 2476-2508; the current value table now keeps
       rings of earlier values for negative instances, and the
       baseline's ring is added with the processor
   * - 5
     - A verifier's ``ContainerRef`` unresolved.
     - contradictory 68; ``model.rs`` 4146
   * - 6
     - No constraint hold, send or time-out.
     - manual, Sending a command
   * - 7
     - No interlock tracker; no context significance at send.
     - --
   * - 8
     - ``ParameterToSet``'s ``Derivation`` never evaluated.
     - ``model.rs`` 4313-4347; ``Store::set`` ``api.rs`` 2321
   * - 9
     - No alarm suspension in ``Monitor``.
     - ``alarms.rs`` 171
   * - 10
     - Algorithms bound per packet only; outputs to a callback, not
       stored; ``ThisParameterOperand`` refused.
     - ``compile/mission.rs`` 2670-2778, 2966; ``api.rs`` 3348
   * - 11
     - ``OnPeriodicRateTrigger`` skipped, ``triggerRate`` not acted on.
     - ``compile/mission.rs`` 2645, 2728
   * - 12
     - Context alarms and validity from another packet unsupported.
     - ``compile/alarms.rs`` 578; closed in the codec by the current
       value table (undefined 168); evaluation again on another
       packet's update is `U53`_'s
   * - 13
     - Stream lock state not exposed.
     - closed by #247
   * - 14
     - Generated code has no commanding run-time.
     - see `(d) Generated code`_
   * - 15
     - Positive ``instance`` refused.
     - analyzed by the ``dyn-streams`` agent; `U46`_

What the processor builds on: ``Store`` already has a slot for every
parameter, including those in no packet (``dynxtce/mod.rs``
1951-1998); ``Monitor`` keeps alarm state across packets, made at setup
and sized then (``alarms.rs`` 169-225), and ``Mission::monitor_alarms``
takes the packet's time in seconds (``api.rs`` 3309); ``alarms::outputs``
runs an algorithm through ``interp::math`` and ``interp::with_inputs``
over any ``Look`` (``alarms.rs`` 810-866). Those are the parts to reuse.
Since then the current value table, ``Cvt`` (``dynxtce/cvt.rs``), has
been built on ``Store``: an entry per parameter with its state
(``Unset``, ``Initial``, ``Recorded``), its origin, its time and its
validity, rings of earlier values, ``Time``, one lock for readers and
writers, and the codec's ``unpack_with`` and the other ``_with``
functions, which read it while decoding.

Architecture
============

(a) What drives the work
------------------------

**1. A sans-I/O engine.** The processor holds every value, history,
timer and command's state. The program feeds it what happens, each with
the time it happened: a packet unpacked, a command issued, a command
released, a value set by an operator, or only the time passing. It
reports what follows -- outputs derived, alarm levels, stages passed or
timed out, a command to hold, send or confirm, a value set, an alarm
suspended -- and says when it next needs to be called
(``next_deadline``). It has no thread, socket or clock of its own: a
live program passes the wall-clock time, a program reprocessing archived
data passes each packet's time, and a test passes a virtual clock.

- For: everything XTCE means is in tcs-xtce, once, under its
  ``--resolve-open`` readings; every program gets the same answers; a
  test is deterministic, the same inputs always giving the same events;
  the conformance suite's adapter only feeds and reports (`Testing`_).
- For: the program still drives -- when to feed, on which thread, from
  which clock -- so decision B1's line, "the application drives,
  tcs-xtce evaluates", still holds: the evaluation now includes state
  over time.
- Against: tcs-xtce takes on state B1 left to programs, and a larger API
  to keep stable; the processor owns the values, so a program that
  keeps its own ``Store`` has two.

**2. More evaluators on the data-only API.** Keep B1 as it stands, and
add what a program needs to build the machinery itself: a condition
evaluated against a ``Store``, a ``Monitor`` that can suspend, history
in the ``Store``, algorithms run over a ``Store``, window arithmetic.
The program runs the stages, the timers and the rate limits.

- For: the smallest change; the program keeps full control.
- Against: every program writes the verification state machine, trigger
  timing and rate limiting again: the duplication the user's rules
  forbid, and the place UAC points are read differently; the suite tests
  each adapter's machinery, not tcs-xtce's; "every Complete verifier
  must pass" and the like would be each program's to get right.

**3. Both, layered.** The evaluators of 2 come first, as public
functions, each tested alone; the engine of 1 is built from them, and a
program may use either.

- For: the engine's parts are testable on their own; a program with
  needs of its own (a ground system with its own scheduler) can take the
  parts; nothing is written twice.
- Against: two public surfaces to keep stable.

Recommended: 3. Decided 2026-12-18: 3.

(b) Which crate
---------------

**1. A new operational crate, tcsxtce-processor.** Its name follows the
TCS naming pattern (a letter after ``tcs``: operational code). It
depends on ``tcsxtce-parse`` for the mission, the ``Store`` and the
interpreter.

- For: a program that only lays out packets (the structure-only build)
  never carries it; the boundary is clear; it is versioned on its own.
- Against: it needs what ``dynxtce`` keeps private today -- ``Look``,
  ``interp::math``, ``interp::with_inputs``, the alarm state -- made
  public (an API to keep) or moved to a crate both use (``tcsxtce``,
  the packet runtime, already holds the alarm state, see `Code to merge
  first`_); one more crate on crates.io and one more set of bridges.

**2. A module of tcsxtce-parse**, ``tcsxtce_parse::processor``, beside
``dynxtce``, compiled only with the ``behaviour`` feature.

- For: direct access to the interpreter; nothing new to publish.
- Against: ``tcsxtce-parse`` grows further; its name says "parse", which
  misleads for a processor.

Recommended: 1, after `Code to merge first`_; the private parts it needs
are few, and making them public in ``tcsxtce`` (the packet runtime) lets
generated code use them too (`(d) Generated code`_). Decided
2026-12-18: 1.

Either way, the processor is behaviour in the sense of `the manual's
--allow-behaviour <tcs-xtce.html#structure-and-behaviour-allow-behaviour>`__:
under option 2 it exists only with the ``behaviour`` feature; under
option 1 the crate requires it of ``tcsxtce-parse``.

Bridges
~~~~~~~

C and C++ share one C library, as the rules require, declared in the
one header ``tcsxtce.h`` (C declarations under ``extern "C"``, the C++
wrappers in a ``__cplusplus`` section):

1. its functions in ``libtcsxtce-parse``, from
   ``tcsxtce-parse-c``; or
2. a library of its own, ``libtcsxtce-processor``, from a crate
   ``tcsxtce-processor-c``, still declared in ``tcsxtce.h``.

Option 2 matches option (b)1: a program without the processor doesn't
link it. Python gets a bridge, not a reimplementation: (1) a module
``tcsxtce_parse.processor``, from ``tcsxtce-parse-python``'s extension,
or (2) a package of its own. Recommended: C 2, Python 1 (one package,
one extension, as now). Decided 2026-12-18: C 2, Python 1.

(c) Sizing everything at load
-----------------------------

The user's rule: once the software runs, nothing allocates without a
designation made at setup. The processor is made from a mission and a
set of limits, and allocates everything then:

- **A slot per parameter**, with its time and its source (packet,
  algorithm, command, operator): the current value table's entry, sized
  as the CVT design's "Sizing and allocation" says, which replaces this
  item for values.
- **A history per parameter that needs one**, a ring of the depth the
  mission needs: the table's rings, as deep as the most negative
  ``instance`` anywhere it is read and bounded by
  ``Options::history_depth`` (1024 by default), to which the processor
  adds one for a ``ParameterValueChange`` baseline and one for
  ``ThisParameterOperand``. The alarm monitor keeps its own samples for
  ``spanOfInterestInSamples``, as it counts only the values an alarm
  judged. For ``spanOfInterestInSeconds`` the depth is the samples that
  arrive in that span, which the mission doesn't say; see `Limits`_.
- **An alarm state per monitored value**, as ``Monitor`` keeps now, with
  a suspension deadline.
- **A timer per periodic trigger**, and a rate window per
  ``TriggerSet`` with a ``triggerRate``.
- **A command record per command in flight**, each with a timer per
  verifier window, per constraint wait and per suspension: as many
  records as ``Limits::commands_in_flight``. A command issued when all
  are in use is refused with ``Busy``, naming the limit, rather than
  allocating.
- **A work list per step**, as long as the algorithms: an algorithm
  runs at most once per trigger in a step under every reading of `U5`_
  but one, and that one is bounded by the dependency graph's depth.

The cost is memory held whether used or not. As an estimate only: a
mission of 10,000 parameters whose values keep four earlier samples
holds 50,000 samples of a value and a time, a few tens of bytes each,
about 2 MB; 64 commands in flight with 9 verifiers each hold about 600
timers. A mission whose ``instance`` reaches far back pays for it on
every element of an array it applies to.

Limits
~~~~~~

What the mission can't say, the program states when it makes the
processor (``Limits``), each refusal naming the limit:

- ``commands_in_flight``: required; no default.
- ``seconds_history``: for each parameter with a
  ``spanOfInterestInSeconds``, how many samples to keep. Options for how
  it is found (decision 5): (1) from ``DefaultRateInStream`` or
  ``RateInStream``'s ``maximumValue`` times the span (Green Book
  4.3.4.5-4.3.4.6), refusing a parameter whose containers give no
  maximum; (2) only from the program's limit; (3) the rate where given,
  else the limit, else refused; (4) growing as needed, only for a
  mission read with dynamic allocations, as the run-time codec's other
  storage does. A sample that would overflow a fixed history is
  refused (``HistoryFull``), never dropped silently.

Time
~~~~

The processor never reads a clock: every call carries the time. Today
``Mission::monitor_alarms`` takes seconds as an ``f64``, and the current
value table takes ``Time``.
Decision 6: (1) keep ``f64`` seconds, simple and already bridged, whose
precision near a large epoch is microseconds; (2) integer nanoseconds,
``i64`` (about 292 years) or ``i128``, from an epoch the program names
-- exact, so a deadline and an input at the same instant compare equal,
which the suite's timelines need (its plan uses integer nanoseconds
from a fixed TAI epoch). Recommended: 2, as a ``Time`` type, with a
variant of ``monitor_alarms`` taking it. ``Time`` was built with the
current value table, as an ``i64`` (about 292 years each side of the
epoch). Durations are
``model::Duration`` values, which PR #249 (``dyn-durations``) added in
place of ``xs:duration`` text; its calendar units, signs and empty
windows are `U47`_-`U49`_. Decided 2026-12-18: 2, integer
nanoseconds.

(d) Generated code
------------------

Generated codecs have no commanding run-time and no algorithms across
packets (gap 14); the conformance suite would mark groups A to D not
implemented for ``tcs-xtce-rust``, ``-c`` and ``-python``. Options:

1. **None.** The processor works only with a mission read by the
   run-time codec. A program with generated codecs that wants it reads
   the XTCE too.
2. **Fed by bytes.** A program with generated codecs also makes a
   processor from the same XTCE (checked by digest) and passes it each
   packet's bytes, or each command's; the processor unpacks them with
   the run-time codec. The generated codec stays the program's typed
   view.
3. **Generated.** The parser emits a processor per mission, in Rust,
   C/C++ and Python, typed and with no XML read at run time: the only
   way aboard, since XTCE stays on the ground (the ``.xtce`` never goes
   aboard).

1 costs nothing; 2 costs a decode twice and a small adapter; 3 is the
largest by far, a second implementation of every behaviour here to keep
in step, which the user's duplication rule weighs against unless it is
generated from the same Rust (as the parsing bridges are). Recommended:
2 now; 3 only when a flight program needs it. Decided 2026-12-18: 2
now, 3 only if a flight program needs it.

Proposed shape
==============

Given the recommendations (engine and evaluators, a crate of its own),
the parts, each a module, each with its own tests:

Values
    The ``Store`` with time, source and history per slot; ``Look`` over
    it with the packet being processed on top, so that a value in the
    packet is read before the stored one (`U15`_). This is the current
    value table, ``Cvt``, designed in full and built first in
    ``tcsxtce-parse``, because the codec needs it before the processor
    exists; the processor owns one and decodes through the codec's
    ``_with`` functions, and is not a module of its own here.

Conditions
    A ``Comparison``, ``ComparisonList``, ``BooleanExpression`` or
    ``CustomAlgorithm`` condition evaluated against the values: the
    evaluator gap 1 asks for, public, shared by verifiers, constraints,
    significance contexts and (already) criteria.

Algorithms
    Every algorithm of the mission, inputs bound to slots, ordered at
    setup by their dependencies (topological order, a loop refused as a
    fatal error naming the link; two paths to one algorithm are not a
    loop); triggers by parameter, container and timer; rate windows.

Alarms
    The merged alarm state (`Code to merge first`_) with suspension;
    contexts read from the values, as the codec reads them from the
    table now, judged again as ``alarm-reevaluation`` says (`U53`_).

Commands
    For each command in flight: the gate (significance, constraints,
    interlocks, ``NextContainer``) and then the stages, each verifier's
    window and condition; parameters to set and suspensions fired by
    stages.

Timers
    One table of deadlines, sized at setup, kept as a binary heap; the
    earliest is ``next_deadline``.

The step
--------

A step: the program calls ``packet(t, ...)`` with a packet unpacked into
a ``Scratch``. The processor first fires every timer due at or before
``t`` (each at its own time, in time order). It then judges the packet's
validity and alarms, runs the algorithms the packet triggers, and
commits, in the order ``--resolve-open derivation-order`` gives
(`undefined 185 <xtce-issues.html#undefined-185>`__; the CVT design's
O6), not in one fixed order:

- ``reject``, the default: an alarm or ``ValidityCondition`` of the
  packet's parameter that reads an output an algorithm computes from
  the same packet is refused;
- ``after-derivation``: the packet's algorithms run first, their outputs
  placed over the table with the packet's values; then validity and
  alarms are judged; then everything is committed;
- ``before-derivation``: validity and alarms are judged with the outputs
  the table holds from earlier packets; the packet is committed; then
  the algorithms run and their outputs are committed, as Yamcs does.

Either way validity and alarms are judged before the commit, with the
packet's values over the table's. The processor then advances each
command whose verifier reads anything updated, and reports.
``advance(t)`` does the timers alone. A timer due exactly at ``t``
fires before the input at ``t``, as the suite's plan has the adapter
do; `U28`_ says what that means for a window's bounds. On main the
codec has ``reject``, and refuses ``after-derivation`` and
``before-derivation`` as needing the processor.

The Rust interface
------------------

A sketch, not final; names follow ``dynxtce``'s::

    /// Time from the program's epoch (decision 6).
    pub struct Time(i64);

    /// What the mission can't say (see Limits).
    pub struct Limits { pub commands_in_flight: u32,
                        pub seconds_history: HistoryRule, ... }

    impl Processor {
        pub fn new(mission: &Mission, limits: &Limits)
            -> Result<Processor, SetupError>;

        // Inputs, each with its time; each reports through `f`
        pub fn packet(&mut self, t: Time, s: &Scratch,
            f: &mut dyn FnMut(&Event)) -> Result<(), StepError>;
        pub fn set(&mut self, t: Time, slot: SlotId, v: Datum,
            f: &mut dyn FnMut(&Event)) -> Result<(), StepError>;
        pub fn issue(&mut self, t: Time, cmd: NodeId, args: &Store,
            f: &mut dyn FnMut(&Event)) -> Result<CommandId, StepError>;
        pub fn confirm(&mut self, t: Time, c: CommandId, ...)
            -> Result<(), StepError>;
        pub fn released(&mut self, t: Time, c: CommandId, ...)
            -> Result<(), StepError>;
        pub fn suspend(&mut self, t: Time, what: Suspendable, ...)
            -> Result<(), StepError>;
        pub fn advance(&mut self, t: Time,
            f: &mut dyn FnMut(&Event)) -> Result<(), StepError>;
        pub fn next_deadline(&self) -> Option<Time>;

        // Reading the state: values are the current value table's,
        // through the `Cvt` the processor owns
        pub fn value(&self, slot: SlotId) -> Option<(Datum, Time)>;
        pub fn instance(&self, slot: SlotId, back: u32)
            -> Option<(Datum, Time)>;
        pub fn command(&self, c: CommandId) -> Option<CommandState>;
    }

    /// What a step reports, each naming its subject by handle.
    #[non_exhaustive]
    pub enum Event { Derived { .. }, Alarm { .. }, Hold { .. },
        Send { .. }, Confirm { .. }, Stage { .. }, Ended { .. },
        Set { .. }, Suspended { .. }, Resumed { .. }, Refused { .. } }

The evaluators of option (a)3 sit beside it, as functions of
``Mission``: ``holds(cond, &dyn Look)``, ``window(verifier, origin)``,
``run_algorithm(alg, &dyn Look, f)`` and the like.

Events come out through a callback (decision 7, option 1), as
``alarms`` and ``derived`` report today, so that no queue is needed and
nothing allocates; option 2, a queue sized at setup drained with
``next_event`` as h11 and quinn-proto do, suits a program that wants to
pull, at the cost of a capacity that, once full, refuses the step.

Errors: each fallible call returns ``Result`` whose error carries
numbers and handles, never text (``StepError::Busy { limit }``,
``HistoryFull { slot }``, ``Foreign``, ``NotSuspendable { .. }``, the
codec's ``RunError``, which since #363 includes a program's function
that reported it can't answer, such as ``CriterionFailed`` and
``AlarmFailed``); ``Mission::describe_into`` writes its message
into the caller's buffer, as for ``RunError`` today. A refusal that a
reading relaxes names the ``--resolve-open`` value, in the program's
terms.

Thread safety: ``Processor`` is ``Send`` and ``Sync``; a step takes
``&mut self``, reading takes ``&self``. No ``Rc``, ``Cell`` or raw
pointer. The callbacks are borrowed for one call, so need not be
``Send``; the custom algorithm functions set on the mission are already
``Send + Sync``.

The C interface
---------------

Every fallible function returns an ``xtce_proc_result`` by value --
status, error code, the slot, node or command concerned and the numbers
the error needs -- with values through out-parameters, as
``xtce_dyn_result`` does; ``xtce_proc_describe(r, m, buf, len)`` writes
the message into the caller's buffer. There is no errno and no "last
error". A sketch::

    xtce_proc_result xtce_proc_new(const xtce_dyn_mission *m,
            const xtce_proc_limits *limits, xtce_proc **out);
    xtce_proc_result xtce_proc_packet(xtce_proc *p, xtce_time t,
            const xtce_dyn_scratch *s, xtce_proc_event_fn f,
            void *ctx);
    xtce_proc_result xtce_proc_issue(xtce_proc *p, xtce_time t,
            xtce_dyn_node cmd, const xtce_dyn_store *args,
            xtce_proc_event_fn f, void *ctx, uint32_t *command);
    xtce_proc_result xtce_proc_advance(xtce_proc *p, xtce_time t,
            xtce_proc_event_fn f, void *ctx);
    int xtce_proc_next_deadline(const xtce_proc *p, xtce_time *t);
    void xtce_proc_free(xtce_proc *p);

An ``xtce_proc`` may be used by one thread at a time for a step; the
reading functions taking a ``const xtce_proc *`` may be called from
several threads at once while no step runs. Each event is a tagged
struct the callback reads in place (``xtce_proc_event``). C++ wraps it
as ``tcsxtce::Processor``, each fallible call returning
``std::expected<T, tcsxtce::ProcError>`` and never throwing.

The Python interface
--------------------

``tcsxtce_parse.processor.Processor(mission, limits)``, with ``packet``,
``issue``, ``advance`` and the rest, each taking a callable for events
(or returning their list, as the existing bridges' ``derived`` does in
Python); errors as the package's existing exceptions, Python not being
embedded. Time as an ``int`` of nanoseconds under decision 6's option 2.

Code to merge first
===================

The alarm state was written three times when this design was begun:

- ``rust/tcsxtce/src/flat/algorithm.rs``, ``AlarmState``: the runs, the
  level and the ring's place, as C's ``xtce_pk_alarm_state``; its
  ``update``, ``change`` and ``push`` are the logic.
- ``rust/tcsxtce/src/packet.rs``, ``AlarmStateIn``: the generated Rust
  code's state, holding the ring's values and times; its ``update``,
  ``change`` and ``push`` call ``AlarmState``'s. Not a duplicate, a
  layer.
- ``rust/tcsxtce-parse/src/dynxtce/alarms.rs``, ``State``: the run-time
  codec's, which repeated the fields and the ``update``, ``change`` and
  ``push`` logic of the other two in full, with ``Vec`` storage.

``AlarmStateIn`` takes storage sized when it is made ("for runtimes
that know how many samples to keep only then"), which is what ``State``
needed. That merge is done: since #210, ``State`` is
``AlarmStateIn<Vec<f64>>``, so there is one copy of the logic, and
suspension (`U17`_-`U21`_) is added once and every runtime gets it.

The dyn-algorithms report notes another, smaller, still there:
``codec_error`` and ``raw_input_error`` (``dynxtce/api.rs``) repeat the
same first-slot logic. And binding algorithms mission-wide would repeat
``bind_algorithms`` (``compile/mission.rs`` 2670-2778) unless it is
factored to bind against either a packet or the whole store: that
factoring is part of phase 2.

UAC points
==========

Issues already listed
---------------------

The processor depends on these issues of `Issues in the documents
<xtce-issues.html>`__. Those marked \* are settled in the manual today
by reporting data and leaving its meaning to the application (64, 65
and 68 as "no reading needed", 63 and 67 as reported as given); once
tcs-xtce acts on them they need readings that act, and each is a
decision for the user (batch 3, item 12):

.. list-table::
   :header-rows: 1
   :widths: 22 78

   * - Issue
     - What the processor needs of it
   * - contradictory 18
     - ``NextContainer``'s place; with `U40`_
   * - contradictory 26, 27, 71, 83; undefined 44, 89; ambiguous 14
     - alarms over time, as ``Monitor`` reads them now
   * - contradictory 28; undefined 90
     - instances across packets; with `U16`_
   * - contradictory 63 *
     - which significance levels need confirmation
   * - contradictory 64 *
     - whether a constraint that holds blocks or permits
   * - contradictory 65 *
     - whether ``timeOut``'s end fails or sends the command
   * - contradictory 66, 75; undefined 57
     - inherited verifiers, parameters to set, constraints, interlocks
       and suspensions (read already; the order now matters)
   * - contradictory 67 *
     - ``verificationProgressPercentage`` at other stages
   * - contradictory 68 *
     - what a ``ContainerRef`` verifier waits for
   * - contradictory 74 (now incomplete 27); undefined 54
     - inherited significance, SpaceSystem at risk; incomplete 27 is
       settled by the Green Book, with no option (a base's
       ``DefaultSignificance`` overrides, its context significances
       after the command's own)
   * - undefined 48, 56, 100; ambiguous 5
     - an algorithm's or ``Derivation``'s output: integer or not, raw
       or engineering, ``ThisParameterOperand``; with `U6`_
   * - undefined 58
     - which SpaceSystem an inherited interlock holds back
   * - undefined 85
     - an input decoded after the algorithm runs; with `U15`_
   * - ambiguous 17
     - which code a mission-wide custom algorithm is

Listed on the main branch since this design was begun, each with its
``--resolve-open`` option there; the processor acts on what the codec
now only reports:

.. list-table::
   :header-rows: 1
   :widths: 22 78

   * - Issue
     - What the processor needs of it
   * - contradictory 90
     - the order of a base meta-command's transmission constraints
       (``sending-inheritance``; R20, `U36`_)
   * - contradictory 91
     - whether a significance must be confirmed before sending
       (``significance-confirm``; R21, with contradictory 63)
   * - incomplete 28; undefined 183
     - a ``readOnly`` parameter in a ``ParameterToSet``
       (``read-only-set``), and an XTCE 1.2 ``ParameterToSet``'s
       ``Derivation`` (``set-derivation-12``); R24
   * - undefined 144
     - a ``CheckWindow`` without ``timeToStartChecking``
       (``check-window-start``); `U28`_
   * - undefined 153
     - when the alarm of a command parameter's value is checked
       (``command-alarm-check``)
   * - undefined 154, 155
     - a parameter to set at the failed stage (``set-on-failed``,
       ``set-on-failed-unverified``); `U38`_
   * - undefined 156, 157
     - a verifier, or a wait for a stage, that the argument values sent
       leave out (``verifier-restricted``); R18, `U43`_
   * - undefined 168; incomplete 34; undefined 185
     - a condition on a parameter its packet doesn't carry, read from
       the current value table; a sample in limits while a context that
       raised the alarm waits to clear it (``context-held-alarm``); the
       order of a packet's alarms and its algorithms
       (``derivation-order``, `The step`_)

That is 40 issues, five of them (marked \*) needing a new reading.

New points
----------

61 points that weren't in ``docs/xtce-issues.rst`` when this design was
written. U1-U6 were decided on
2026-12-18, as recommended, and U23-U27 and U43-U45 that day with
reserved issue numbers, and U7, U9, U13, U21, U32, U33 and U52-U61 on 2026-12-19
(superseding parts of U1, U2, U4 and U5). Of the decided points, those
given an issue number are now listed in ``docs/xtce-issues.rst``: on the
main branch U1, U2, U4, U5, U7, U9, U13, U23, U52-U54, U56, U57, U60
and U61, and on this branch U21, U24, U25 (undefined 121), U26, U27, U32, U33,
U43-U45, U55, U58 and U59. The rest
are not classified, listed or read: per the rules, each waits for the
user. Each gives the
point, its sources, the readings, and a recommendation; "reject" means
the default refuses the document, or at run time reports the case as an
error event, naming the setting that relaxes it. The working names in
parentheses are the conformance suite's where it has one.

Batch U-1: algorithms (U1-U6, decided)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U1:

U1. A ``CustomAlgorithm`` with no ``TriggerSet`` (book session's T1).
    The schema makes ``TriggerSet`` optional (line 2622) and says
    nothing of when such an algorithm runs. Readings: (a) never, unless
    a use calls it (a verifier, a context); (b) whenever any input is
    updated; (c) when its ``triggerContainer`` is received.
    Recommendation: reject an ``AlgorithmSet`` algorithm with neither;
    offer (b) and (c). **Decided 2026-12-18, as recommended:** default
    reject; readings (b) on any input update and (c) on the
    ``triggerContainer`` offered.
    **Decided 2026-12-19**, superseding the above, which stays as history:
    reserved as undefined 127, ``--resolve-open trigger-none``:
    ``reject``, the default; ``never``; ``any-input``. The
    ``triggerContainer`` reading is no longer offered (see `U2`_).
    ``never`` and ``any-input`` act in today's codec within a packet;
    across packets they wait for the processor.

.. _U2:

U2. ``triggerContainer``. The schema calls it the "First telemetry
    container from which the output parameter should be calculated"
    (line 2626). Readings: (a) one more container trigger; (b) a gate:
    no trigger fires until that container has been received once; (c)
    the container whose values are the inputs. Recommendation: reject
    where it differs from a container trigger in the ``TriggerSet``;
    offer (a). **Decided 2026-12-18, as recommended:** default reject;
    reading (a), one more container trigger, offered.
    **Decided 2026-12-19**, superseding the above, which stays as history:
    reserved as ambiguous 106, ``--resolve-open trigger-container``,
    ``reject`` only: no reading is offered. Waits for the processor.

.. _U3:

U3. The order when one update triggers several algorithms. XTCE 1.3
    6.1.2.6 calls an ``AlgorithmSet`` unordered; ``priority`` exists
    only on these algorithms, and says that of several triggered by the
    same container the "lowest priority" runs first (schema line 2631)
    -- lowest number or lowest importance, and nothing for triggers
    other than a container's. Readings:
    (a) reject where the order changes a result; (b) dependency order;
    (c) document order; (d) ``priority`` by number, then dependency.
    Recommendation: (a) default; offer (b) and (d). **Decided
    2026-12-18, as recommended:** default (a), reject where the order
    changes a result; readings (b) dependency order and (d) priority by
    number then dependency offered.

.. _U4:

U4. Whether an algorithm's output is an update that fires other
    triggers. ``OnParameterUpdateTrigger`` fires when a parameter "is
    updated (processed) with a new value" (schema line 2707), not
    saying by whom. Readings: (a) yes, within the same step; (b) yes,
    in the next step; (c) no. Recommendation: reject where a trigger
    names another algorithm's output; offer (a), a loop refused as a
    fatal error naming the link. **Decided 2026-12-18, as
    recommended:** default reject; reading (a), cascade within the step,
    offered, a loop refused as a fatal error naming the link.
    **Decided 2026-12-19** for loops, superseding the fatal refusal above,
    which stays as history: reserved as undefined 130, ``--resolve-open
    algorithm-loop``: ``reject``, the default; ``once-per-update``, each
    algorithm in a loop run at most once for each update. Acts in
    today's codec within a packet (#261); across packets with the
    processor.

.. _U5:

U5. What counts as an update (book session's T3). Readings, three
    questions: every sample or only a changed value; a parameter twice
    in one packet, one update or two (ties contradictory 28); an
    algorithm two of whose triggers fire in one step, once or twice.
    Recommendation: the default refuses a mission with an
    ``OnParameterUpdateTrigger`` until the first is chosen, and the
    other two where they arise; offer every-sample, once per packet and
    once per step. **Decided 2026-12-18, as recommended:** default
    reject (a mission with an ``OnParameterUpdateTrigger`` until the
    first is chosen; the other two where they arise); readings
    every-sample, once per packet and once per step offered.
    **Decided 2026-12-19**, superseding the above, which stays as history:
    reserved as ambiguous 104, ``--resolve-open trigger-update``:
    ``reject``, the default; ``every-sample``; ``changed-value``.
    ``every-sample`` acts in today's codec within a packet (#261);
    ``changed-value``, and either across packets, wait for the
    processor.

.. _U6:

U6. ``ThisParameterOperand`` across packets, beyond ambiguous 5 and
    undefined 100: the earlier value raw or engineering, and before any
    output exists. Readings: (a) engineering; (b) raw; and before the
    first, (c) ``initialValue``, (d) no output, (e) refused.
    Recommendation: (a), and (c) where there is an ``initialValue``,
    else (d); default reject. **Decided 2026-12-18, as recommended:**
    default reject; reading (a) engineering value, with (c)
    ``initialValue`` before the first output where there is one, else
    (d) no output, offered.

Batch U-2: algorithms and timers (U7-U12)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U7:

U7. An input with no value yet. XTCE doesn't say (related: undefined
    85, 90). Readings: (a) skip the run, reported; (b) run with
    ``initialValue``, skip without; (c) run, the input absent.
    Recommendation: (a) default; offer (b).
    **Decided 2026-12-19**: reserved as undefined 129, ``--resolve-open
    no-value-yet-input`` and, one for each other context, ``-alarm``,
    ``-constraint``, ``-criterion``, ``-significance`` and ``-time``
    after the same ``no-value-yet`` (this design first named one option,
    ``no-value-yet``, chosen per context; main splits it into one option
    per context, with the same readings, and the design follows main's
    names, 2026-12-26). The contexts are an algorithm's input, a
    condition, a context alarm and the like, as `U14`_ lists them:
    ``reject``, the default; ``not-evaluated`` (named ``skip`` until a
    rename the same day); ``false``; ``true``; ``wait``,
    until a value comes. On main (2026-12-30) none of these options'
    readings but ``reject`` acts: each is refused as not implemented,
    most as needing the processor. The current value table added three
    more options for conditions it serves, with ``reject``,
    ``not-evaluated``, ``false`` and ``true`` (``-decode``: ``false``,
    ``true``, ``packet-error``), all acting in today's codec:
    ``no-value-yet-context`` and ``no-value-yet-validity`` (the
    suite's, Q179, Q316) and ``no-value-yet-decode`` (the CVT design's
    O2).

.. _U8:

U8. ``fireRateInSeconds`` (schema line 2697: "The periodic rate in time
    in which this algorithm is triggered"). Readings: (a) a period in
    seconds; (b) a frequency (the word "rate"); then the first firing
    at start, one period after, or on the epoch's multiples; then
    firings missed by a clock that jumps coalesced into one or each
    made up. A value 0, negative or not finite is invalid, not a
    reading. Recommendation: refuse until chosen; offer period, one
    period after start, coalesced.

.. _U9:

U9. ``triggerRate`` (schema line 2783): a maximum rate, "The default is
    once per second", 0 for none (book session's T2). Its default caps a
    trigger at 1 Hz, so an ``OnPeriodicRateTrigger`` faster than that
    is cut back unless ``triggerRate`` is given. Readings: a firing
    beyond the rate (a) dropped, (b) delayed, (c) reported as an error
    and not run; the window (d) a sliding second, (e) a fixed second,
    (f) a minimum spacing. Recommendation: apply the default as written;
    (c) by default; offer (a), (b) and the window forms.
    **Decided 2026-12-19**: reserved as undefined 128, ``--resolve-open
    trigger-rate-limit``: ``reject``, the default; ``drop``; ``defer``.
    The window's form is not part of the ruling and stays open. Listed
    on main as planned, in the manual's "Not a codec's work"; waits for
    the processor.

.. _U10:

U10. Which clock a periodic trigger follows when archived data is
     reprocessed (book session's T4). XTCE is silent. Readings: (a) the
     packets' times; (b) the wall clock; (c) the times recorded at
     reception. Recommendation: the processor reads no clock, so it
     follows whatever time the program passes; document (a) as the
     way to reproduce a run, and make no setting of it.

.. _U11:

U11. An algorithm's output that a packet also holds. Two sources write
     one parameter, and XTCE doesn't say which stands. Readings: (a)
     refuse; (b) the last written stands. Recommendation: (a) default;
     offer (b).

.. _U12:

U12. ``thread`` (schema line 2611, a boolean, no annotation).
     Readings: (a) a hint with no effect on results; (b) run the
     algorithm apart, its outputs arriving later. A sans-I/O processor
     has no threads. Recommendation: reject ``thread="true"``; offer
     (a) with a warning.

Batch U-3: values and alarms over time (U13-U17)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U13:

U13. ``spanOfInterestInSeconds``: which earlier sample a change per
     second is measured from. The schema says the span's time "is used
     to calculate the change" (line 5920); the Green Book
     (4.3.2.3.7.3) doesn't say more. Readings: (a) the latest sample at
     or before *t* minus the span; (b) the earliest within the span;
     (c) a value interpolated at *t* minus the span. Until a sample is
     old enough, nothing is raised, as for samples now.
     Recommendation: reject; offer (a) and (b).
     **Decided 2026-12-19**: reserved as undefined 134, which main
     numbers incomplete 30, ``--resolve-open change-seconds-span`` (this
     design's name was ``change-rate-interval``; renamed 2026-12-26 to
     main's, for the same point), in two parts: the divisor of a change per
     second, ``reject`` (the default), ``actual-time`` (the time between
     the two samples) or ``span``; and the earlier sample,
     ``at-or-before`` or ``nearest`` (the interpolated reading not
     offered). Spans in samples are `U56`_'s, which acts in today's
     codec; spans in seconds wait for the processor. On main the option
     has ``reject``, which acts, and ``per-second``, refused as not
     implemented, which is the latest sample at least the span before
     with the divisor the time between the two samples (here
     ``at-or-before`` and ``actual-time``); the decision's other
     choices, ``span`` and ``nearest``, are not on main yet.

.. _U14:

U14. A value from another packet never received -- a context alarm's,
     a context calibrator's, a ``ValidityCondition``'s or a criterion's.
     Readings: (a) absent, as an absent value in the packet is today
     (no context matches; validity unknown; the calibrator fails); (b)
     its ``initialValue``, absent without one; (c) the packet refused.
     Recommendation: (a) default; offer (b).
     Yamcs 5.14.2 ignores a ``ValidityCondition`` entirely
     (``XtceStaxReader.java`` line 2166), so it gives no evidence here.
     Overtaken since (the CVT design's "Fit with the processor design",
     item 5): undefined 129's options, with ``no-value-yet-context`` and
     ``no-value-yet-validity`` (`U7`_) and, for conditions read while
     decoding, ``no-value-yet-decode``, answer it per context, and act in
     today's codec. Closed (the user, 2026-12-30): undefined 129's
     options answer it, refusing by default.

.. _U15:

U15. Which value a packet reads of a parameter it also holds, before
     the packet is committed: its own, earlier in the packet, or the
     stored one when the packet holds it later (undefined 85 is the
     same within one algorithm). Readings: (a) the packet's when
     earlier, else refuse; (b) the packet's when earlier, else the
     stored one. Recommendation: (a) default; offer (b).
     Overtaken since (the CVT design's item 6): where the packet holds
     the value later, it is ``forward-condition`` (contradictory 79),
     whose planned ``history`` reading reads the current value table;
     where earlier, the Green Book's container precedence (3.4.4)
     settles it. Closed (the user, 2026-12-30): a context's
     ``ContextMatch`` is read as a condition too (``Reader::Condition``
     in ``compile/criteria.rs``), so ``forward-condition`` covers it.

.. _U16:

U16. What an ``instance`` counts across packets (contradictory 28 and
     undefined 90 settle its sign and zero): every sample of the
     parameter from any packet, algorithm or command, or only those of
     one container. Readings: (a) every sample; (b) per container.
     Recommendation: reject where a parameter has more than one source;
     offer (a).
     **Settled since** by the user's ruling under ``instance-past``
     (Q151, Q206; the CVT design's item 7): an instance counts every
     recorded value, from any origin, which is (a). The recommendation's
     refusal where a parameter has more than one source no longer
     applies.

.. _U17:

U17. What a suspended alarm reports (``ParameterToSuspendAlarmsOn``;
     XTCE 1.3 6.1.3.2.6). Readings: (a) no level, as with no alarm
     defined; (b) a distinct "suspended" result; (c) the last level,
     frozen. Recommendation: (b), a new result kind (a change to the
     C alarm callback's values, so an ABI change); default reject until
     chosen.

Batch U-4: alarm suspension and stages (U18-U23)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U18:

U18. Counting during a suspension (suite's suspension-counts): the
     runs of ``minViolations`` and ``minConformance``, and change
     histories. Readings: (b) frozen; (c) reset when it ends.
     Recommendation: (c) default. A reading (a), counted as usual, was
     dropped on 2026-12-30 (`U64`_): the Green Book says alarm checking
     itself is suspended, so nothing is there to count.

.. _U19:

U19. Overlapping suspensions, from a second command before the first's
     ends. Readings: (a) the later end stands; (b) restarted from the
     second; (c) the first stands. Recommendation: (a), the only one
     that never ends a suspension a command asked for early; default
     reject.

.. _U20:

U20. Which alarms "all its alarms" are (schema line 2290: "Will suspend
     all Alarms associated with this Parameter"). Readings: (a) its
     default and context alarms; (b) those and its members' and
     elements'; (c) those and alarms of values computed from it.
     Recommendation: (b); reject (c) as reading too far.

.. _U21:

U21. A suspension whose ``suspenseTime`` starts at a stage the command
     never reaches. Readings: (a) none happens; (b) it starts at the
     command's end. Recommendation: (a). **Decided 2026-12-19**: reserved as
     undefined 146, ``--resolve-open suspension-trigger``, for when a
     suspension starts: ``reject``, the default; ``none``, no
     suspension; ``from-release``, counted from release; and when it
     ends, ``next-sample`` (alarms judged again at the next sample) or
     ``at-once``. `U23`_'s ``stage-without-verifier`` covers a
     suspension at a stage with no verifier. Waits for the processor.

.. _U22:

U22. Release (suite's A1): before or after constraints and interlocks
     clear. XTCE uses the word without defining it. Readings: (a) when
     the program reports the command left the ground system, after the
     gate; (b) when issued. Recommendation: (a): the program calls
     ``released``.

.. _U23:

U23. A stage with no verifier, where something waits for it (an
     interlock, a parameter to set, a suspension, a window relative to
     the last verifier passed). The Green Book says a parameter to set
     proceeds as if a missing Complete verifier had passed (4.4.5.3.7),
     and a suspension as if released when there are no verifiers
     (4.4.5.3.8); nothing is said for interlocks or windows: incomplete.
     Readings: (a) passed when the stage before it passes; (b) never
     reached; (c) passed at release. Recommendation: reject where it
     matters but for the two cases the Green Book gives; offer (a).
     **Decided 2026-12-18** (the review session's batch 4): reserved as
     incomplete 12, ``--resolve-open stage-without-verifier``, for an
     ``Interlock`` or an alarm suspension naming a stage with no
     verifier; the Green Book answers it only for a parameter to set
     (4.4.5.3.7, p. 4-178: assumed reached). Readings: ``reject``, the
     default; ``assumed``, reached when the stage before it is. No
     "never reached" reading. On main since #294, for the codec's
     report: ``reject`` refuses such a wait, and ``assumed`` reports the
     stage as given; #311 refuses an ``Interlock`` of a command without
     verifiers under ``reject`` too. Acting on it is phase 5's.

Batch U-5: verifier windows (U24-U29)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U24:

U24. An interlock when its command fails or a window times out (suite's
     interlock-on-failure). Readings: (a) released; (b) held until the
     program suspends it; (c) held for good. Recommendation: (b)
     default, (a) offered. **Decided 2026-12-18** (the review session's
     batch 4): reserved as undefined 120, ``--resolve-open
     interlock-on-failure``, for a command that fails or whose awaited
     stage's window closes (schema lines 2228-2250). Readings:
     ``reject``, the default; ``release-on-end``, released at any final
     outcome; ``hold``, held until an operator lifts it, only where the
     interlock is ``suspendable``. For ``verificationToWaitFor="failed"``:
     ``reject``, or released only by failure. Built in phase 5.

.. _U25:

U25. A window that closes without a pass (suite's end-on-timeout).
     Readings: (a) the stage times out and verification ends; (b) the
     stage times out and later stages are still watched.
     Recommendation: (a) default; offer (b). **Decided 2026-12-18**
     (the review session's batch 5): reserved as undefined 121, with
     two ``--resolve-open`` names. ``end-on-timeout``, a verifier's
     window closing without a pass (schema lines 1888-1890):
     ``reject``, the default; ``fails``, the command fails;
     ``stage-timed-out``, that stage times out and later ones are still
     checked; ``abandon``, later stages dropped. ``--match-implementation
     yamcs`` gives ``stage-timed-out``: Yamcs 5.14.2, run unmodified on
     a virtual clock, reports a Complete verifier's window closing as a
     timeout and then gives the command no final outcome at all
     (``XtceStaxReader.java`` lines 3811-3821 leave ``onTimeout`` unset
     for plain XTCE; ``CommandVerificationHandler.onVerifierFinished``
     ends a command only on a failure). That last part is not copied,
     since it silently loses the outcome: the processor still ends the
     command after its last stage. ``failed-verifier-end``, a ``FailedVerifier``
     passing (schema lines 2216-2218; see also `U31`_): ``reject``, the
     default; ``ends-all``, the rest cancelled; ``continue``, the others
     go on. The suite's failed-ends-checks candidate is folded in. Built
     in phase 4.
     A third name, ``failed-window-close``, a ``FailedVerifier``'s window
     closing without a pass, so that the failure it watches for was not
     seen (schema lines 2146-2152 and 2216; the user's Q-180-2 of
     2026-12-27): ``reject``, the default, refuses a meta-command with a
     ``FailedVerifier``; ``timeout-only`` reports the failed stage as
     timed out and ends nothing, as Yamcs 5.14.2 does
     (``CommandVerificationHandler.onVerifierFinished``);
     ``silent`` reports nothing of it. ``end-on-timeout`` doesn't apply
     to the failed stage. **Decided 2026-12-30**: reserved here and built
     in phase 4 with the other two, not in tcs-xtce before the
     processor, since ``reject`` alone would refuse every document with
     a ``FailedVerifier`` that tcs-xtce reads today.
     Yamcs 5.14.2 gives no ``CommandComplete`` after a timeout unless
     its ``yamcs.onTimeout`` ancillary data is set, and cancels the
     verifiers still pending when a command completes; the review
     session's candidate pending-at-completion, not yet put to the user,
     asks what this processor does with them.

.. _U26:

U26. ``timeLastVerifierPassed`` before any verifier has passed: the
     default of ``timeWindowIsRelativeTo`` (schema line 2152), so it
     applies to most first verifiers. Readings: (a) release; (b) the
     window never opens. Only (a) is reasonable; it is incomplete
     rather than open. Recommendation: classify as incomplete with (a)
     as the only reading, reject offered for strictness; the user
     decides the default, since reject would refuse most missions.
     **Decided 2026-12-18** (the review session's batch 5), together
     with `U27`_: reserved as undefined 122, ``--resolve-open
     window-origin``, for ``timeLastVerifierPassed`` when none has
     passed, when the stage before has no verifier, or when it is
     skipped by an ``ArgumentRestrictionList`` (schema line 2152; Green
     Book p. 4-177). Readings: ``reject``, the default; ``last-any``,
     the latest pass of any stage, release if none. Built in phase 4.

.. _U27:

U27. ``timeLastVerifierPassed`` when several have passed, or out of
     stage order (several Complete verifiers; a later stage passing
     first). Readings: (a) the latest pass in time; (b) the pass of the
     stage before in stage order. Recommendation: reject where they
     differ; offer (b). **Decided 2026-12-18** with `U26`_ as undefined
     122, ``window-origin``: reading (a), named ``last-any``, offered;
     (b), the previous stage only, dropped. A later stage passing before
     an earlier one is `U45`_.
     Yamcs 5.14.2 reads the window origin as the previous verifier in
     document order once it has passed, the first counting from
     release, and never schedules the next verifier when that one times
     out: the previous-only reading dropped here, and a lost outcome
     that is not to be copied. Whether ``--match-implementation yamcs``
     brings that reading back for Yamcs alone is for the user (the
     review session is asking). Yamcs also keeps only one verifier per
     stage name (``CommandVerificationHandler.java`` lines 143-150): the
     review session's pending candidates several-verifiers-per-stage
     and derived-verifier-override.

.. _U28:

U28. A window's bounds (suite's window-bounds). Whether
     ``timeToStopChecking`` counts from the same origin as
     ``timeToStartChecking`` or from the start: the Green Book's example
     (4.4.5.3.6.9) reads "starts to check 1 second after the command is
     released and continues checking for 10 seconds" for start PT1S and
     stop PT10S, which reads as a stop 11 s after release; the names
     suggest 10 s. And whether each end is inclusive. Readings: (a) both
     from the origin, closed; (b) stop from start; (c) half-open.
     Recommendation: reject a window with a start where (a) and (b)
     differ; offer (a) and (b); closed bounds by default.
     The review session's pending candidate window-bounds bears on this
     point, with Yamcs 5.14.2 evidence; not yet put to the user. Its
     other candidate, checkwindow-start-default (a window with no
     ``timeToStartChecking``), is listed on main since as undefined
     144, ``--resolve-open check-window-start``: ``reject``, the
     default; ``window-origin``, checking starting at the window's
     origin.

.. _U29:

U29. A condition already true when its window opens (suite's
     window-start-value). Readings: (a) passes at once, on the latest
     value; (b) passes only on a sample arriving in the window.
     Recommendation: (b) default, as the stricter; offer (a).
     The review session's pending candidate window-start-value, with
     Yamcs 5.14.2 evidence, is this point; not yet put to the user.

Batch U-6: verifier conditions (U30-U35)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U30:

U30. The ``FailedVerifier``'s time. The schema's annotation speaks of a
     ``timeToWait`` (lines 2218, 2462) that no element has. Readings:
     (a) its own ``CheckWindow``, as any verifier; (b) watched from
     release to the end of verification. Recommendation: (a) default;
     offer (b).

.. _U31:

U31. A Failed verifier and a Complete verifier both passing. Readings:
     (a) the first in time ends verification; (b) failure wins; (c)
     completion wins. Recommendation: (b) default, as the safer; offer
     (a).
     Yamcs 5.14.2 cancels verifiers still pending once a command
     completes (pending candidate pending-at-completion).

.. _U32:

U32. ``ParameterValueChange``'s baseline (gap 4). The Green Book
     (4.4.5.3.6.5) compares "the last recorded value" with the new one.
     Readings: (a) consecutive samples; (b) the value at the stage's
     start; (c) at the window's start. Recommendation: reject; offer
     (a) and (c). **Decided 2026-12-19** with `U33`_ as undefined 161
     (reserved as 145; main gave 145 to another point, so the next free
     number was taken, 2026-12-26), ``value-change-direction``: the
     baseline is ``at-release`` or ``at-window``; (a) consecutive
     samples is not offered. Waits for the processor.

.. _U33:

U33. ``ParameterValueChange``'s sign: the Green Book says the
     difference must be at least the ``Change`` value. Readings: (a)
     signed, a negative ``Change`` meaning a fall; (b) absolute.
     Recommendation: reject a negative ``Change``; offer (a) and (b).
     (The suite's change-sign; contradictory 27 is the alarm's.)
     **Decided 2026-12-19**: reserved as undefined 161 (first 145, see
     `U32`_), ``--resolve-open value-change-direction``: ``reject``,
     the default; ``decrease``, a
     negative ``Change`` meaning a fall; ``literal``, the signed
     difference compared as written; ``magnitude``, the absolute
     difference; with its baseline ``at-release`` or ``at-window``
     (`U32`_). Waits for the processor.

.. _U34:

U34. A ``ParameterValueChange`` whose parameter has no recorded value
     at its baseline. Readings: (a) no pass until one exists and then
     another sample; (b) the first sample becomes the baseline.
     Recommendation: (a).

.. _U35:

U35. When a ``ContextSignificance`` is evaluated (suite's C2): at issue,
     or at release after waiting on constraints. Readings: (a) at
     issue; (b) at release; (c) both, confirmation asked again when
     they differ. Recommendation: (c) default; offer (a).

Batch U-7: sending and setting (U36-U46)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U36:

U36. A transmission constraint with no ``timeOut`` (suite's
     constraint-no-timeout). The schema's default was removed (comment
     at line 2382). Readings: (a) fail at once if it holds; (b) wait
     indefinitely. Recommendation: (a) default; offer (b).
     Yamcs 5.14.2 reads a missing ``timeOut`` as 0, failing at once,
     which is (a); the review session's pending candidate
     constraint-no-timeout is this point. Its constraint-order (Yamcs
     checks a base's constraints first, against undefined 57's order in
     R20) is listed on main since as contradictory 90,
     ``--resolve-open sending-inheritance``: ``reject``, ``inherit`` and
     ``base-first``.

.. _U37:

U37. A ``ParameterToSet``'s ``Derivation``: which values it reads (those
     current when the stage passes) and whether the value set is an
     update that triggers algorithms and alarms (with `U4`_).
     Readings: (a) an update like any other; (b) set silently.
     Recommendation: (a); reject until chosen.

.. _U38:

U38. A ``ParameterToSet`` at a stage the command never reaches:
     (a) not set; (b) set at the end anyway. Recommendation: (a); the
     Green Book's case of no verifier is `U23`_. A parameter to set at
     the failed stage is listed on main as undefined 154
     (``set-on-failed``) and undefined 155 (``set-on-failed-unverified``).

.. _U39:

U39. ``suspendable``: who may suspend a constraint or interlock, and
     for how long. Readings: (a) the program, until it resumes it;
     (b) the program, for one command. Recommendation: (b) default,
     as the narrower; offer (a).

.. _U40:

U40. ``NextContainer`` on the commanding side (beyond where it sits,
     contradictory 18): what happens when the next command isn't the
     container named. Readings: (a) held, reported; (b) refused; (c)
     sent with a warning. Recommendation: (b) default; offer (a).

.. _U41:

U41. A ``CustomStream``'s ``DecodingAlgorithm`` outputs, which "may be
     used to set decoding quality parameters": when they are written
     (each frame, each change of lock) and whether they are updates.
     Readings: (a) each frame, as updates; (b) each frame, set
     silently. Recommendation: (a); reject until chosen.

.. _U42:

U42. When a parameter is set. Three sources differ: the
     ``ParameterToSet`` type's annotation says after "all verifications
     have passed" (schema line 2255); the list's says "after the command
     has been sent" (line 2280); ``setOnVerification`` names a stage,
     ``complete`` by default (line 2272; Green Book 4.4.5.3.7). Readings:
     (a) the stage ``setOnVerification`` names; (b) only once every
     verifier has passed; (c) when sent. Recommendation: reject where
     ``setOnVerification`` names a stage other than ``complete``; offer
     (a). (Raised by the review session, checked here against the
     schema.)
     Yamcs 5.14.2 ignores ``ParameterToSet``, so it gives no evidence.

.. _U43:

U43. What an ``ArgumentRestrictionList`` does. A verifier's and a
     transmission constraint's (schema lines 1941, 2372) are argument
     values that "manifest" the check, which applies to every command
     when the list is absent: the check applies only to a command sent
     with those values. The schema also defines an
     ``ArgumentRestrictionListType`` (line 1666) that no element uses,
     whose annotation speaks of values that "restrict a constraint from
     being realized", the opposite sense. Readings: (a) the check applies
     only when the arguments match; (b) it is skipped when they match.
     Recommendation: (a), the annotations of the elements actually used;
     the unused type is worth listing as an issue in the documents.
     (Raised by the review session, checked here.) **Decided
     2026-12-18** (the review session's batch 4): reserved as ambiguous
     102, ``--resolve-open argument-restriction``, for an
     ``ArgumentRestrictionList`` of several entries (schema lines 1941,
     2372): ``reject``, the default, refusing more than one entry;
     ``all``, the check applies when every entry matches. ``any``, when
     one does, was offered too until the user withdrew it on 2026-12-31
     (Q-ar-1): the list's type, shared with a meta-command's argument
     assignments (schema line 1341), narrows by every entry at once.
     An entry naming an argument a base meta-command fixed, or
     an array or aggregate argument, is refused unless a reading covers
     it. The unused ``ArgumentRestrictionListType`` (line 1666) is noted
     in the issue. Built in phases 4 and 5. A verifier, or a wait for a
     stage, that the values sent leave out is listed on main as
     undefined 156 and 157 (``verifier-restricted``).

.. _U44:

U44. How far an ``Interlock`` reaches: only the next command, or every
     command until it is released. The schema (line 2230) and the
     specification (XTCE 1.3 6.1.3.2.7, p. 15) differ from the Green
     Book (4.4.5.3.5, p. 4-173), whose example blocks all commands.
     **Decided 2026-12-18** (the review session's batch 4): reserved as
     contradictory 87, ``--resolve-open interlock-extent``. Readings:
     ``reject``, the default; ``next-only``; ``until-released``. Built
     in phase 5.
     Yamcs 5.14.2 ignores ``Interlock``, so it gives no evidence.

.. _U45:

U45. Stage order: a Complete verifier's condition true before Accepted
     has passed. The schema calls the verifier set unordered (lines
     2420-2422) while naming the stages in a processing order.
     **Decided 2026-12-18** (the review session's batch 5): reserved as
     undefined 123, ``--resolve-open stage-order``. Readings:
     ``reject``, the default; ``independent``, each stage in its own
     window; ``in-order``, a later stage counts only after the earlier
     passes. Built in phase 4.

.. _U46:

U46. A positive ``instance``, a value yet to come (gap 15; extends
     undefined 90, which refuses it under every reading). The schema's
     ``ParameterInstanceRefType`` (line 1035) makes a positive instance
     forward in time; the Green Book allows it without recommending it
     (3.4.4, p. 3-18) and gives an unexplained ``instance="1"`` in a
     comparison example (3.4.3.2.5); the specification's text is
     silent. Unsaid: forward from what (the packet, a window's start, an
     algorithm's trigger), for how long to wait, what happens when the
     value never comes, whether a trigger is held meanwhile, and how it
     relates to a ``CheckWindow``. Readings: (1) refuse, as now; (2) for
     algorithms and verifiers only, wait for the n-th later update after
     a reference point, in a table of pending waits sized at setup,
     timing out on the program's clock, the reference point a separate
     UAC choice; (3) later in the same packet under ``instance-zero:
     first-in-packet`` (contradictory 28), only for evaluation after
     decoding. Other implementations not checked. Recommendation (the
     dyn-streams agent's): keep refusing; reading (2) is the processor's
     to decide, here, with its reference point decided apart; note the
     Green Book example in undefined 90; list reading (3) rather than
     build it. **Undecided.**

Batch U-8: durations and derivations (U47-U51)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Raised by the dyn-durations agent (PR #249, 2026-12-19); none decided.

.. _U47:

U47. Calendar units -- years, months, days -- in a verifier's window, a
     constraint's ``timeOut`` or a ``suspenseTime``. Incomplete 4 (how
     long a day, a month and a year are) is read today by
     ``--resolve-open calendar-units``, ``reject`` by default with a
     ``mean`` reading, for time types; ``model::Duration`` keeps these
     as parts with no length. Readings: (a) apply ``calendar-units``
     here too; (b) keep them as parts with no length, refused where a
     length is needed. Recommendation: (a), with a stricter default for
     windows. Also for review, the agent's own choice: digits past
     nanoseconds that aren't zero are refused, not rounded.

.. _U48:

U48. A negative duration in ``timeToStartChecking``,
     ``timeToStopChecking``, ``timeOut`` or ``suspenseTime``:
     ``xs:duration`` allows a sign; XTCE doesn't say what a negative
     window or wait means. A new issue. Readings: ``reject``, the
     default; ``as-given``. Recommendation: as the readings.

.. _U49:

U49. An empty window: ``timeToStartChecking`` later than
     ``timeToStopChecking``. Listed with `U48`_. Readings: ``reject``,
     the default; the window never opens, the stage timing out at its
     stop. Recommendation: reject.

.. _U50:

U50. ``ThisParameterOperand`` in a ``ParameterToSet``'s ``Derivation``,
     when the parameter has no current value (beyond ambiguous 5 and
     `U6`_, which is the algorithms' case). Readings: (a) refused, the
     setting not made and reported; (b) its ``initialValue``, refused
     without one. Recommendation: reject by default; offer (b), as `U6`_
     chose for algorithms.

.. _U51:

U51. An ``ArgumentInstanceRefOperand`` in a ``Derivation``: the
     argument's raw or engineering value, which XTCE doesn't say.
     Readings: ``reject``, the default; (a) engineering; (b) raw.
     Recommendation: reject by default; offer both.

Batch U-9: rulings of 2026-12-19 with no earlier point (U52-U58)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Decided on 2026-12-19 by the user, through the review session's
batches 7, 8, 6.4 and 9.1-9.4; each has ``reject`` as its default.

.. _U52:

U52. An ``OnContainerUpdateTrigger`` naming an abstract container:
     whether a packet of a container derived from it fires the trigger.
     **Decided:** ambiguous 105, ``--resolve-open
     trigger-abstract-container``: ``reject``; ``derived-too``;
     ``exact``. Acts in today's codec within a packet (#261).

.. _U53:

U53. When an alarm is evaluated again: on its own parameter's update
     only, on an update of any value it names (a context, an input), or
     on any value of the same packet. **Decided:** incomplete 17,
     ``--resolve-open alarm-reevaluation``: ``reject``; ``own-update``;
     ``any-named``; ``same-packet``. ``same-packet`` and ``own-update``
     act in today's codec, ``own-update`` reading the current value
     table; both cover ``ValidityCondition``\s too, and ``same-packet``
     reads nothing from the table (#358); ``any-named``,
     judging the alarm again on an update of a value it reads, needs the
     processor.

.. _U54:

U54. A ``MathOperation``'s stack at the end: too few operands, or more
     than one value left. **Decided:** undefined 131, ``--resolve-open
     stack-result``: an underflow is refused, with no reading; a
     leftover is ``reject`` or ``top`` (the top value taken). Acts in
     today's codec (#261), and so in algorithms and ``Derivation``\s run
     by the processor.

.. _U55:

U55. An enumeration alarm naming a label its type doesn't have.
     **Decided:** undefined 132, ``--resolve-open enum-alarm-label``:
     ``reject``; ``never-matches``. Not built: listed by this branch, and
     planned in the manual's "Not planned" list
     (``planned-undefined-132``); the codec doesn't act on it yet.

.. _U56:

U56. A change alarm's span in samples: whether the change is the total
     over the span, the change per sample, or the samples taken one in
     every span (with contradictory 71). **Decided:** contradictory 88
     (PR #210; reserved first as undefined 133, now unused),
     ``--resolve-open change-sample-span``: ``reject``; ``total``;
     ``per-sample``, the change over the span divided by its *N*
     samples; ``decimate``. Acts in today's codec (#210) with
     ``total`` and ``per-sample``.

.. _U57:

U57. The base of a percentage change. **Decided:** incomplete 22. The
     base is the earlier sample, by the standard definition of a
     percentage change, (R - Q)/Q for a change from Q to R. Two
     ``--resolve-open`` names read what stays open: for a base of 0,
     ``percent-change-baseline-zero``, ``reject``, ``error``,
     ``no-alarm`` or ``infinite``; for a negative base,
     ``percent-change-baseline-negative``, ``reject``, ``absolute`` or
     ``signed`` (see the manual's incomplete 22 for each). Acts in
     today's codec.

.. _U58:

U58. The units of a change per second's ranges. **Decided:**
     undefined 136, ``--resolve-open change-rate-units``: ``reject``;
     ``units-per-second``; ``seconds-per-unit``; ``dimensionless``.
     Not built: listed by this branch and planned in the manual
     (``planned-undefined-136``); the codec doesn't act on it yet.

Batch U-10: rulings of 2026-12-19, batches 2, 3.2 and 6 (U59-U61)
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

.. _U59:

U59. A verifier's ``CheckWindowAlgorithms``: its ``StartCheck`` and
     ``StopTime`` algorithms give values, but nothing says in what unit
     or from what origin they count. **Decided 2026-12-19:** undefined
     189 (reserved as 144, then 162; main gave 144 to a check window
     without ``timeToStartChecking`` and 162 to a path to an argument in
     XTCE 1.2, so the next free number was taken each time, 2026-12-26
     and 2026-12-30), ``--resolve-open check-window-algorithms``,
     ``reject`` only:
     no reading names a unit and an origin. Refused by the processor.

.. _U60:

U60. What ``perContainerUpdate`` in a ``RateInStream`` or
     ``DefaultRateInStream`` counts (Green Book 4.3.4.5, p. 4-135).
     **Decided 2026-12-19** (low priority): undefined 138,
     ``--resolve-open rate-in-stream-basis``: ``reject``;
     ``stream-frame``, per update of the stream's frame container;
     ``any-in-stream``; ``parent``; a missing minimum or maximum is no
     bound. Listed on main and planned, all of it waiting for the
     processor: until then a rate in stream is read and ignored, of
     either basis. The processor's part is the rate it reads to size a
     ``spanOfInterestInSeconds`` history (`Limits`_, decision 5) and any
     report of a rate outside its bounds.

.. _U61:

U61. What ``badFramesToAutoInvert`` counts while a stream searches for
     its sync pattern, and whether a later loss of lock undoes the
     inversion. **Decided 2026-12-19:** undefined 139, which main
     numbers ambiguous 114 (undefined 139 now unused),
     ``--resolve-open auto-invert-count``: ``reject``;
     ``bits-searched``; ``failed-verify``; and ``keep`` or ``revert``.
     The codec's part, the count, acts on main with ``reject``,
     ``bits-searched`` and ``failed-verify``; ``keep`` and ``revert``
     are not on main. The processor's part is keeping or reverting the
     inversion across a loss of lock over time, and reporting it.

Batch U-11: rulings of 2026-12-30 (U62-U64)
-------------------------------------------

Since #363, a program's function -- a criterion, a ``CustomAlarm``, a
checksum, a decoding or invert algorithm -- can say it can't answer, and
the codec reports that as an error naming it rather than making up an
answer. These points say what the processor does when such a function
fails over time.

.. _U62:

U62. A verifier's ``CustomAlgorithm`` that can't answer while its window
     is open. XTCE defines a stage's outcome only by its test coming out
     true in the window (schema 1.3 line 1892); nothing covers a test
     that gives no answer: undefined 190. **Decided 2026-12-30:**
     ``--resolve-open verifier-no-answer``: ``reject``, the default,
     reports an error event naming the command, the stage, the algorithm
     and the setting, and leaves the stage pending, tried again at its
     next input; it passes on a later true and otherwise times out when
     the window closes, as undefined 121 reads that. A
     ``FailedVerifier`` that can't answer doesn't fail the command.
     Yamcs 5.14.2 (``AlgorithmVerifier.algorithmRun``) also leaves the
     stage pending, but reports nothing and stops calling the algorithm
     after 10 failures.

.. _U63:

U63. An algorithm run by a trigger that can't answer.
     **Decided 2026-12-30**, in three parts:

     - The output function gains a third answer beside outputs and
       "none": "can't answer" (``AlgorithmFailed``, naming the
       algorithm), in Rust, C and Python; "none" keeps its meaning.
       A design choice.
     - The step carries on with its other work, reports an error event
       naming the algorithm, the trigger and the time, and returns
       ``Ok``. A design choice.
     - What the outputs hold is undefined 191 (schema 1.3 line 2721
       says only that they "will be updated"): ``--resolve-open
       algorithm-no-answer``: ``reject``, the default, marks each output
       as failed at that time in the current value table, with no new
       value and its last good value kept in its history; whatever reads
       it then has no value, as undefined 129's options say, and no
       update trigger fires. Yamcs 5.14.2 keeps the last values
       (``AlgorithmExecutionContext.process``).

.. _U64:

U64. A ``CustomAlarm`` while its parameter's alarms are suspended
     (``ParameterToSuspendAlarmsOn``). The specification (6.1.3.2.6)
     and schema (line 2290) say the alarms are suspended, not whether
     they are checked; the Green Book settles it: "alarm checking ...
     is suspended" (660.1-G-2, 4.4.5.3.8, p. 4-178). **Decided
     2026-12-30:** the processor doesn't check a parameter's alarms
     while they are suspended, so a ``CustomAlarm``'s function isn't
     called then and can't fail; afterwards alarms are judged as `U21`_
     reads the suspension's end, and a failure then is an ordinary
     ``AlarmFailed``. No option is needed. It drops `U18`_'s reading
     (a). Yamcs 5.14.2 has neither feature.

Testing
=======

The conformance suite
---------------------

The suite's plan for dynamic behaviour adds a ``timeline`` case: events
at times from a fixed epoch (packets, commands, operator settings, the
clock), and observations (stage results, sends, holds, alarms, derived
values, values set) at times. The adapters -- a main program in each
language that joins the suite's runner to tcs-xtce -- belong to
tcs-xtce-cts, not to tcs-xtce (settled 2026-12-18), and hold no XTCE
logic: the processor, in tcs-xtce's run-time support, holds all of it.
With the processor, an adapter answers a ``timeline`` request by:

1. making a ``Processor`` with the case's readings as
   ``--resolve-open`` values;
2. for each event in time order, calling ``advance`` to each deadline
   before it, then the input (``packet``, ``issue``, ``released``,
   ``set``), with the event's time on a virtual clock;
3. calling ``advance`` at each tick the runner adds;
4. writing each event the processor reports, with its time, as the
   adapter's events.

It holds no XTCE meaning of its own, so the suite tests tcs-xtce's
machinery, as gap list's preamble asks. A behaviour not yet built is
refused as not implemented, which the suite counts as a gap, not a
failure.

tcs-xtce's own tests
--------------------

- **Each evaluator alone** (option (a)3): conditions, windows, algorithm
  runs, alarm state with suspension, against hand-made values.
- **Each machine on a virtual clock**: the processor's own test harness
  feeds timelines in Rust, with the expected events; every UAC reading
  has a timeline where it differs from the others, and the refusal of
  each default.
- **Determinism**: a timeline run twice gives the same events; a run
  split at any point (state kept) gives the same events as one run.
- **No allocation**: as the run-time codec's check, a counting
  allocator over every step after ``Processor::new``.
- **Limits**: ``Busy`` and ``HistoryFull`` at their limits, each naming
  it.
- **The bridges**: the same timelines through C, C++ and Python, as the
  run-time codec's are checked in each language.
- **Agreement**: the demo mission gains an ``Actions`` space system,
  with an algorithm chain, a periodic trigger, a command with every
  stage, a constraint, an interlock, a parameter to set and a
  suspension; its timelines are the examples in the manual.
- **Send and Sync**: a compile-time assertion.

Each fault found gets a test that fails without its fix, as always.

Phases
======

Rough sizes, a guess from the run-time codec's history and the gap
list's size; each phase a pull request or a few:

.. list-table::
   :header-rows: 1
   :widths: 6 64 30

   * - #
     - Phase
     - Size
   * - 0
     - Move the manual's "Not planned" items to "Not implemented",
       each naming its phase (decided 2026-12-18, a change of its own);
       the five listed issues' readings. (Merging the alarm state, first
       planned here, was done by #210.)
     - 3 days
   * - 1
     - The crate, ``Limits``, ``packet``, ``advance``,
       ``next_deadline``; condition evaluator; bridge skeletons in C,
       C++ and Python. ``Time`` and the values with history left this
       phase for the current value table, a phase before it (the CVT
       design's phases), much of it built; this phase builds on it.
     - 1.5 weeks
   * - 2
     - Algorithms across packets: mission-wide binding, dependency
       order, triggers, periodic timers, ``triggerRate``,
       ``ThisParameterOperand``, outputs as updates (R1-R6; gaps 10,
       11).
     - 2 weeks
   * - 3
     - Values from other packets: what the current value table leaves
       to the processor -- alarms judged again on an update of a value
       they read (`U53`_), ``spanOfInterestInSeconds`` (R7), the
       processor's own records in the table (R9-R11); the contexts,
       calibrators, validity and instances the table gives the codec
       are built (gap 12).
     - 1.5 weeks
   * - 4
     - Command verification: stages, windows, conditions,
       ``ParameterValueChange``, ``ContainerRef``, ending (R14-R18; gaps
       1, 3, 4, 5).
     - 3 weeks
   * - 5
     - The gate and its consequences: constraints, significance,
       interlocks, parameters to set, alarm suspension (R19-R25; gaps
       6-9).
     - 2 weeks
   * - 6
     - ``CustomStream`` outputs, ``NextContainer`` (R12, R13).
     - 1 week
   * - 7
     - Generated code, per decision 8: option 2's adapter.
     - 1 week
   * - 8
     - The manual: the processor's chapter, examples; with
       tcs-xtce-cts, the adapters' ``timeline`` request.
     - 1 week

Total: about 13 weeks of work, a guess, with phases 2 and 3 able to run
beside 4 and 5 once phase 1 is in, which brings it to about 8 to 9
weeks elapsed. The UAC points of each phase must be decided before it
starts; deciding them in their batches ahead of time keeps the phases
from waiting.

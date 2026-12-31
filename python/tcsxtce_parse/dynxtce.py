"""The run-time codec: reads XTCE documents while a program runs and packs
and unpacks their packets, with no code generated for them.

This is the Rust codec, ``tcsxtce_parse::dynxtce``, through the extension
module ``tcsxtce_parse._native``; it does nothing the Rust codec
doesn't.  See docs/runtime-codec-design.rst.

    # The demo mission reaches points XTCE leaves open, which tcs-xtce
    # rejects by default; it is read as tcs-xtce 0 read them by default,
    # its checksum fields not of whole bytes as their raw bits, and its
    # inverted stream as inverted in its levels, which tcs-xtce 0 did too.
    m = Mission([open("demo.xtce", "rb").read()],
                resolve_open=["all:tcsxtce-0", "check-field:raw-bits",
                              "invert-target:levels"])
    root = m.container(m.top, "/Demo/CCSDSPacket")
    scratch, store = m.scratch(), m.store()
    node = m.unpack(root, packet, scratch)
    store.commit(scratch)
    store.get(m.parameter(m.top, "/Demo/SeqCount"))     # 42
    m.pack(node, store)                                 # the bytes again

Values are Python's own: ``int`` (integers of any width), ``float`` (a
time is its seconds), ``bool``, ``str`` and ``bytes``.  An enumeration's
value is its label, a ``str``, as ``Store.get`` and ``Mission.decode``
give it; ``Store.set`` and ``Mission.encode`` take its label or its
number, and ``Store.get_raw`` gives its number.  A value with no label
raises ``PacketError``.  A boolean's raw value is what its encoding holds:
an ``int``, 0 or 1, or its ``str`` for a boolean held as text.  A
calibrated value or a time set with ``Store.set``, or holding its
initialValue, has no raw value until a packet holding it is unpacked
into the store or ``Store.set_raw`` gives it one: ``Store.get_raw``
gives ``NOT_YET_ENCODED``, which is false, as ``None`` is for a slot
nothing has set, and isn't an error.

A current value table (CVT) holds the latest value of every slot, with
what recorded it and when, for conditions that read a parameter the
packet doesn't hold (see docs/cvt-design.rst).  ``Mission.cvt()`` makes
one; ``Mission.unpack_with``, ``classify_with``, ``measure_with`` and
``pack_with`` read it as ``unpack``, ``classify``, ``measure`` and
``pack`` do the packet, each taking the table after the data or store;
``Cvt.commit(scratch, time)`` records a packet's values, with a time in
the nanoseconds from an epoch the program chooses; and
``Cvt.set(slot, value, time, origin="operator")`` records a value the
program gives, ``origin="data_source"`` for a parameter marked
``readOnly``.  ``Cvt.entry(slot)`` gives an ``Entry``, with ``value``,
``raw``, ``state`` (``"unset"``, ``"initial"`` or ``"recorded"``),
``origin`` (``"packet"``, ``"data_source"``, ``"operator"``,
``"restore"`` or ``None``), ``node`` (a packet's container), ``time``,
``validity`` and ``sequence``; ``Cvt.earlier(slot, back)`` gives a value
before the latest, which a negative instance reads.  ``Cvt.save()``
gives the table's persistent values as bytes, and
``Mission.cvt_restored(save)`` makes a table from them.  A refusal raises
``SetError`` for a value a set can't give, ``PacketError`` (or
``UnsupportedError``) for a packet a commit refuses, and ``ValueError``
otherwise.

    cvt = m.cvt()
    m.unpack_with(node, packet, cvt, scratch)
    cvt.commit(scratch, time_ns)
    cvt.entry(m.parameter(m.top, "/Demo/SeqCount")).value

``Mission(docs, resolve_open=["overlap:runtime-error"])`` resolves what XTCE
leaves undefined, incomplete, ambiguous or contradictory as the parser's
``--resolve-open`` does, and ``Mission(docs,
match_implementation=["element-namespace:yamcs"])`` copies another
implementation's departures from XTCE as its ``--match-implementation``
does.  ``Mission(docs, allow_behaviour=["alarms"])`` takes the kinds of
behaviour its ``--allow-behaviour`` takes, and refuses the same values;
the bridge is built with behaviour, so every kind is evaluated whatever
the list holds.

``Mission(docs, names=["sat.xtce"])`` gives each document the name
messages give it, such as its file's path, one for each document in the
same order; without it they are ``document 1``, ``document 2`` and so on.
A mission that can't be read raises ``InvalidError`` for an issue in the
documents, or ``ValueError`` otherwise, each carrying where its first
issue is -- ``document`` (its place in the order given, from 0), ``name``,
``line`` and ``column`` (from 1, counted in characters), each ``None``
where it isn't known -- and ``issues``, a list of every ``Issue``, each
with those attributes and its ``message``, without where.  ``str()`` of
either gives it as ``NAME: LINE:COLUMN: MESSAGE``, or
``NAME: LINE: MESSAGE`` where only the line is known.

    try:
        Mission([text], names=["sat.xtce"])
    except InvalidError as e:
        for i in e.issues:
            print(i.name, i.line, i.column, i.message)

``Mission(docs, leap_seconds=text)`` converts the dates and times
written for times counted from the TAI, GPS or J2000 epochs with the
leap seconds of ``text``, a ``leap-seconds.list`` as the IERS, NIST and
IANA publish it, rather than the table built in, as the parser's
``--leap-seconds`` does.

``Mission(docs, schema_dir=path)`` looks for OMG's XTCE 1.3 schema,
which every document is checked against before it is read, first in the
directory ``path``, as ``xtce-1.3.xsd``, as the parser's ``--schema-dir``
does; without it, it is looked for in the user's data directory and a
checkout's ``references/`` (see "Finding OMG's schema" in the manual).

``Mission(docs, dynamic_allocations=True)`` lets the core codec allocate
for string and binary values with no largest size of their own, which
then start empty and grow; without it they have room for the maximum
field size from the start.  The option governs the core codec only: this
bridge makes Python objects on every call, so it is never free of
allocation, and programs that must not allocate once set up use the Rust
or C interface.

A program can also hold values of its own of a ParameterType:
``Mission.parameter_type`` looks one up by its own path, and
``Mission.encode`` and ``Mission.decode`` turn a list of its scalars,
as ``Mission.value_types`` lists them, into bytes and back:

    t = m.parameter_type(m.top, "/Demo/ProbesType")
    m.encode(t, [1, 2, 3, 4, 5, 6])                     # b"\x124V"
    m.decode(t, b"\x124V")                              # ([1, ..., 6], 3)

Each call makes the storage it needs, unless it is given storage
``Mission.value_space`` made for the type, which may be reused, by
several threads at once, one call at a time:

    space = m.value_space(t)
    m.decode(t, b"\x124V", space=space)                 # ([1, ..., 6], 3)

``Mission.set_algorithm`` supplies a function for one of the algorithms
``Mission.algorithms`` lists, of the kind it gives:

- ``criterion``: ``f(**inputs) -> bool | None``; ``None``, saying it
  can't say whether the criterion holds, is ``PacketError``
  ``CriterionFailed``, naming the algorithm, from the call that tested
  it, never a false
- ``algorithm``: ``f(**inputs) -> list[float] | None``
- ``alarm``: ``f(**inputs) -> int | None``, 0 (normal) to 5 (severe);
  ``None``, saying it can't give a level, is ``PacketError``
  ``AlarmFailed``, and a level above 5 ``AlarmLevel``, each naming the
  value and the algorithm (an integer below 0 or above 255 is a
  ``ValueError``)
- ``checksum``: ``f(data, start_bit, end_bit) -> int | None``; ``None``,
  saying it can't compute the checksum, is ``PacketError``
  ``ChecksumFailed``, naming the field and the algorithm
- ``binary_from``: ``f(data) -> (bytes_taken, decoded) | None``
- ``binary_to``: ``f(data) -> encoded | None``
- ``time_from``: ``f(data) -> (bytes_taken, seconds) | None``
- ``time_to``: ``f(seconds) -> encoded | None``
- ``stream_decode``: ``f(data) -> bytes | list[bytes] | None``; ``None``,
  saying it can't decode the bytes, stops the stream: ``Deframer.push``
  raises ``PacketError`` ``DecodeFailed``, naming the stream and the
  algorithm
- ``bit_invert``: ``f(bit) -> int | None``, given a decoded bit under
  ``--resolve-open invert-target:decoded-bits``, or a level of the line,
  before the levels are decoded, under ``levels``, and answering 0 or 1;
  ``None``, or any other answer, stops the stream: ``Deframer.push``
  raises ``PacketError``, naming the stream and the algorithm (an
  integer below 0 or above 255 is a ``ValueError``)

where ``data`` is bytes, and each input is given as a keyword argument:
its name in snake case, as the code tcs-xtce generates names it
(``HkA`` is ``hk_a``).  An input is what the packet holds: an ``int``,
``float``, ``bool``, ``str`` or ``bytes``, an enumeration's label, a
time's seconds, a ``list`` for an array and a ``dict`` by member name for
an aggregate; a Constant is its text, a ``str``; and an input that is
absent is ``None``.  A transform's function that returns ``None`` means
the data doesn't decode or encode; that of a criterion, an alarm, a
checksum or a stream's DecodingAlgorithm that returns ``None`` says it
can't answer, which is an error, as above.  A value whose alarm fails
has no level, while the others are still judged: ``Mission.alarms``,
``Mission.set_alarms`` and ``Mission.monitor_alarms`` raise the first
such error once all are judged, its attribute ``levels`` holding what
they would have returned.  An exception a function raises is raised from
the call of the codec that called it, and a stream (``Deframer.push``) or
an alarm monitor (``Mission.monitor_alarms``) that call was updating is
left as it was before the call.  A function supplied replaces the one
before it for every scratch and store of the mission:
``Mission.alarms``, ``Mission.monitor_alarms``, ``Mission.validity``,
``Mission.derived`` and ``Mission.set_alarms`` call the function in force
when they are called, even for a packet unpacked, or values set, before
it was supplied.

``Mission.verifiers(node)``, ``Mission.significance(node)``,
``Mission.default_significance(node)``,
``Mission.default_significances(node)``, ``Mission.constraints(node)``,
``Mission.interlock(node)``, ``Mission.parameters_to_set(node)`` and
``Mission.alarm_suspensions(node)`` give a meta-command's verifiers,
significances in force (the Element Description's Table 4-20: the
meta-command's own DefaultSignificance, else its nearest base's, then each
ContextSignificance, its own first and then each base's;
``default_significances`` a ``list`` of the one that holds when no
context's does, or none), transmission constraints, Interlock (``None`` when it
has none), parameters to set and alarm suspensions as data, which tcs-xtce
checks and doesn't evaluate.  Each is a ``dict`` keyed by the Rust
codec's field names:

- a verifier: ``stage`` (``"Accepted"`` and so on), ``name``, ``by`` (the
  meta-command that gives it), ``condition``, ``window``, ``arguments``
  (a list of ``(argument, value)``), ``returns`` and ``percent``, these
  two ``None`` when not given;
- a significance: ``by``, ``context`` (a condition, or ``None`` for a
  default), ``reason`` (``None`` when not given, ``""`` when given
  empty), ``level`` (``"normal"`` and so on), ``at_risk`` and
  ``confirm_required`` (whether sending the command waits for someone
  to confirm it, as ``--resolve-open significance-confirm`` reads it);
- a transmission constraint: ``by``, ``condition``, ``arguments`` (a
  list of ``(argument, value)``), ``time_out`` (``None`` when not given),
  ``suspendable``, ``time_out_duration`` (a duration, ``None`` when
  not given) and ``send_when_true`` (whether the command is held until
  the condition is true, rather than while it is, as ``--resolve-open
  constraint-sense`` reads it);
- an Interlock: ``by``, ``scope``, ``wait_for`` (``"complete"`` and so
  on, as the schema's VerifierEnumerationType names them), ``percent``
  (``None`` when not given) and ``suspendable``;
- a parameter to set: ``by``, ``parameter``, ``value``, ``set_on`` (a
  stage, as ``wait_for`` is), ``failed_when``: for a ``set_on`` of
  ``"failed"``, when it is made, as ``--resolve-open set-on-failed`` and
  ``set-on-failed-unverified`` read it, ``"failed-verifier"`` (when the
  command's FailedVerifier passes), ``"any-failure"`` (reserved for a
  reading not yet built), ``"never"`` or ``"at-release"`` (at the
  command's release, and not again if it then fails); ``None`` for any
  other ``set_on``; and ``check_alarm`` (whether the program is to check
  the parameter's alarm when it sets the value, as ``--resolve-open
  command-alarm-check`` reads XTCE, undefined 153);
- an alarm suspension: ``by``, ``parameter``, ``time``, ``trigger_on``
  (a stage, as ``wait_for`` is) and ``time_duration`` (a duration);
- a parameter read: ``parameter``, ``path``, ``instance`` and
  ``calibrated``;
- a condition, by its ``kind``: ``compare``, with ``left``, ``op`` and
  ``right`` (``{"kind": "value", "value": ...}`` or ``{"kind":
  "parameter", "parameter": ...}``); ``all`` or ``any``, with
  ``conditions``; ``container``, with ``name``; ``algorithm``, with
  ``name`` and ``inputs``; and ``change``, with ``parameter`` and
  ``delta``;
- a window, by its ``kind``: ``times``, with ``start`` (``None`` when not
  given), ``stop`` and ``relative_to``, and ``start_duration`` (``None``
  when not given) and ``stop_duration``, the times read; or
  ``algorithms``, with ``start`` and ``stop``, the algorithms' names, and
  ``start_inputs`` and ``stop_inputs``;
- a duration, an ``xs:duration`` read into its parts, each an ``int``:
  ``negative`` (a ``bool``), ``years``, ``months``, ``days``, ``hours``,
  ``minutes``, ``seconds`` and ``nanoseconds`` (its seconds' fraction),
  and ``fixed_nanoseconds``, its length, negative for a negative
  duration, or ``None`` where it has years, months or days, whose length
  XTCE leaves open (incomplete 4); the text as written is the key
  without ``_duration``;
- an algorithm's input, one of a list in its InputSet's order, by its
  ``kind``, each with a ``name`` (its inputName, else the parameter's
  name, or a Constant's constantName): ``parameter``, with
  ``parameter``, a parameter read; or ``constant``, with ``value``, as
  written;
- a percentage, by its ``kind``: ``fixed``, with ``value``; or
  ``parameter``, with ``parameter``, ``slope`` and ``intercept``;
- a parameter to set's value, by its ``kind``: ``value``, with ``value``,
  the NewValue as written; or ``derivation``, with ``postfix``, the list
  of its items in postfix order;
- an item of a derivation, by its ``kind``: ``value``, with ``value``;
  ``this``, the value of the parameter being set; ``operator``, with
  ``operator`` (``"+"`` and so on); ``parameter``, with ``parameter``;
  or ``argument``, with ``argument``, the argument's name.

``Mission.block(base, path)`` looks a BlockMetaCommand up, as
``Mission.meta_command`` looks a meta-command up, giving a ``Block``;
``Mission.block_path(block)`` gives its path, and
``Mission.block_steps(block)`` its steps, in the order they are sent,
each a ``dict``: ``command``, the ``Node`` of the meta-command it sends
(a MetaCommandRef it names followed to the meta-command it imports), and
``arguments``, the argument values the step gives of its own, a list of
``(argument, value)``.  Sending them is the application's;
``Mission.pack_block(block)`` packs them, as a list of packets: one for
each step under ``--resolve-open block-packets:per-step``, one joining
them under ``block-packets:joined``.

``Mission.units(slot)`` gives the Units of the UnitSet of a slot's type
(for a member or element, its own type's), in document order, as
inherited from a base type as ``--resolve-open base-type-merge`` reads it
(contradictory 9); none for a type with no UnitSet or a time.  Each is a
``dict``: ``text``, the Unit's content as written; ``power``, a
``float``, 1.0 when not given; ``factor``, a ``str`` as written, ``"1"``
when not given; ``form``, ``"calibrated"`` (when not given),
``"uncalibrated"`` or ``"raw"``; and ``description``, ``None`` when not
given.  Further properties of items will come as further methods, and
further fields of them as further keys.

    m.units(m.parameter(m.top, "/Demo/Temperature"))
    # [{"text": "degC", "power": 1.0, "factor": "1",
    #   "form": "calibrated", "description": None}]

``Mission.space_system_info(space)`` gives what a SpaceSystem says of
itself, with the XTCE 1.3 schema's defaults for what it leaves out: a
``dict`` of ``classification``, its Header's (``"NotClassified"`` where
the Header leaves it out; ``None`` where it has no Header, to which the
default belongs), ``system_type`` (``"asset"``, ``"assetGroup"``,
``"assetComponent"`` or ``"unknown"``, when not given) and
``asset_type`` (``"unknown"`` when not given); ``None`` for
``Mission.top``, which is no SpaceSystem of the documents.

``Mission.item(base, kind, path)`` looks a named item up, as the other
lookups do, giving an ``Item``; ``kind`` is one of ``"Algorithm"``,
``"Argument"`` (its path a meta-command's followed by its name),
``"ArgumentType"``, ``"BlockMetaCommand"``, ``"CommandContainer"``,
``"Container"``, ``"Member"`` (its path an aggregate type's followed by
its name), ``"Message"``, ``"MetaCommand"``, ``"Parameter"``,
``"ParameterType"``, ``"Service"``, ``"SpaceSystem"`` and ``"Stream"``.
``Mission.ancillary_data(item)`` gives the AncillaryData of its
AncillaryDataSet in document order (a type's as inherited from its base
type, as ``--resolve-open base-type-merge`` reads it; a container's,
command container's or meta-command's its own and then each base's,
nearest first, incomplete 33), each a ``dict``:
``name``, ``value`` (its text, as written), ``mime_type``
(``"text/plain"`` when not given) and ``href`` (``None`` when not
given).  ``Mission.parameter_properties(item)`` gives a parameter's
ParameterProperties, a ``dict`` of ``data_source`` (``None`` when not
given, which has no default; else as the schema spells it, such as
``"telemetered"``), ``read_only`` (``False`` when not given) and
``persistence`` (``True`` when not given), or ``None`` where the
parameter gives none; ``Mission.algorithm_info(item)`` an algorithm's,
a ``dict`` of ``thread`` (``False`` when not given, ``None`` for a
MathAlgorithm) and ``text``, ``None`` without an AlgorithmText, else a
``dict`` of its ``language`` (``"pseudo"`` when not given) and
``text``.  Each raises ``ValueError`` for an item of another kind.

``Mission.integer_size(slot)`` gives the own ``sizeInBits`` of a slot's
integer type (32 when not given), not its encoding's; and
``Mission.character_width(slot)`` a string type's ``characterWidth`` in
bits, or ``"unicode"`` where the type gives none, as the Green Book
says such a type holds every character of Unicode (incomplete 32).
Each raises ``ValueError`` for a slot of another kind of type.

    m.integer_size(m.parameter(m.top, "/Demo/ScienceCount"))
    # 64

``Mission.container_checks(node)`` gives the checks a container's
BinaryEncoding gives in its ErrorDetectCorrect -- the container's own,
or a meta-command's CommandContainer's, not its bases' -- in document
order, as written with the schema's defaults filled in, whether or not
they are computed and verified: under ``--resolve-open
check-location:ignore`` a check with no parameterRef is kept here, only
unused (undefined 104).  Each is a ``dict``: ``algorithm`` (the
element's name: ``"Checksum"``, ``"CRC"``, ``"XOR"`` or ``"Parity"``),
``checksum`` (a Checksum's name as the schema spells it, such as
``"sum8"``; ``None`` for another kind), ``reference`` (``"start"``, the
default, or ``"end"``), ``reflect_data`` and ``reflect_remainder`` (a
CRC's, ``False`` when not given; ``None`` for another kind) and
``parameter`` (the slot of the parameter its parameterRef names, or
``None``).

``Mission.included_assignments(node)`` gives the values that the
ArgumentAssignments of the containers a meta-command includes assign, one
for each copy of each argument assigned, in the order of its entries, as
``--resolve-open included-assignment`` reads them (undefined 39).  Each
is a ``dict``: ``argument`` (its name through the includes, as messages
name it, such as ``"LimitsContainer[1].LimitKind"``), ``by`` (the
meta-command whose assignment it is), ``value`` (the argumentValue, as
written), ``set_by`` and ``slot``.  ``set_by`` is ``"application"`` for
a value in a conditional or repeated copy under ``checked``: a field the
application sets, in ``slot``, which encoding checks against the value;
and ``"codec"`` under ``fixed``, and for a plain copy's under every
reading: encoding writes the value and decoding checks it, and ``slot``
is ``None``.

    m.included_assignments(m.meta_command(m.top, "/Demo/SetLimits"))[1]
    # {"argument": "LimitsContainer[1].LimitKind", "by": "/Demo/Limits",
    #  "value": "7", "set_by": "application", "slot": Slot(...)}

``Mission.format(type_or_slot, value)`` shows an int or a float as text,
as the type's ``ToString`` ``NumberFormat`` asks, with the
``--resolve-open`` readings of NumberFormat the mission was read with
(incomplete 11 and the issues after it).
It raises ``ValueError`` for a type without a ``ToString``,
``TypeError`` for a value that isn't an int or a float, and
``PacketError`` where the format can't show the value.
"""

from ._native import dynxtce as _dynxtce

Mission = _dynxtce.Mission
Store = _dynxtce.Store
Scratch = _dynxtce.Scratch
Cvt = _dynxtce.Cvt
Entry = _dynxtce.Entry
Monitor = _dynxtce.Monitor
Deframer = _dynxtce.Deframer
SyncStatus = _dynxtce.SyncStatus
Issue = _dynxtce.Issue
Item = _dynxtce.Item
Space = _dynxtce.Space
Node = _dynxtce.Node
Block = _dynxtce.Block
Slot = _dynxtce.Slot
Type = _dynxtce.Type
ValueSpace = _dynxtce.ValueSpace
PacketError = _dynxtce.PacketError
UnsupportedError = _dynxtce.UnsupportedError
InvalidError = _dynxtce.InvalidError
SetError = _dynxtce.SetError
NotYetEncoded = _dynxtce.NotYetEncoded
NOT_YET_ENCODED = _dynxtce.NOT_YET_ENCODED

__all__ = ["Block", "Cvt", "Deframer", "Entry", "InvalidError", "Issue", "Item",
           "Mission", "Monitor", "NOT_YET_ENCODED", "Node", "NotYetEncoded",
           "PacketError", "Scratch", "SetError", "Slot", "Space", "Store",
           "SyncStatus", "Type", "UnsupportedError", "ValueSpace"]

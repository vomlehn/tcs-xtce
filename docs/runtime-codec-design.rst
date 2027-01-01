==============================
tcs-xtce Run-time Codec Design
==============================

Status: built, and used by expectb. The module
``tcsxtce_parse::dynxtce`` reads and resolves a mission and looks its
names up, as `Looking names up`_ describes. Its interpreter (``interp``)
decodes, classifies, encodes and describes packets by running their
items through the tcsxtce helpers, as `Interpreting`_ describes; on the
demo mission's vectors it agrees with the generated codecs on every
packet. ``Mission::pack`` and ``unpack``, ``Store``, ``Scratch`` and
``Datum`` give programs the interface of `The interface`_, so far with
these differences:

- A mission that uses what the codec doesn't run yet is read all the
  same; ``pack`` and ``unpack`` refuse such a packet, naming what it
  uses, and ``Mission::unsupported`` lists every such container and
  meta-command, so that a program can refuse the mission before it
  starts.
- ``Datum`` holds an integer that an ``i128`` can't, an unsigned
  128-bit one of 2\ :sup:`127` or more, as ``Big``, a ``WideInt``
  (a two's complement integer of 192 bits, ``WIDE_BYTES`` bytes in
  ``to_le_bytes``, which hold any integer of up to 128 bits, tcs-xtce's
  limit; ``to_big`` and ``from_big`` convert it). A custom algorithm
  given such a value as a raw value a program set, while a packet is
  packed, for a value whose engineering value isn't a wide integer
  (a float, say), is given it as ``UInt``, a ``u128``, which holds it
  without allocating; ``set`` and ``set_raw`` take ``UInt`` for an
  integer of more than 64 bits, as they take ``Big``.
- ``Datum::Time`` is a time in seconds, which ``Type::time`` says is
  absolute or relative. The model keeps times as floats, saying what
  they are only in the type's description, which the codec reads in one
  place; a time encoded as text or bytes keeps its text or bytes.
- ``Store::set_raw`` leaves the slot without an engineering value until
  one is set or unpacked: ``get`` gives none, and ``get_raw`` the raw
  value. Packing writes a raw value as it is, but everything that reads
  it while packing, such as a criterion, an IncludeCondition, a size or
  an algorithm's input, reads the engineering value decoding the same
  bits would give (``interp::eng_of_raw``), unless it compares or takes
  the raw value. Where an algorithm's input reads the engineering value
  of a raw value that no engineering value of its type gives, such as
  one a calibrated integer type can't hold, packing fails before the
  algorithm is called: ``interp::with_inputs`` notes the input, the
  value and why in the values (``Look::refuse``, a ``OnceLock`` so the
  values stay ``Sync``), and the API makes ``RunError::RawInput``
  (``XTCE_DYN_ERROR_RAW_INPUT`` in C) of it, which names them. A value
  a node fixes, such as an ArgumentAssignment's, set raw, must be the
  raw value encoding the fixed value gives.
- A raw value set with ``Store::set_raw`` is checked against its type's
  valid ranges by default, as an engineering value is
  (``interp::check_raw_valid``): against the ranges that apply to the
  raw value (``validRangeAppliesToCalibrated="false"``), or, for a type
  with no
  calibrator, its ranges, when it is set; against the ranges of a
  calibrated value, through the calibrator, as decoding the same bits
  would calibrate and round it, only when the packet is packed, since a
  calibrator may read the packet's other values. A store's
  ``skip_raw_range_check(true)`` turns the check off, the only way to
  send a raw value outside its ranges; packing copies the setting into
  the workspace (``Workspace::skip_raw_range``) and the rules the values
  carry (``Rules::skip_raw_range``), since a raw value reaches
  ``write_val`` without its slot. The check against the encoding is made
  whatever it says. C has ``xtce_dyn_store_skip_raw_range_check``, C++
  ``Store::skip_raw_range_check`` and Python ``Store.skip_raw_range_check``.
- Packing, unpacking, ``Store::set`` and ``Store::commit`` allocate
  nothing once the store and scratch are made, integers of more than 64
  bits included, unless the mission was read with dynamic allocations
  (see `Dynamic allocations`_). A packet that fails allocates nothing
  either: a ``RunError`` carries numbers, never text, and
  ``Mission::describe_into`` writes its message into a buffer the caller
  gives. ``Display`` and ``Mission::describe``, which make a ``String``,
  may allocate.
- The functions an application supplies for custom algorithms,
  custom checksums and transforms are set with
  ``Mission::set_algorithm``, by the algorithm's name, as an
  ``Algorithm`` of the kind its use needs: any closure of the signature
  the generated code's ``hooks`` module takes, so that it can carry what
  it needs, as a C function and its context or a Python callable does.
  A criterion's, ``CustomAlgorithm``'s or ``CustomAlarm``'s closure takes
  ``&Inputs`` in place of the generated inputs struct, since the run-time
  codec has no type per algorithm: each input by name, as a ``Datum``,
  with ``InputView`` reaching an array's elements and an aggregate's
  members. C reads the same through ``xtce_dyn_inputs_*`` and
  ``xtce_dyn_input_*``, each returning a result; Python's callable gets
  keyword arguments, a list for an array and a dict for an aggregate.
  A criterion's, ``CustomAlarm``'s and checksum's closure returns an
  ``Option`` and a stream's DecodingAlgorithm a ``bool``, which says it
  can't answer: that is the error ``CriterionFailed``, ``AlarmFailed``,
  ``ChecksumFailed`` or ``DecodeFailed``, naming the algorithm, as the
  generated code gives it, never a value put in its place.
  A checksum's, transform's or stream algorithm's closure is given
  ``&Inputs`` too, first, where its algorithm's ``InputSet`` has inputs:
  ``Algorithm::checksum_in``, ``binary_from_in``, ``binary_to_in``,
  ``time_from_in``, ``time_to_in``, ``stream_decode_in`` and
  ``bit_invert_in``, and in C ``xtce_dyn_set_checksum_in`` and the like,
  whose function takes the inputs after its context; C++'s ``set_``
  functions take either kind. ``set_algorithm`` refuses a closure of the
  other kind, saying which the algorithm needs, and
  ``Mission::algorithm_takes_inputs`` tells them apart; Python's callable
  gets the inputs as keyword arguments after the others.
  Where the runtime takes a plain function pointer, the codec passes an
  adapter that calls the closure installed for that one call;
  ``Mission::algorithms`` lists them, and a packet that needs one not
  set fails with ``NoAlgorithm``. They are set after the mission is read, not before
  it resolves. A function set replaces the one before it for every
  scratch and store: ``Mission::alarms``, ``monitor_alarms``,
  ``validity``, ``judge``, ``derived`` and ``set_alarms`` call the
  function in force when they are called, even for a packet unpacked,
  or values set, before it was set, though a scratch or store takes a
  copy of the functions each time it decodes or encodes, so that doing
  so allocates nothing.
- ``Mission::alarms`` gives the alarm level of each value with an alarm
  of the packet last unpacked into a scratch -- a field, or a member or
  element in it -- as the generated code's ``alarms()`` does, one entry
  for each value in no array and one for each element decoded of an
  array, named by the fixed pattern of its XTCE names with ``[]`` where
  each index goes (``Recs[].Temp``) and its indices as XTCE numbers
  them, at most ``XTCE_PK_MAX_RANK`` (8); only where it is shown is the
  name made into text, in a buffer the caller gives
  (``xtce_pk_alarm_text``), or written out in Python. In C the callback
  is ``(ctx, pattern, len, index, rank, level)``, in C++ a callable
  taking a ``std::string_view``, a ``std::span<const unsigned>`` and the
  level. The monitor keeps a state for each member and each element of
  an array up to its largest count, all made with the monitor, and
  ``Mission::monitor_alarms`` counts the earlier samples a ``Monitor``
  keeps, as ``monitor()`` does; ``Mission::validity`` gives
  whether each field's ``ValidityCondition`` holds, as ``validity()``
  does but naming the field by its XTCE name, and a field whose condition doesn't hold has no alarm level, its
  sample neither counted nor recorded by the monitor (in C
  ``xtce_dyn_validity``, in C++ ``tcsxtce::validity``, in Python
  ``Mission.validity``); ``Mission::derived`` gives
  the outputs of the MathAlgorithms and CustomAlgorithms the packet
  triggers, as ``algorithms()`` does, each a ``Derived`` (in C an
  ``xtce_dyn_output``) named by its output parameter's XTCE name, where
  ``algorithms()`` names it by generated code's identifier. Each calls a function with every
  result rather than returning a list, so that none of them allocates.
- A field with no slots -- the copies of a repeated container that has
  none, the raw field the parser makes of the segments of a value an
  entry list holds only part of (``/Demo/Segmented``'s
  ``SegPartSegment0``), or a second copy of a value in its packet that
  isn't an included container's -- is kept in the store as a whole
  value, so that every packet unpacked into a store packs again from
  it; such values are read only through the packet, not as slots. A
  value whose segments its packet puts together, such as ``SegHalf``
  or ``SegN``, has its parameter's slots, as any value has.
- An array whose size another value gives -- a DynamicValue or
  DiscreteLookupList ending index, counted whole or in segments -- has
  no largest size in its own type. Its parameter's or argument's slots
  have the largest a packet gives it, binding the count to the value
  that gives it, as the generated codecs' storage does (the most slots,
  where packets differ; a packet whose largest differs has slots of its
  own for it, as an entry of another shape has). When the size that
  varies is a dimension inside another, as ``TwoRows``' columns are,
  the slots are those of the largest array, two rows of five, named by
  XTCE's indices, so that an element keeps its slot whatever the
  columns; unpacking puts each element in its slot and leaves the rest
  without a value. Packing takes as many columns as the furthest
  element set in any row gives, and every element of those columns
  must be set: rows set to different lengths fail with ``BadSize``, as
  a generated array of a length its other dimensions don't divide
  does. An array whose size varies in its outermost dimension ends at
  its first element without a value, as before. A parameter no packet
  holds as a field of its own has no slots, and its lookups say why;
  one held only in a repeated container's copies, as ``BatchValues``
  is, has the copies' slots (``Batches#Batch[0].BatchValues[1]``).
- An entry whose value is of another shape than its parameter's or
  argument's -- a repeated entry, which holds several copies, or an
  ArrayParameterRefEntry that holds only some of the array's elements
  -- has slots of its own, of the entry's shape:
  one for each copy a RepeatEntry's largest count allows, or one for each
  element of the subset its largest ending index allows, named with the
  array's own indices. ``Mission::entry`` and ``entry_slots`` find them,
  unpacking fills them and packing reads them; the parameter's or
  argument's own slots, which ``parameter`` and ``argument`` find, are
  apart from them. A value that only gives another's size or count, as
  an ending index does, is kept when unpacking as lengths and checksums
  are.
- An ArrayArgumentRefEntry with a ``DimensionList`` that holds only
  some of its argument's elements has no slots of its own: the argument
  is what a program gives a command, and the entry only says which of
  its elements the packet holds. Packing reads them from the
  argument's slots, by the indexes of the argument's type, as the
  ``DimensionList`` gives them, and unpacking writes them there,
  leaving the argument's other elements as they were;
  ``Mission::entry`` and ``entry_slots`` find the argument's slots. An
  element the packet doesn't hold needn't be set. (The run-time codec
  once kept such an entry's elements apart from the argument's, and
  refused to pack a command whose argument was given whole.)
- The copies of a repeated ContainerRefEntry, in a meta-command or a
  telemetry container, have slots too, named by the container:
  ``Pair[1].PairB`` is the second copy's PairB. A node that refers to
  one container in two such entries gives neither slots, and their
  lookups say so; they are kept whole.
- Each copy of a value that a meta-command's included container copies
  has slots too, and one rule names them all: through each include,
  outermost first, by the included CommandContainer's name and its place
  among that container's plain and conditional inclusions, then the
  value's name. SetLimits includes Limits' container twice, so its
  second copy of Lo is ``LimitsContainer[1].Lo``; a value that AC's
  second inclusion copies from the BC that AC includes is
  ``AC[1].BC[0].Z``. A BaseContainer is no include: LimitKind, which
  LimitsContainer has from its base, is ``LimitsContainer[1].LimitKind``.
  The members of a repeated copy are named the same way below it, as
  ``AC[0].BC[0].Z``. Inclusions are numbered through a meta-command's
  chain, its bases' first, as the packet holds them; two containers
  holding the same argument each number their own, so the second copy
  of Z, from BC2, is ``BC2[0].Z``.
- The first copy of a value keeps its argument's slots and answers both
  to its own name and to its name through the includes: ``Lo`` and
  ``LimitsContainer[0].Lo`` are one slot, and so are ``Z`` and
  ``AC[0].BC[0].Z``. Later copies have slots of their own; the first of
  a name among a repeated copy's members answers to that name alone
  too, as ``AC[1].Z``.
- With ``--resolve-open included-assignment:fixed``, a value an
  assignment or ``==`` criterion fixes is written by packing in every
  copy, conditional and repeated ones too, and checked by unpacking, and
  has no slot: ``entry`` for ``LimitsContainer[1].LimitKind`` fails,
  saying it "is fixed at 7 by /Demo/Limits (LimitKind = 7), so it has no
  slot". SetManyLimits packs with only each copy's Lo and Hi set. An
  unpacked copy that breaks it is named as a slot would be, with its
  value: "/Demo/SetManyLimits#LimitsContainer[1].LimitKind is 8, but
  /Demo/Limits requires LimitKind = 7". A value whose size or count a
  fixed value gives has that size: in ``tests/mission/demo-assigned.xtce``,
  SetSamples' copies have Len fixed at 3, so each has three slots of
  Values and a Blob of three bytes. By default
  (``included-assignment:checked``), only a plain copy's are written.
- Where a name could mean two things, the copies lose their slots and
  are kept whole, and their lookups say why: a container that a
  meta-command both includes and repeats gives the repeated copies none,
  and a value of the meta-command with an include's name, such as an
  argument AC beside inclusions of AC, keeps that name and leaves the
  copies none.
- Packing such an entry takes the copies or elements set from the
  first: a copy set after one with nothing set is refused, naming both
  (``CopyFault::Gap``), and so is a copy only some of whose slots are
  set, naming the one missing (``CopyFault::Partial``). A count or
  ending index the packet works out from the copies, such as Pairs'
  PairCount or Fill's Last, needn't be set; if the program set one, with
  ``Store::set`` or ``set_raw``, it must agree, or packing is refused
  (``CopyFault::Count``). One unpacking kept, or one ``Store::clear``
  took away, is worked out again: a store remembers which of its slots
  the program set, in room it is made with. A count the packet holds as
  a value of its own, such as Plan's Leg.Count, is set as any value is;
  copies of another number are refused as ``CopyFault::Count`` too,
  naming the count and the entry's first slot. The C bridge gives these
  as ``XTCE_DYN_ERROR_COPIES``, its ``packet`` an ``XTCE_DYN_COPIES_``
  code.
- Any other value a packet works out from another's size or count, such
  as a string's or array's size field, is checked the same way: if the
  program set it, packing refuses one that disagrees with what the
  packet works out (``RunError::Computed``, ``XTCE_DYN_ERROR_COMPUTED``
  in C), naming its slot; if not, it is worked out. So are packet
  lengths and checksums: one the program set must agree with what
  packing writes, or packing is refused as ``RunError::Computed``. Only
  then is the packet decoded again, once, to read what was written,
  even inside a transformed container.
- A value a packet fixes -- a constant that an ArgumentAssignment or an
  ``==`` RestrictionCriteria gives it -- is written by packing. If the
  program set its slot to another value, packing is refused as
  ``RunError::Requires`` (``XTCE_DYN_ERROR_REQUIRES`` in C), naming the
  slot, its value and the criterion, as in "/Demo/CCSDSCommand#APID is
  512, but /Demo/SetMode requires APID = 300". This is a change: such a
  value used to be ignored. One unpacking filled, or none, is written
  over, so a packet unpacked into a store, then changed, packs again. A
  slot a field of the packet reads, such as SetLimits' LimitKind, which
  its conditional copy of Limits' container reads, is that field's, and
  the field's own criteria check it. Unpacking keeps such a value as it
  keeps a field's: once the scratch is committed, Housekeeping's APID
  gives 100 through ``Store::get``, and the raw value the packet held
  through ``Store::get_raw``, which for a calibrated value is the one
  before its calibrator, and for a time held in an integer or float
  encoding the count it held, before its units, scale and offset.
- ``Mission::required`` gives the value a node requires a slot to hold,
  whether packing writes it or checks it: SetMode's APID gives 300, each
  copy's LimitKind in SetManyLimits gives 7, and a slot nothing fixes
  gives ``None``, as does one whose criteria aren't a constant compared
  by ``==``, or are ORed. It is ``xtce_dyn_required`` in C and
  ``Mission.required`` in Python, and looks the value up in a table
  made when the mission is read, so a call allocates nothing.
- A copy of a repeated container that doesn't meet the container's own
  criteria, such as the LimitKind = 7 each copy of Limits' container
  inherits from its ArgumentAssignment, is refused before packing as
  ``RunError::Requires``, as is one unpacking or encoding finds,
  including a conditional copy such as SetLimits': "/Demo/SetManyLimits#
  LimitsContainer[1].LimitKind is 8, but /Demo/Limits requires
  LimitKind = 7". The error carries no text: the value's slot, or for a
  copy with no slots of its own its node, field, copy and place, which
  are named only when shown, the number of the criterion's name, and an
  integer, float or boolean value itself (``Shown``). A string or binary
  value is read only when shown, from the store packing read or the
  scratch unpacking filled, through ``Mission::describe_in``; at most 50
  characters of it are shown, then "...", or, if it isn't UTF-8, at most
  50 bytes, escaped as ``\xff``. Plain ``describe`` calls it "a string".
  In C, ``xtce_dyn_result`` carries the same in ``got_kind``, ``got_i``,
  ``got_f``, ``node``, ``field``, ``copy`` and ``member``, and
  ``xtce_dyn_describe_in`` shows the text; Python's ``PacketError``
  shows it. Any criterion is named as ``container requires criterion``.
- A whole aggregate or array, or a member or element of one, is a
  ``Slots``: the run of slots that hold it, which
  ``Mission::parameter_slots``, ``argument_slots`` and ``entry_slots``
  look up and ``Store::each`` reads, slot by slot.
- ``Mission::stream`` makes a ``Deframer``: a stream's frame
  synchronizer, fed by the streams its input comes from, which the
  runtime's ``FrameSync`` and ``FlagSync`` run as generated code runs
  them, at the least of a few sizes that holds the stream. A
  CustomStream's DecodingAlgorithm and an InvertAlgorithm are set with
  ``set_algorithm`` like any other function. ``Deframer::push`` gives
  each frame, whose container ``Mission::stream_container`` names, and
  returns a ``StreamError`` when an InvertAlgorithm, of the stream or of
  one feeding it, gives no answer or one that is neither 0 nor 1, when,
  under ``--resolve-open frames-given:reject``, the bytes complete a
  frame whose pattern was found outside Lock, when, under
  ``--resolve-open frame-too-long:reject``, they complete a variable
  stream's frame longer than the largest container it holds, or when a
  DecodingAlgorithm can't decode its bytes: a ``StreamFault``, the
  runtime's ``SyncError`` or ``Decode``, and how many streams back it
  arose, which
  ``Deframer::describe`` and ``write_error`` turn into the message
  naming the stream and the algorithm, or the state the frame was found
  in. The push stops there, taking
  none of the rest of its bytes. ``OwnedDeframer::push_or_restore``
  copies the stream first and puts the copy back when the push fails,
  or when the front end says something it called failed, as the Python
  bridge does for a function's exception, so that a failed push leaves
  the stream as it was.
  ``Deframer::sync_status`` gives where a fixed stream's synchronizer,
  or that of a stream feeding it, stands: its state, its progress in
  Verify or Check, whether AutoInvert has inverted the stream and how
  many times it has entered each state, as a value, without allocating.
- ``Mission::unbounded`` lists the string and binary slots whose
  documents give them no maximum size. Rather than room that grows, each
  gets the room the maximum field size gives, in every store and
  scratch, so that packing and unpacking them allocates nothing either;
  a program that must stay small can refuse the mission before it
  starts. An array whose size another value gives has slots up to the
  largest size a packet allows it (see above), and a string or binary
  value whose size another value gives has the room the largest that
  value allows in the packets that hold it.



Dropping a ``Mission`` gives back all the memory it took (see `Freeing
what was read`_): ``tests/freeing.rs`` reads, runs and drops the demo
mission again and again and checks that nothing is kept.



.. contents:: Contents
   :depth: 2
   :local:

What it is for
==============

tcs-xtce's packet codecs are generated: the parser reads a mission's
XTCE once and writes typed code for it. That suits flight and ground
software, which is built for one mission. It doesn't suit a tool that
is given its XTCE when it runs, such as a protocol tester that is
handed a mission's documents and a script that names their containers.
expectb is the first such tool: its design for XTCE types is in its
``docs/xtce.md``.

The run-time codec reads XTCE documents when a program runs, resolves
them, and packs and unpacks their containers and meta-commands, with
values held dynamically instead of in generated structs.

Goals
=====

1. **Read XTCE while running.** A program passes the documents as
   anything that implements ``std::io::Read`` -- a file, a string or a
   buffer -- and gets a resolved mission it can look names up in.
2. **Give the same answers as the generated codecs.** Packing the same
   values gives the same bytes, and unpacking the same bytes gives the
   same values, byte for byte and bit for bit, so that a tool built on
   the run-time codec and a program built from generated code agree.
3. **Allocate nothing per packet.** Everything is allocated when the
   mission is resolved and its storage is made; packing and unpacking
   then allocate nothing, as the codecs generated with
   ``--dynamic-allocations false`` don't.
4. **Never be silently wrong.** A construct the run-time codec doesn't
   support yet makes resolving the mission fail, naming the construct
   and its line, as the parser does with ``Unsupported``.
5. **Change nothing for generated code.** The parser, the emitters,
   the generated code and the ``tcsxtce`` runtime keep their behaviour.
   The one change to an API is ``tcsxtce``'s, where two of its types
   gain a lifetime that generated code fills with ``'static``; see
   `Freeing what was read`_.

Where it fits
=============

The run-time codec was designed as a crate of its own, ``tcs-dynxtce``,
one of those that `tcs-xtce in Rust <rust-migration-design.html>`__ adds;
it is now the module ``dynxtce`` of ``tcsxtce-parse``, which reads XTCE,
and is operational code, in the sense of ``categories.toml``, since a
program in the operations center runs it, reading its XTCE as it starts.
C and C++ reach it through ``libtcsxtce-parse``. Flight software still
uses generated codecs, and still doesn't parse XML while it runs.

It is built from three parts:

- the **model**, ``tcsxtce_parse::model``, the parser's analysis in
  Rust, which the parser uses too (designed as the crate
  ``tcs-xtce-model``);
- the **XML binding**, whose ``Document::read_from`` reads each
  document into a ``SpaceSystemType`` tree;
- the **tcsxtce runtime**, whose ``BitReader``, ``BitWriter`` and
  helpers -- integer and float encodings, strings and binary,
  calibrators, checksums and CRCs, sizes -- do the work at the bit
  level, exactly as they do for generated code.

What is new in this crate is the interpreter that runs the model, and
the storage and interfaces around it.

Resolving
=========

Resolving is the model's: ``tcsxtce_parse::compile`` turns the binding's tree
into the resolved model, in which "references point at objects,
defaults are filled in and sizes are in bits", as the Python compiler's
``compile.py`` and ``model.py`` did, stage for stage:

1. **Index** every SpaceSystem into tables keyed by path: parameter
   types, parameters, argument types, containers, command containers,
   meta-commands, messages, algorithms and streams.
2. **Resolve references** with the parser's rules: absolute paths from
   a document root, unqualified names from the current SpaceSystem, or
   outwards too, as ``--resolve-open name-scope`` says, ``.`` and ``..``,
   and other relative paths from the current SpaceSystem, or from each
   ancestor too, as Yamcs does and as the default does, as
   ``--resolve-open path-scope`` says. Parameter and argument types stay
   separate namespaces.
3. **Build types**: encodings, byte orders, calibrators, enumerations,
   arrays and aggregates, and types that inherit from a base type.
4. **Build containers and meta-commands** into the model's ``Node`` and
   its list of items.
5. **Finish the mission**: the inheritance trees and their Kinds, fixed
   values, derived sizes, and each node's maximum size in bytes.

The parser is built on the same model, so the model covers all of
XTCE that the parser does, from the start: a mission resolves for the
run-time codec exactly when it compiles. The run-time codec adds the
same lookup by path for programs, described in `Looking names up`_.

Looking names up
----------------

A program names a SpaceSystem with a ``SpaceSystemId``, a handle the
mission gives out, and passes one as the base of every lookup:

- ``Mission::top`` gives the top, the SpaceSystem above every
  document's root. A relative path from the top means what the same
  path means as an absolute one, so ``SC/Tlm/Temp`` from the top names
  ``/SC/Tlm/Temp``.
- ``Mission::space_system`` looks a SpaceSystem up from a base and
  gives its handle, so a program reaches ``/SC/Tlm`` either as
  ``/SC/Tlm`` from any base or as ``Tlm`` from ``/SC``.
- ``Mission::container``, ``meta_command`` and ``parameter`` resolve a
  path from a base with the parser's rules: an absolute path ignores
  the base; an unqualified name is looked for as the ``--resolve-open
  name-scope`` the mission was read with says: in the base only under
  ``local``, then in each SpaceSystem that encloses it under ``upward``,
  and under ``reject``, the default, in the base, refusing one found
  only in an enclosing SpaceSystem with a ``LookupError`` saying why; a
  path starting with ``.`` or ``..`` is taken from the base only; and
  any other relative path is looked for as the ``--resolve-open
  path-scope`` the mission was read with says: from the base only under
  ``exact``, then from each SpaceSystem that encloses it under
  ``upward``, the default, and under ``reject`` from the base, refusing
  one found only from an enclosing SpaceSystem with a ``LookupError``
  saying why.
- A lookup that finds nothing returns a ``LookupError`` naming the path
  and each SpaceSystem it was looked for in, in the order they were
  searched, so a program can say exactly why a name wasn't found.
- ``Mission::path_of_node``, ``path_of_slot`` and
  ``path_of_space_system`` give the absolute path of what a lookup
  found, for a program's traces and error messages.

The rules are in the model, which the parser uses for references in
the documents, so a path means to a program what it would mean written
in a document at the base, and no program has to repeat the rules. A
program with nested scopes, such as expectb's ``space_system`` blocks,
keeps a stack of handles: it looks each block's SpaceSystem up from the
handle of the block around it, and passes the innermost handle to every
lookup in the block.

A ``SpaceSystemId`` belongs to the mission that gave it out, as a
``NodeId``, a ``SlotId`` and a ``TypeId`` do. Given to another mission,
it makes a lookup fail with a ``LookupError``, not find the wrong thing.
A ``TypeId`` names one of the mission's types, the same for every slot
of that type; ``Type::id`` gives it and ``type_of`` gives the type back.

A program can also hold values of its own of a ParameterType, as
expectb's script variables do. ``parameter_type`` looks one up by its
own path, as ``parameter`` looks a parameter up, whether or not a
parameter has it; ``argument_type`` does the same for an ArgumentType,
whose names are a namespace of their own. A value of it is its scalars: one for a scalar type,
an aggregate's members depth-first and an array's elements, the last
index fastest, as ``value_types`` lists them with their paths within the
value, such as ``Att.x`` or ``[1].Gain0``. ``encode`` checks them as
``Store::set`` does and writes them bit after bit, as a container packs
a field of the type, padded with zero bits at the end to whole bytes;
``decode`` reads them back, as ``unpack`` decodes a field. Neither
allocates: a ``ValueSpace``, made once for the type, holds the value,
the bytes and what decoding reuses, and the strings and binary values
``decode`` gives borrow from it. A size another value gives, as a length
field gives, has no value to come from, so a type with one doesn't
encode.

Interpreting
============

The resolved model is close to an intermediate representation: a node
is a list of items -- seeks, values, pads, fixed values, conditions,
checks, length ends -- that the generated code runs as straight-line
code. The interpreter runs the same list:

- **Unpacking** a node walks its items with a ``BitReader``, as the
  generated ``decode_prefix`` does, calling the same helpers with the
  same arguments, and writes each value into its slot of the storage.
- **Packing** walks them with a ``BitWriter``, as ``encode_into``
  does, including patching checksums at the end.
- **Classifying** a packet against an inheritance tree decodes the
  root's items once, then tests each child's criteria in document
  order, the first match winning, as the generated ``Kind`` does.

Because both run the same items through the same runtime, the
interpreter and the generated code can only differ where the
interpreter is wrong, which is what the tests look for.

Values
======

A decoded value is held in a ``Datum``, a closed enum::

    pub enum Datum<'s> {
        Int(i128),          // integers of up to 128 bits
        Float(f64),
        Enum(i128),         // the raw value; its label is in the type
        Bool(bool),
        Str(&'s str),       // borrowed from the storage
        Binary(&'s [u8]),   // borrowed from the storage
        Time(f64),          // seconds, as the parser represents times
    }

Aggregates and arrays aren't ``Datum``\s: each member and element is a
slot of its own, named by its path, ``Attitude.q[2]``, so a program
reaches every scalar the same way.

Storage
-------

``Store`` holds the current value of every parameter, as a ground
system's table of current values does:

- one slot for each scalar parameter, member and element, which
  records whether it has a value;
- one arena for every string and binary value, each given the room its
  encoding's maximum allows, with the parser's rules for those
  maximums (``wire_cap``, ``str_cap``, ``binary_cap``);
- arrays with a dynamic size get room for their largest size.

``Mission::store`` allocates it, once. Every array in a packet has a
largest count: binding its count to the value that gives it bounds it
by that value's range, and at most by what the maximum field size holds.
A string or binary value whose size another value gives has, in a
packet, the room that value's range allows; its slot has the most room
the packets holding it give it (``widest_bound``, ``sized``), compared
slot by slot, and its own type's room when no packet holds it or the
packets disagree. One whose document gives it no maximum size even
there is bounded by the maximum field size, 65,536 bytes;
``Mission::unbounded`` lists those
slots, so that a program that must stay small can refuse the mission
before it starts. Without dynamic allocations each gets all that room
when the store or scratch is made; with them, its storage starts empty
and grows as it needs (see `Dynamic allocations`_).

Dynamic allocations
-------------------

Nothing allocates once a mission's stores, scratches, monitors, streams
and value spaces are made, unless the mission is read with dynamic
allocations, a designation made when it is set up and off by default:

- Rust: ``Mission::read_from_opts(docs, &Options { resolve,
  dynamic_allocations: true })``, or ``Mission::from_documents_opts``;
  ``Options`` has a ``Default``.
- C: ``xtce_dyn_mission_read_opts(docs, n, resolve, flags, out, err)``
  with the ``XTCE_DYN_DYNAMIC_ALLOCATIONS`` flag; a flag it doesn't know
  gives ``XTCE_DYN_ERROR_FLAGS``.
- C++: ``tcsxtce::Mission::make(docs, resolve,
  tcsxtce::DynamicAllocations::On)``; ``Off`` is the default.
- Python: ``Mission(docs, dynamic_allocations=True)``, keyword-only.

The older readers -- ``Mission::read_from``, ``read_from_with``,
``from_documents``, ``from_documents_with``,
``xtce_dyn_mission_read`` and ``xtce_dyn_mission_read_resolved`` -- read
without it, by calling the new ones with the defaults.

It governs only string and binary values with no largest size of their
own, which the maximum field size bounds: with it, their storage starts
empty and grows as values need it, in stores, scratches and value
spaces; without it, they have the maximum field size's room from the
start. No array allocates either way, as every array in a packet has a
largest count. A parameter type whose size or count another value gives,
such as ``/Demo/BatchValuesType``, whose count is the ``Size``
parameter's, can't be decoded alone at all, with the option or without:
``Mission::decode`` refuses it with ``RunError::Unsupported``, as that
other value isn't there.

What stays allocation-free while running, and what doesn't:

- Lookups -- ``Mission::entry``, ``entry_slots``, ``meta_command``,
  ``container``, ``parameter``, ``argument`` and the rest -- are made
  while setting up, and may allocate, as their errors name paths. A
  program looks up what it needs then, and keeps the ``SlotId`` and
  ``NodeId`` handles they give to use while it runs.
- ``RunError::Unsupported`` carries the number of its reason, which
  ``Mission::reason`` gives the text of, numbered when the mission is
  read, as a ``ReasonText``, which writes it with ``Display``, naming
  any setting in the caller's terms, and allocates nothing (``to_string``
  makes a ``String`` where one is wanted); ``Mission::reason_as`` takes
  the terms as a ``Spelling``. ``RunError::Requires`` numbers its
  criterion the same way.
- ``Mission::describe_into(&e, from, &mut buf)`` writes an error's
  message into ``buf``, with ``from`` the ``Source::Store`` packing read
  or the ``Source::Scratch`` unpacking filled, to give a string or
  binary value it is about, or ``None``; it gives the text that fit and
  the bytes the whole takes. ``Mission::write_error_in`` writes it to
  any ``fmt::Write``. Neither allocates; ``Display`` and
  ``Mission::describe`` may. C has ``xtce_dyn_describe`` and
  ``xtce_dyn_describe_in``.
- Integers of more than 64 bits are held in storage of a fixed width,
  made at setup, so they never allocate.
- The Python bridge makes Python objects on every call, so it is never
  free of allocation, whatever the option says; the option governs the
  core codec beneath it. Programs that must not allocate once set up use
  the Rust or C interface.

``rust/tcsxtce-parse/tests/no_alloc.rs`` counts the allocations of
unpacking, packing, committing, measuring, alarms, derived values, a
failing packet's message, deframing a stream, and packing commands with
wide integers; it sets a 60,000-byte binary value with no largest size
without allocating in a mission read without the option, and checks
that it allocates with the option, its storage having started empty.

Unpacking is transactional: a packet is decoded into a ``Scratch``, the
size of the largest node, and only copied into the ``Store`` when it
decodes completely. A packet that fails a check, or a try that loses,
leaves every current value as it was.

The interface
=============

::

    impl Mission {
        // Read and resolve one or more documents
        // Each document with the name messages give it: a file's path,
        // standard input or the caller's own (DocumentName); numbered()
        // names readers alone "document 1" and so on
        pub fn read_from<I, N, R>(docs: I) -> Result<Mission, Error>
        where I: IntoIterator<Item = (N, R)>, N: Into<DocumentName>,
              R: std::io::Read;
        pub fn from_documents(docs: &[(DocumentName, Document)])
            -> Result<Mission, Error>;
        // The same, resolving what XTCE leaves open as --resolve-open
        // does (Resolutions::parse reads its values; the manual's "Where
        // XTCE is undefined, incomplete, ambiguous or contradictory"
        // lists them)
        pub fn read_from_with<I, N, R>(docs: I, resolve: &Resolutions)
            -> Result<Mission, Error>
        where I: IntoIterator<Item = (N, R)>, N: Into<DocumentName>,
              R: std::io::Read;
        pub fn from_documents_with(docs: &[(DocumentName, Document)],
            resolve: &Resolutions) -> Result<Mission, Error>;

        // Look up, by XTCE path from a base SpaceSystem
        pub fn top(&self) -> SpaceSystemId;
        pub fn space_system(&self, base: SpaceSystemId, path: &str)
                            -> Result<SpaceSystemId, LookupError>;
        pub fn container(&self, base: SpaceSystemId, path: &str)
                         -> Result<NodeId, LookupError>;
        pub fn meta_command(&self, base: SpaceSystemId, path: &str)
                            -> Result<NodeId, LookupError>;
        pub fn parameter(&self, base: SpaceSystemId, path: &str)
                         -> Result<SlotId, LookupError>;
        pub fn argument(&self, cmd: NodeId, name: &str)
                        -> Result<SlotId, LookupError>;
        pub fn entry(&self, node: NodeId, name: &str)
                     -> Result<SlotId, LookupError>;

        // Name what was found, by its absolute path
        pub fn path_of_space_system(&self, ss: SpaceSystemId) -> &str;
        pub fn path_of_node(&self, node: NodeId) -> &str;
        pub fn path_of_slot(&self, slot: SlotId) -> &str;

        // Describe
        pub fn slot_type(&self, slot: SlotId) -> Type;
        pub fn type_of(&self, ty: TypeId) -> Type;

        // Lone values of a type, outside any container
        pub fn parameter_type(&self, base: SpaceSystemId, path: &str)
                              -> Result<Type, LookupError>;
        pub fn argument_type(&self, base: SpaceSystemId, path: &str)
                             -> Result<Type, LookupError>;
        pub fn value_count(&self, ty: &Type) -> Option<usize>;
        pub fn value_types(&self, ty: &Type) -> Option<Vec<(String, Type)>>;
        pub fn max_encoded_bytes(&self, ty: &Type) -> Option<usize>;
        pub fn value_space(&self, ty: &Type) -> ValueSpace;
        pub fn encode(&self, ty: &Type, values: &[Datum<'_>],
                      space: &mut ValueSpace, out: &mut [u8])
                      -> Result<usize, SetError>;
        pub fn decode<'s>(&self, ty: &Type, bytes: &[u8],
                          space: &'s mut ValueSpace, out: &mut [Datum<'s>])
                          -> Result<usize, RunError>;
        pub fn max_bytes(&self, node: NodeId) -> Option<usize>;
        pub fn is_abstract(&self, node: NodeId) -> bool;

        // A failed unpack or pack allocates nothing: its CodecError
        // holds the number of the field it is about, which these name
        pub fn field_name(&self, e: &CodecError) -> &str;
        pub fn describe(&self, e: &RunError) -> String;
        pub fn unbounded(&self) -> &[SlotId];
        pub fn digest(&self) -> [u8; 32];

        // Make storage
        pub fn store(&self) -> Store;
        pub fn scratch(&self) -> Scratch;

        // Run
        pub fn unpack(&self, node: NodeId, bytes: &[u8],
                      scratch: &mut Scratch) -> Result<NodeId, PacketError>;
        pub fn pack<'b>(&self, node: NodeId, values: &Store,
                        out: &'b mut Buffer) -> Result<&'b [u8], PacketError>;
        // From a packet's first bytes, read from a stream: Need(n) more
        // bytes, its Length(n), or Not one of the node's packets
        pub fn measure(&self, node: NodeId, bytes: &[u8],
                       scratch: &mut Scratch) -> Result<Measured, RunError>;
    }

    impl Store {
        pub fn get(&self, slot: SlotId) -> Option<Datum<'_>>;
        pub fn set(&mut self, slot: SlotId, value: Datum<'_>)
                  -> Result<(), PacketError>;
        pub fn get_raw(&self, slot: SlotId) -> RawValue<'_>;
        pub fn set_raw(&mut self, slot: SlotId, value: Datum<'_>)
                      -> Result<(), PacketError>;
        pub fn skip_raw_range_check(&mut self, skip: bool);
        pub fn commit(&mut self, scratch: &Scratch);
    }

- ``SpaceSystemId``, ``NodeId`` and ``SlotId`` are small copyable
  handles, valid only with the mission that gave them out; see
  `Looking names up`_.
- ``unpack`` of an abstract node classifies the packet and returns the
  concrete node it matched.
- ``set`` checks a value against its type -- range, enumeration
  labels, string and binary sizes -- as encoding does, so a bad value
  is caught where it is given.
- ``Type`` says what a program needs to check values before running:
  the kind, the valid range, the enumeration labels, the maximum size
  and the calibrator, if any. expectb uses it to check a script's
  literals when it parses the script.
- Values are engineering values, after calibration. ``Store::get_raw``
  and ``Store::set_raw`` give and take raw values: the encoded value,
  which for an uncalibrated value too can differ in kind from the
  engineering value. A boolean's raw value is the integer its integer
  encoding holds, 0 or 1 (or the other integer kept under
  ``--resolve-open unlisted-enum:accept``), or the text its string
  encoding holds, its ``oneStringValue`` or ``zeroStringValue``; an
  enumeration's is its integer; and a float's, in an integer encoding,
  the integer. A float set with ``Store::set`` in an integer encoding
  without a calibrator has the integer that encoding holds for it,
  rounded as packing rounds it, as its raw value at once; ``set``
  refuses one the encoding can't hold, as it refuses such an integer.
  A calibrated value or a time set so, or holding its initialValue, has
  no raw value until a packet holding it is unpacked into the store, or
  ``set_raw`` gives it one, since its calibrator may read other values:
  ``get_raw`` gives ``RawValue::NotYetEncoded``, which isn't a fault, rather
  than ``RawValue::Value`` or, for a slot nothing has set,
  ``RawValue::Unset``. C's ``xtce_dyn_store_get_raw`` says the same with
  ``XTCE_DYN_RAW_NOT_YET_ENCODED``, and Python's ``Store.get_raw`` with
  ``NOT_YET_ENCODED``. ``Mission::get_field`` with ``Form::Raw``
  refuses such a field with ``ValueError::NotYetEncoded``. A comparison
  with ``useCalibratedValue="false"`` reads the raw value that unpacking
  read or packing wrote, kept beside the slot (``Values::kept``, sized
  with the plan).
- ``digest`` is the digest ``xtce-digest`` computes for the same
  documents.

Freeing what was read
---------------------

Both the XML tree and the resolved mission can be freed:

- **The XML tree.** Resolving copies what the mission needs out of each
  ``Document``, and the mission keeps no reference into them, so a
  program can drop its documents as soon as ``Mission::from_documents``
  returns. ``Mission::read_from`` never keeps them at all.
- **The mission.** A ``Mission`` owns everything it holds, names
  included, so dropping it frees all of it. The model's records (its
  nodes, values, checks, hooks and the rest) are held in tables, one to
  each kind, and name one another by their places in them, so the model
  holds no cycles: dropping the last of the mission and the stores and
  scratches made from it, which share the model, drops the tables and
  frees it. Nothing is leaked, so a program can resolve many missions in
  turn.

Threads
-------

A ``Mission``, and every store, scratch, monitor, deframer, handle and
type made from it, is ``Send`` and ``Sync``: a mission can be shared
between threads, as an ``Arc<Mission>`` or a reference, and packed and
unpacked from all of them at once, each with a ``Store`` and ``Scratch``
of its own or sharing a store behind a ``Mutex``. ``Mission::pack`` takes
the store shared, and locks the store's packing storage once for the
packing, so even a store shared without a lock packs safely.

The model is built by changing its records in place, and is then only
read, so it needs no lock at all, and the two crates have no ``unsafe``
code (``#![forbid(unsafe_code)]``):

- **Records by index.** Each shared record of the model lives in a
  table of ``tcsxtce_parse::model::Records``, one table to each kind,
  and a handle to it (``tcsxtce_parse::dump::Shared`` or ``Mut``) is
  its place in its table, a ``u32``. ``handle.get(&recs)`` reads a
  record and ``handle.get_mut(&mut recs)`` changes one.
- **While the mission is read** the parser owns the tables and
  changes them through ``&mut``.
- **Once it is read** the tables go into the model, which the mission
  and every store and scratch made from it share as an
  ``Arc<model::Mission>``. Nothing changes them again, so packing and
  unpacking only read plain memory: no lock, no borrow count, and no
  reference count, as a handle is a number that copies freely.
- **Types** (``VType``) are immutable values shared as ``Arc<VType>``;
  a type names the values it is bound to by their handles, so it holds
  no cycle either.
- **Functions the application supplies** are ``Send + Sync``: they may be
  called from every thread that packs or unpacks with the mission at
  once. The codec hands one to the tcsxtce runtime, which takes plain
  function pointers, through a slot of the calling thread's own.
- **Rounding**, which ``--resolve-open calibrated-rounding`` chooses, is the
  mission's plan's, which each packing, unpacking and lone value's
  encoding or decoding puts in the storage it uses, beside the
  functions: no thread holds it, so one thread can use missions that
  round differently in turn.

The C interface's header says which of its objects may be used from
several threads at once, and the Python extension's objects may be used
from several Python threads.

The tcsxtce runtime names fields with ``&'static str``, in its helpers'
arguments and in every ``PacketError``, and takes two pieces of
encoding data as ``'static``: ``ByteOrder::List`` and a string's
terminator. Generated code has all of these as constants. The run-time
codec deals with them so:

- **Field names.** The interpreter passes the helpers a fixed
  placeholder name. When a helper returns a ``PacketError``, the
  interpreter knows which item it was running, so it returns an error
  of its own that names the field from the mission. tcsxtce and
  generated code are unchanged by this.
- **Encoding data.** ``ByteOrder``, ``StringSpec``, ``FrameSpec`` and
  ``FrameSync`` have a lifetime, ``ByteOrder<'a>`` and so on, so that
  they can borrow: the codec's string terminators from the model, its
  byte order lists from a buffer on the stack, and its streams' sync
  patterns from the mission, so a ``Deframer`` borrows its ``Mission``.
  Generated code passes ``'static`` constants, which still fit, and the
  Rust emitter writes ``<'static>`` where a constant or field names the
  type. This changes tcsxtce's API, so tcsxtce's minor version changes,
  and tcs-xtce's with it, when they are next uploaded.

Phases
======

The model is complete from the start; what comes in phases is what the
interpreter can run. Each phase is a set of XTCE constructs. A mission
that uses one from a later phase fails when it is loaded into the
run-time codec, naming the construct and its line.

1. **Packets of fixed shape.** Integer, float (every format), boolean,
   enumeration, string and binary types, of up to 128 bits for
   integers, in every byte and bit order; polynomial and spline
   calibrators; containers with inheritance and restriction criteria,
   comparisons and boolean expressions; includes; locations; fixed
   repeats; aggregates, and arrays of a fixed size; meta-commands with
   argument assignments and fixed values; missions split across
   documents.
2. **Packets that size themselves.** Sizes and counts taken from other
   values, error detection (CRCs, checksums, XOR,
   parity), entries included under a condition, arrays whose size comes
   from another value, segments, and time types.
3. **The rest of what the generated codecs support.** Indirect entries,
   messages, math operation and context calibrators, integers of more
   than 128 bits, command containers from other meta-commands, streams
   with frame synchronization, alarms and ``MathAlgorithm``\s.

Transform algorithms and custom algorithms are supplied by the
application to generated code. The run-time codec takes them as
functions set on the mission once it is read (see the status above).

Testing
=======

The generated codecs are the reference. The demo mission
(``tests/mission/demo.xtce``) and its packet vectors already exercise
every construct the parser supports, so:

- **The model** was tested where it was ported, by comparing its
  canonical text with the Python compiler's, until the Python compiler
  was removed (see `tcs-xtce in Rust <rust-migration-design.html>`__).
- **Packets.** For every vector, the run-time codec must unpack the
  same values as the generated Rust codec, printed in the canonical text
  form generated code's ``Display`` already writes in every language,
  and pack the same values into the same bytes. This joins the
  cross-language checks in ``tests/packet_check.sh``.
- **No allocation.** As for the codecs generated with
  ``--dynamic-allocations false``, the check fails if ``unpack``,
  ``pack``, ``Store::set`` or ``Store::commit`` allocates.
- **Unsupported constructs.** Each one, in each phase, makes resolving
  fail with its name and line.

The interpretation question
===========================

The tcs-xtce design chose to compile rather than interpret, for three
reasons: the analysis would be needed in three languages, users want
typed structs rather than names mapped to dynamic values, and flight
software shouldn't parse XML while it runs. None of these changes for
the programs that choice was made for. The run-time codec is for a
different kind of program, one that is given its XTCE when it runs, and:

- it is written once, in Rust, and other languages use it through
  interfaces (see `Interfaces to other languages`_);
- dynamic values are what such a program wants, since it doesn't know
  the mission when it is built;
- it is a software tool, never flown.

So the section of the tcs-xtce design, "Code generation or
interpretation", gains a paragraph saying that the generated codecs
remain the codecs for flight and for programs built for one mission,
and that the run-time codec exists for tools that read XTCE while they
run, with a link here.

Interfaces to other languages
-----------------------------

The run-time codec is written once, in Rust, and other languages reach
it through interfaces to that one implementation, not through ports of
it:

- **C**: ``libtcsxtce-parse`` (``libtcsxtce-parse.a`` and
  ``libtcsxtce-parse.so``), built from the crate
  ``rust/tcsxtce-parse-c`` with safer_ffi, so that the interface holds
  no unsafe code: functions with C linkage over opaque handles --
  ``xtce_dyn_mission``, ``xtce_dyn_store``, ``xtce_dyn_scratch``,
  ``xtce_dyn_monitor``, ``xtce_dyn_deframer`` and ``xtce_dyn_value_space`` --
  each with a function to free it. Every call that can fail returns an
  ``xtce_dyn_result`` by value, as Rust returns a ``Result``: a status
  (the ``XTCE_DYN_STATUS_`` constants), which error it is (the
  ``XTCE_DYN_ERROR_`` constants), and the numbers that error carries --
  the packet runtime's code, a count, the field or node it is about.
  The Rust codec's error enums are ``#[non_exhaustive]``; an error of a
  kind newer than the C interface is ``XTCE_DYN_STATUS_INTERNAL`` with
  ``XTCE_DYN_ERROR_UNKNOWN``, and a value of a kind newer than it can't
  be given at all. Calls that make an object give it through an out-parameter; calls
  that only look something up and can't fail keep plain returns.
  ``xtce_dyn_describe`` writes a result's message into a buffer the
  caller gives, as snprintf does, through the same ``Display`` code the
  Rust codec's errors use, naming the field or node if it is given the
  mission; it allocates nothing, and nothing is kept per thread. What
  the result can't hold, the call gives where the caller asks for it:
  every lookup -- by path or name, and of a stream -- takes an optional
  buffer, ``why``, and ``why_len``, into which a failure writes its
  whole message, naming the path and the places tried, as snprintf
  does, with the bytes the whole takes. Reading a mission gives the first
  issue's document, line and column in the result, and, where the caller
  asks for it, an ``xtce_dyn_read_error`` holding every issue, where each
  is and the reader's words, which the caller reads into its own buffers
  and frees. A call that
  writes text gives the bytes the whole text takes, so that a caller
  can measure it with no room and then make room once:
  ``xtce_dyn_algorithm`` through ``name_len`` and ``kind_len``, the
  others as their return.
  A meta-command's verifiers and significances, which
  ``Mission::verifiers``, ``Mission::significance`` and
  ``Mission::default_significance`` give as data, are given by index:
  ``xtce_dyn_verifier_count`` and ``xtce_dyn_significance_count`` count
  them, ``xtce_dyn_verifier`` and ``xtce_dyn_significance`` fill an
  ``xtce_dyn_verifier_info`` or ``xtce_dyn_significance_info`` with
  their numbers -- a stage, window kind, level or operator as an
  ``XTCE_DYN_`` code -- and ``xtce_dyn_verifier_text`` and
  ``xtce_dyn_significance_text`` write the text an ``XTCE_DYN_TEXT_``
  code chooses, through ``len``. A text that may be left out, such as a
  significance's ``reasonForWarning``, is written empty when it is, and
  a ``has_`` member of the numbers, here ``has_reason``, tells that from
  one given empty. A condition, a tree, is given
  flattened in pre-order, each node with its number of children, by
  ``xtce_dyn_verifier_condition`` and
  ``xtce_dyn_significance_condition`` and their ``_text`` partners;
  ``xtce_dyn_verifier_argument`` gives a verifier's argument
  restrictions, ``xtce_dyn_default_significance`` the place of the
  default significance among them all, and
  ``xtce_dyn_default_significance_at`` the place of each that
  ``Mission::default_significances`` gives, so that nothing is copied
  twice and nothing allocates.
  A meta-command's transmission constraints, parameters to set and
  alarm suspensions, from ``Mission::constraints``,
  ``Mission::parameters_to_set`` and ``Mission::alarm_suspensions``, are
  given by index in the same way, by ``xtce_dyn_constraint``,
  ``xtce_dyn_parameter_to_set`` and ``xtce_dyn_alarm_suspension``, with
  their ``_count`` and ``_text`` partners; a constraint's condition and
  argument restrictions come through ``xtce_dyn_constraint_condition``
  and ``xtce_dyn_constraint_argument``, which share the verifiers' code.
  A container's checks, from ``Mission::container_checks``, and the
  values its included containers' ArgumentAssignments assign, from
  ``Mission::included_assignments``, are given by index in the same
  way, by ``xtce_dyn_container_check`` and
  ``xtce_dyn_included_assignment``, with their ``_count`` and ``_text``
  partners; a slot that may be absent comes with a ``has_`` flag.
  ``xtce_dyn_interlock`` fills an ``xtce_dyn_interlock_info`` and says
  through ``has`` whether there is one, as
  ``xtce_dyn_default_significance`` does. A parameter to set's
  derivation is given as its items in postfix order, by
  ``xtce_dyn_parameter_to_set_postfix`` and its ``_text`` partner: each
  a value, the parameter being set, an operator, a parameter or an
  argument, as an ``XTCE_DYN_POSTFIX_`` code. A stage of verification
  -- an Interlock's ``verificationToWaitFor``, a ``setOnVerification``
  or a ``verifierToTriggerOn`` -- is an ``XTCE_DYN_VERIFICATION_`` code,
  in the order of the schema's VerifierEnumerationType: the
  ``XTCE_DYN_STAGE_`` codes name a VerifierSet's elements, and have none
  for ``release``.
  A BlockMetaCommand is looked up by path, as a meta-command is, by
  ``xtce_dyn_block_meta_command``, into an ``xtce_dyn_block`` handle;
  ``xtce_dyn_block_step`` gives each step's meta-command, as an
  ``xtce_dyn_node``, and how many argument values it gives, which
  ``xtce_dyn_block_step_argument`` writes, through the verifiers' code.
  None of them allocates. ``xtce_dyn_pack_block`` packs a block's
  packets, as ``--resolve-open block-packets`` reads a block, and gives
  each to a function; it allocates, and is for tools. A step's value
  that can't be given to its argument fails with
  ``XTCE_DYN_ERROR_BLOCK_STEP_VALUE``, naming the block, step and value
  in the result's numbers, and the step that failed goes into the
  caller's ``size_t``.
  ``xtce_dyn_space``, ``xtce_dyn_node``, ``xtce_dyn_slot``,
  ``xtce_dyn_slots`` and ``xtce_dyn_type`` are plain structs, the
  last given by ``xtce_dyn_slot_type``, ``xtce_dyn_parameter_type``
  and ``xtce_dyn_argument_type``
  and described by the ``xtce_dyn_type_`` functions; they are checked
  against the mission on every call, and every lookup takes a base
  SpaceSystem, as in Rust. A value is an ``xtce_dyn_datum``, made by
  the ``xtce_dyn_*_datum`` functions or given by the codec. A lone value
  of a type is encoded and decoded as an array of datums with
  ``xtce_dyn_encode`` and ``xtce_dyn_decode``, through an
  ``xtce_dyn_value_space``, without allocating; an integer wider than 64 bits
  is given as at most 16 bytes there. Once a mission's stores,
  scratches, monitors, streams and values are made, nothing else
  allocates, failures and their messages included, unless the mission
  was read with ``XTCE_DYN_DYNAMIC_ALLOCATIONS``:
  ``xtce_dyn_store_new`` gives a store room for the mission's largest
  packet, the most ``xtce_dyn_max_bytes`` gives of any of its containers
  and meta-commands, and for the bytes of its widest integer, so that
  ``xtce_dyn_pack`` and ``xtce_dyn_store_get`` don't. Every packet has a
  largest size, as a string or binary value whose document gives it no
  maximum is bounded by the mission's maximum field size; were a packet
  to need more room than its store has, packing would fail with
  ``XTCE_DYN_STATUS_INTERNAL`` rather than grow it.
  ``rust/tcsxtce-parse-c/tests/no_alloc.rs`` counts the allocations the
  C functions make, failures and their messages included. A function the application
  supplies takes a ``void *`` context and, optionally, a function that
  frees it; the codec keeps the context as its address, so that the
  mission may still be shared between threads. A CustomStream's
  decoding function gives what it decodes to ``xtce_dyn_emit`` while it
  runs. A stream keeps its mission alive, through the Rust codec's
  ``Mission::owned_stream``, so they may be freed in either order. The
  declarations are the run-time codec's section of
  ``cpp/include/tcsxtce.h``, written by hand, and ``make
  tcsxtce-h-check`` checks them against those safer_ffi makes of the
  library. ``cpp/tests/dyn_test.c`` packs and unpacks every vector of
  the demo mission through it.
- **C++**: the same library, through the C++ part of
  ``cpp/include/tcsxtce.h``, a C++23 layer over the C functions in
  namespace ``tcsxtce``, which an older C++ compiler doesn't see. ``Mission``, ``Store``, ``Scratch``, ``Monitor``,
  ``Deframer`` and ``ValueSpace`` own their C objects: each is made by
  a static ``make``, giving ``std::expected<T, tcsxtce::Error>``, is
  movable and not copyable, and frees its object when it goes. Every
  call that can fail gives a ``std::expected``; ``tcsxtce::Error``
  wraps the ``xtce_dyn_result`` and describes itself, into a buffer
  without allocating or as a string; for a lookup or a read, the string
  is the whole message the call gave. A lookup gives the C call room on
  the stack for its message, so that success allocates nothing, and asks
  again only for a message longer than that. ``Mission::verifiers``,
  ``significance``, ``default_significance``,
  ``default_significances``, ``constraints``,
  ``interlock``, ``parameters_to_set``, ``alarm_suspensions``,
  ``container_checks``, ``included_assignments`` and ``block_steps``
  rebuild the C calls' data as structs, each condition a tree again.
  ``cpp/tests/dyn_test.cpp``
  supplies the demo's algorithms as lambdas, one keeping a count
  through its context, and packs and unpacks every vector through
  it.
- **Python**: ``tcsxtce_parse.dynxtce``, part of the ``tcsxtce_parse``
  Python package, from the submodule ``dynxtce`` of its PyO3 extension
  module ``tcsxtce_parse._native``
  (``rust/tcsxtce-parse-python/src/dynxtce.rs``), as
  `tcs-xtce in Rust <rust-migration-design.html>`__ proposes for all of
  tcs-xtce's Python. It calls the Rust directly, not through the C API.
  Values are Python's own, the functions a mission's algorithms need are
  any callable (an exception one raises is raised from the codec's call
  that called it), and failures are raised as ``LookupError``,
  ``PacketError``, ``UnsupportedError``, ``InvalidError`` (a
  ``ValueError``, for documents with an issue in them) and
  ``SetError``; a mission that can't be read raises an exception that
  carries where each issue is, as ``document``, ``name``, ``line``,
  ``column`` and ``issues``. A ``Type``,
  from ``Mission.slot_type``, is a handle as a ``Slot`` is, and
  ``kind``, ``time``, ``labels``, ``calibrated`` and ``valid_range`` take
  either. An enumeration's value is its label, a ``str``, from
  ``Store.get`` and ``Mission.decode``, which raise ``PacketError`` for a
  value with no label; ``Store.set`` and ``Mission.encode`` take its
  label or its number, and ``Store.get_raw`` gives its number.
  ``Mission.encode`` and ``Mission.decode`` turn a lone value of a type,
  a list of its scalars, into bytes and back, making the storage they
  need each time unless they are given, as ``space``, a ``ValueSpace``
  that ``Mission.value_space`` made for the type once. A ``ValueSpace``
  holds the Rust ``ValueSpace`` behind a mutex, so that threads may
  share it, one call at a time. Rust's ``Mission::decode_each`` gives
  each enumeration's label, as ``Type::label`` does, for the Python
  interface to give. A ``Deframer``, from ``Mission.stream``, keeps its
  mission alive through ``Mission::owned_stream``, as C's stream does.
  ``Mission.verifiers``, ``Mission.significance``,
  ``Mission.default_significance``, ``Mission.default_significances``,
  ``Mission.constraints``, ``Mission.interlock``,
  ``Mission.parameters_to_set``, ``Mission.alarm_suspensions``,
  ``Mission.container_checks`` and ``Mission.included_assignments``,
  and ``Mission.block_steps`` for a
  ``Block`` from ``Mission.block``, give the Rust codec's data as
  ``dict`` objects keyed by its field names, each enum's variant named by
  ``"kind"``. ``python/tests/test_dynxtce.py`` supplies the demo's algorithms in
  Python and checks every vector's bytes and alarm levels.

Every language gets the same operations, and its answers are the Rust
codec's. CONTRIBUTING.md's rule that Rust, C/C++ and Python stay in
step is kept by the interfaces: a change to the run-time codec changes
all three of them, with tests in each.

Versions
========

The new crate starts at 0.8.0, the version the rest of tcs-xtce moves
to. ``ByteOrder`` and ``StringSpec`` gaining a lifetime changes
tcsxtce's API, so tcsxtce moves to 0.8.0 too, as any change to its API
changes its minor version.

Changes in 0.9.0, which break the API: ``Mission::reason`` and
``Mission::reason_as`` give a ``ReasonText`` where they gave a
``Cow<str>``, so that giving the text of a reason allocates nothing;
call ``to_string()`` on it for a ``String``. ``Mission::value_text_as``
and ``Mission::get_field_text_as`` take the ``Spelling`` an error names
a setting in, which ``value_text`` and ``get_field_text`` always gave
as the Rust library's.

Embedded Documentation
======================

The documentation made from the comments in the code, as HTML. Only
``make embedded-docs`` in the top directory makes it, into ``docs/api``,
which isn't committed, so these links work in a checkout once it has
run, not on the project's site.

`tcsxtce-parse <api/rust/tcsxtce_parse/index.html>`__
    The run-time codec, in its module ``dynxtce``, with the model it is
    built on.

`tcsxtce-parse-c <api/rust/tcsxtce_parse_c/index.html>`__
    The run-time codec's C ABI, ``libtcsxtce-parse``.

`tcsxtce-parse-python <api/rust-tcsxtce-parse-python/_native/index.html>`__
    The run-time codec's Python extension module.

`The C and C++ interface <api/c/html/tcsxtce_8h.html>`__
    ``tcsxtce.h``, whose ``xtce_dyn_`` functions are the run-time codec's.

`The Python package tcsxtce_parse <api/python/tcsxtce_parse.html>`__
    The run-time codec in Python, in its module ``dynxtce``.

Settled in review
=================

- The run-time codec is written only in Rust, with interfaces to C and
  C++ over one C API, and to Python through PyO3.
- It is built on ``tcs-xtce-model`` (now ``tcsxtce-parse``'s model),
  the parser's analysis moved to Rust and shared with the Rust parser,
  not on a port of its own.
- Aggregates and arrays of a fixed size are in the first phase.
- The XML tree and the resolved mission can both be freed. Nothing is
  leaked; field names are mapped in the interpreter's errors, and
  ``ByteOrder`` and ``StringSpec`` gain a lifetime.
- ``Mission`` resolves relative paths, with XTCE's rules, from a base
  the program gives as a ``SpaceSystemId`` handle; programs don't build
  absolute paths themselves. A failed lookup names every SpaceSystem
  it searched.

Questions for review
====================

None remain.

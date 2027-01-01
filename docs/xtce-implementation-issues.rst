======================================
Issues with other XTCE implementations
======================================

.. contents:: Contents
   :depth: 2
   :local:

Purpose
=======

This is a record of the places where other tools that read XTCE, and
the documents written for them, depart from the documents that define
XTCE: the OMG XTCE specifications and their schemas, and the CCSDS Blue
and Green Books. It is for anyone with documents written for one of those
tools who needs to know which of its readings XTCE doesn't give.

The issues in XTCE's own documents, where they say nothing, can be read
more than one way or contradict each other, are not here: `Issues in the
XTCE specifications <xtce-issues.html>`__ lists them, and an entry here
links to one where the tool's reading is one of several that document
allows.

Each entry says what the implementation does, and which statement of
XTCE's documents it departs from or which issue in them it bears on.
What is said of each tool was
found in its source and by running it, at the version named, or in the
documents themselves, which ``make samples-check`` fetches into
``tests/external/files`` (`tests/external/sources.txt` lists where each
comes from).

Yamcs
=====

Yamcs's XTCE loader and packet processing, read in its source and run on
the test documents in ``tests/interop`` (Yamcs 5.14.1, November 2026);
``tests/interop/tools/YamcsHarness.java`` is the program that ran it.

Elements
--------

Elements are matched by their names alone
   An element is read by its local name, whatever namespace it is in or
   none (``AbstractStaxReader.isStartElementWithName`` compares only
   ``getLocalPart()``), though the schema puts every element in XTCE's
   namespace, so documents in XTCE 1.1's or 1.2's namespace, or in none,
   are read as XTCE 1.3.

Bit and byte layout
-------------------

``bitOrder`` is never read
   ``leastSignificantBitFirst`` changes nothing, though the schema gives every
   encoding a ``bitOrder`` and the Element Description says which bit it sends
   first (`ambiguous 1 <xtce-issues.html#ambiguous-1>`__ is only about whether
   that is each byte's or the whole value's).

``byteOrder`` only on integers and floats, and no byte order list
   ``byteOrder`` is read only on integer and float encodings, and only as
   ``mostSignificantByteFirst`` or ``leastSignificantByteFirst``; a byte
   order list, which XTCE 1.2 and 1.3 allow in the attribute and XTCE 1.1
   (which tcs-xtce doesn't read) as ``ByteOrderList`` (`contradictory 3
   <xtce-issues.html#contradictory-3>`__), is refused ("Unsupported
   byteOrder").

Little-endian fields laid out as C bit fields
   A little-endian field is laid out as a C bit field on a little-endian
   machine: its bit ``i`` is bit ``p + i`` of the packet, counted from
   the least significant end of each byte. Yamcs's manual says the same,
   for values of at most 4 bytes ("Little Endian Parameter Encoding").
   Only whole bytes starting on a byte boundary come out as the Element
   Description's byte order gives, and ``bitOrder`` is ignored. A value
   that isn't whole bytes, which XTCE leaves open (`undefined 3
   <xtce-issues.html#undefined-3>`__), is moved off the bits its location
   gives: a 12-bit value at bit 3 occupies bits 3 to 14, but Yamcs reads
   bits 0 to 4 and 9 to 15.

Fields of both byte orders in one byte overwrite each other
   A big-endian and a little-endian field that share a byte overwrite
   each other's bits (`undefined 2 <xtce-issues.html#undefined-2>`__).

Strings and binary on byte boundaries; a size tag's byte order
   Strings and binary must start on a byte boundary and be whole bytes,
   and a terminator is one byte. A string's size tag is written big
   endian but read in whatever byte order the field before it left.
   Binary data of a fixed size that isn't whole bytes is taken all the
   same, and read and written as its whole bytes alone, its
   ``SizeInBits`` divided by 8 and rounded down, so the next entry starts
   before the value's last bits, where every reading of `incomplete 6
   <xtce-issues.html#incomplete-6>`__ has the value occupy at least its
   ``SizeInBits`` (``DataEncodingDecoder.java``, line 274, and
   ``DataEncodingEncoder.java``, line 313).

Character sets and byte order marks
   ``byteOrder`` is never read on strings, so the character set alone
   decides, through Java: ``UTF-16`` is written with the mark ``FE FF``
   and read with or without one (big endian without); ``UTF-32`` is
   written with no mark, where the Element Description says the encoded
   bits "must be prepended with a Byte Order Mark". Any character set
   name Java knows is accepted, where the schema lists ten
   (`contradictory 4 <xtce-issues.html#contradictory-4>`__). Writing
   ``UTF-16`` big endian whatever ``byteOrder`` says reads an open point,
   which of the mark and ``byteOrder`` wins (`contradictory 1
   <xtce-issues.html#contradictory-1>`__).

A container's ``BinaryEncoding``
   "BinaryEncoding not supported in the container definitions" (Yamcs's manual):
   a command is written into a zeroed buffer and isn't padded to its container's
   ``SizeInBits``, which the schema gives as the container's size
   (`contradictory 2 <xtce-issues.html#contradictory-2>`__, `ambiguous 9
   <xtce-issues.html#ambiguous-9>`__, which are only about what else it may hold
   and which entries it counts).

``FixedValueEntry``
   It keeps the low ``sizeInBits`` bits of its value, and refuses a
   value with fewer bits than its size (`ambiguous 3
   <xtce-issues.html#ambiguous-3>`__). It is never checked when decoding,
   and a telemetry container holding one fails when processed.

Types and encodings
-------------------

Sizes and formats
   Integers are at most 64 bits, and ``BCD`` and ``packedBCD`` are
   refused, though the schema allows both. Floats are IEEE 754 of 32 or
   64 bits, or MIL-STD-1750A of 32 or 48; decoding a 48-bit
   MIL-STD-1750A value reads 64 bits.

``RelativeTimeParameterType`` is skipped
   A relative time parameter, which XTCE defines, is not read.

Booleans held as strings
   A string boolean is true for anything but an empty string, ``0`` or
   the zero string (ignoring case), where the schema gives two strings,
   ``oneStringValue`` and ``zeroStringValue`` (`undefined 13
   <xtce-issues.html#undefined-13>`__).

Rounding to an integer
   A calibrated value becomes an integer by Java's ``Math.round``, a
   negative one 0 for an unsigned type, and a float without a calibrator
   by a cast, which truncates (`undefined 14
   <xtce-issues.html#undefined-14>`__).

A spline that doesn't extrapolate
   A spline calibrator extends its first or last segment to a raw value
   outside its points whatever its ``extrapolate`` says
   (``SplineCalibratorProc.calibrate``, lines 22 to 47, which never reads
   it), so a spline with ``extrapolate`` false, its default, gives
   such a value one, where neither reading of `undefined 96
   <xtce-issues.html#undefined-96>`__, refusing it or taking the nearer
   end point's value, does; the Element Description says only that with
   ``extrapolate`` true "the values after the end points of the specified
   spline will be extrapolated" (660.1-G-2, 4.3.2.2.6.2.5, p. 4-41).

A spline's ``order`` is never read
   Every segment of a spline calibrator is a straight line between its
   two points, whatever the spline's ``order`` or a point's own
   ``order`` says: ``XtceStaxReader.readSplineCalibrator`` and
   ``readSplinePoint`` read only each point's ``raw`` and
   ``calibrated``. A spline of order 0, which the schema defines as
   flat between its points, is interpolated linearly, and so is one of
   order 2 or more, which `ambiguous 6
   <xtce-issues.html#ambiguous-6>`__ leaves open. Checked at Yamcs
   5.14.2.

Spline points sorted, and two at one raw value
   The points are sorted by raw value, stably, so that two at one raw
   value keep their order in the document (the ``SplineCalibrator``
   constructor; ``SplinePoint.compareTo`` compares raw values alone).
   ``SplineCalibratorProc.calibrate`` takes the first point whose raw
   value is at least the one calibrated, and draws a line from the point
   before it. So of two points at one raw value, the earlier in the
   document gives the value at it and the later applies only above it,
   one reading of `undefined 118 <xtce-issues.html#undefined-118>`__,
   which tcs-xtce gives with ``--resolve-open
   spline-point-order:step-above`` or ``--match-implementation
   spline-point-order:yamcs``. Where the two lowest points share a raw
   value, the line drawn between them for that raw value and every one
   below it divides by zero, giving NaN (or an infinity), and so does
   the line for a raw value above the two highest points where they
   share one; an
   integer type then gets 0, or some other integer, from
   ``Math.round``, with no error. tcs-xtce refuses such splines rather
   than copy it. Checked at Yamcs 5.14.2.

A command's calibrator applied forwards
   Encoding a command's argument evaluates its type's calibrator on the
   engineering value to give the raw value
   (``ProcessorData.getDecalibrator`` gives the same calibrator decoding
   uses, and
   ``NumericCalibratorProc.decalibrate`` evaluates it), the Element
   Description's side of `contradictory 57
   <xtce-issues.html#contradictory-57>`__, which tcs-xtce gives with
   ``--match-implementation command-calibrator:yamcs``. Checked at Yamcs
   5.14.2.

A calibrator's ``ThisParameterOperand`` is its input
   A ``MathOperationCalibrator``'s ``ThisParameterOperand`` is the raw
   value being calibrated: ``MathOperationCalibratorFactory`` pushes the
   calibrator's input for it (``yamcs-core``, around line 98), and
   ``XtceStaxReader`` refuses a ``ParameterInstanceRefOperand`` in a
   calibrator (``yamcs-xtce``, around line 1545), so the operand is the
   only way a calibrator reaches its input. The schema calls the operand
   "the calibrator's value only" and sends the raw value to a
   ``ParameterInstanceRefOperand`` (XTCE 1.3 schema, line 2866), so it
   is a calibrated value (`ambiguous 5
   <xtce-issues.html#ambiguous-5>`__), which tcs-xtce refuses by default;
   ``--match-implementation calibrator-this:yamcs`` copies Yamcs.
   Checked at Yamcs 5.14.2.

The size of a string
   Yamcs's manual says a string's ``maxSizeInBits`` "refers to the size
   of the buffer", so the size tag and terminator are inside it
   (`undefined 12 <xtce-issues.html#undefined-12>`__).

Inheriting through ``baseType``
   A type keeps its base type's attributes only where it gives none,
   takes its base type's enumerations, alarms and context calibrators
   only if it gives none of its own, and fills in what its data encoding
   leaves out from its base type's, if that is of the same kind. That
   follows the schema's "any of which may be redefined" for attributes,
   but not the Element Description's Tables 4-1 and 4-2 for elements
   (`contradictory 9 <xtce-issues.html#contradictory-9>`__), which
   tcs-xtce follows; ``--match-implementation base-type-merge:yamcs``
   copies Yamcs. ``XtceStaxReader.readParameterBaseTypeAttributes`` and
   ``readArgumentBaseTypeAttributes`` record the base type, and
   ``BaseDataType.Builder.setBaseType`` links the type's encoding to
   the base type's. Checked at Yamcs 5.14.2.

Arrays as aggregate members
   A ``Member`` may be of an array type, laid out packed, with no
   alignment or padding, as the Element Description allows and the
   schema's annotation of ``MemberType`` doesn't (`contradictory 77
   <xtce-issues.html#contradictory-77>`__).

JSON initial values
   An array's or an aggregate's ``initialValue`` is read with Gson's
   lenient JSON reader, and each element or member as text: a boolean
   as one of its type's strings, ignoring case, so ``true`` only where
   those are ``True`` and ``False``; a number as the label its digits
   spell, unchecked, for an enumeration; and an array of any length,
   which a command then refuses to send unless its size is fixed by
   another argument. An aggregate type's ``initialValue``, and an array
   parameter type's, are not read (``AggregateDataType.fromJson``,
   ``ArrayDataType.toArray``, checked at Yamcs 5.14.3-SNAPSHOT). The
   schema gives it in "JSON syntax", which has ``true`` and ``false`` and
   numbers that aren't strings (`undefined 53
   <xtce-issues.html#undefined-53>`__).

An array member counted by another member
   Since Yamcs 5.11.9, in a command, an ``ArgumentInstanceRef`` that
   gives an array's size is looked up first among the members of the
   aggregates that enclose it, innermost first, by name, before or after
   the array (``TcProcessingContext.getAggregateReference``); a member
   with no value is set from the array's length, and one whose value
   differs from it is an error. XTCE's ``ArgumentInstanceRef`` names an
   argument. In telemetry a reference is never a member. In a command,
   Yamcs refuses an array of more than one dimension, a dimension from a
   ``ParameterInstanceRef``, and one from a raw value.

Containers, commands and names
------------------------------

Abstract containers and the bases of packets
   Every container a packet is extracted as goes into the result, an
   abstract one too (``SequenceContainerProcessor.extract``, line 32),
   and extraction then goes on into every container derived from it whose
   criteria match (lines 107 to 112). So a packet whose base isn't
   abstract is reported as the base and the derived container both,
   tcs-xtce's ``non-abstract-base:both`` (`ambiguous 24
   <xtce-issues.html#ambiguous-24>`__); but an abstract container is
   reported too, where the Element Description says "Abstract containers
   do not create concrete instances or new entities themselves"
   (660.1-G-2, 4.3.4.9.5.2, p. 4-152), and a packet that two derived
   containers match is reported as both.

A container's checks are never made
   A container's ``BinaryEncoding`` is read only for its size
   (``XtceStaxReader.readSequenceContainer``, lines 2482 to 2484, checked
   at Yamcs 5.14.2): its ``ErrorDetectCorrect`` checks are neither
   verified when decoding nor computed when encoding, though the schema
   says the check is "used with this container". So an abstract container
   that Yamcs reports as a packet (see above) whose check's field only the
   containers derived from it hold, where XTCE says nothing of what such a
   packet does with the check (`undefined 178
   <xtce-issues.html#undefined-178>`__), is read without it, with no
   warning; tcs-xtce never makes an abstract container a packet, so the
   point isn't reached, and offers no ``--match-implementation`` for
   it, as Yamcs never makes any container's checks.

Instance 0
   Since Yamcs 5.10.4 each reference counts its instance from where its
   ``relativeTo`` says, and the reader sets it by the element: a
   ``ParameterInstanceRef``, as in a ``DynamicValue`` or a condition's
   ``ParameterInstanceRef``, counts from the start of the packet, so
   instance 0 is the first value in the packet and a negative instance
   finds no value; a ``Comparison``'s ``parameterRef`` takes the value
   inserted last; a ``MathOperation``'s input counts from the start of
   the packet, and negative instances reach earlier packets; an
   ``IndirectParameterRefEntry``'s counts back from the entry. The
   Element Description and the schema each give instance 0 one meaning
   everywhere (`contradictory 28 <xtce-issues.html#contradictory-28>`__).
   tcs-xtce offers no resolution that mixes them as Yamcs does.

A derived container's criteria tested before its entries
   A derived container's ``RestrictionCriteria`` are tested once its
   base's entries are decoded and before its own are
   (``SequenceContainerProcessor.extract``). Each value they name is the
   one decoded in the packet so far, or else the last received in an
   earlier packet (``MatchCriteriaEvaluatorFactory.resolveParameter``);
   with neither, the criteria don't match. So criteria on the derived
   container's own entries are tested against an earlier packet's
   values, where tcs-xtce decodes the entries first and then tests the
   criteria (`contradictory 17
   <xtce-issues.html#contradictory-17>`__); copying it, under
   ``--match-implementation``, needs the store of values across packets
   that ``--resolve-open forward-condition:history`` is planned on.
   Checked at Yamcs
   5.14.3-SNAPSHOT (commit 36b935a, December 2026).

Relative paths searched upward
   A relative path that doesn't start with ``.`` or ``..`` is looked up
   from the SpaceSystem it is in, then from each enclosing one, as an
   unqualified name is (``ReferenceFinder``). The Element Description
   (3.3.1 b) says "a qualified NameReference refers to an item
   specifically pointed to by the path", but it is informative, and the
   specification and schemas don't say where a relative path is looked
   for from, so this is one reading of `undefined 91
   <xtce-issues.html#undefined-91>`__. A document written for Yamcs
   therefore needs an absolute path, or one from the SpaceSystem the
   reference is in, for any other reader that takes the Element
   Description's reading.

A meta-command always extends its base's container
   A meta-command with a ``BaseMetaCommand`` always extends its base's
   container, and a ``BaseContainer`` of its ``CommandContainer`` isn't
   encoded at all, where the Element Description says the container is
   inherited only through that ``BaseContainer`` (`contradictory 25
   <xtce-issues.html#contradictory-25>`__;
   ``MetaCommandContainerProcessor.encode``, lines 38 to 54, checked at
   Yamcs 5.14.2). tcs-xtce copies it only with
   ``--match-implementation command-container-base:yamcs``.

A transmission constraint holds a command until it is true
   A command with a ``TransmissionConstraint`` is held until the
   constraint's condition is true, and fails if its ``timeOut`` passes
   first (``CommandQueueManager.TransmissionConstraintChecker.check``,
   checked at Yamcs 5.14.3-SNAPSHOT, commit 36b935a, December 2026, and
   at Yamcs 5.14.2): the Element Description's reading of `contradictory
   64 <xtce-issues.html#contradictory-64>`__. The specification and the
   schema say the constraint may block the command while its condition
   is true, as tcs-xtce reports it; ``--match-implementation
   constraint-sense:yamcs`` reports Yamcs's reading instead.

A base meta-command's verifier of a stage is kept
   When Yamcs verifies a command, ``CommandVerificationHandler`` collects
   the base meta-command's verifiers first, then adds each of the
   derived command's only if no verifier of its stage is there yet: the
   base's verifier of a stage is kept, the derived command's of the same
   stage is dropped, and of several Complete verifiers on one command
   only the first is used. Its own ``MetaCommand`` class says otherwise,
   quoting the Element Description ("Same verifiers are overridden by
   the child") and the schema ("All others will override a verifier
   defined in a Base MetaCommand"), and so do the schema, the
   specification and the Element Description, which differ only on how
   Complete and Execution verifiers combine (`contradictory 66
   <xtce-issues.html#contradictory-66>`__). tcs-xtce offers each of
   those three readings, not Yamcs's.

A ground parameter is a telemetered one
   Yamcs's ``DataSource`` enumeration says that a parameter whose
   ``dataSource`` is ``ground`` is, from Yamcs's point of view, the same
   as a telemetered one (``DataSource.java``, lines 14-18), and a
   container that places one decodes it as any other. XTCE doesn't say
   what a container that places a ``ground``, ``derived`` or ``local``
   parameter means (`undefined 170 <xtce-issues.html#undefined-170>`__);
   ``--match-implementation packet-data-source:yamcs`` copies Yamcs's
   reading of ``ground``. Checked at Yamcs 5.14.2.

The condition of an argument's entry is never read
   ``XtceStaxReader`` skips the ``IncludeCondition`` of an
   ``ArgumentRefEntry`` and of a ``FixedValueEntry`` unread (lines
   4018-4019 and 4050-4051), so the entry is always in the command,
   whatever its condition compares; it reads that of a
   ``ParameterRefEntry`` or a ``ContainerRefEntry``, and skips an
   ``ArrayArgumentRefEntry`` whole (line 2556). Where the condition
   compares an argument no entry places, XTCE has it compare the value
   the command is built with (`undefined 171
   <xtce-issues.html#undefined-171>`__);
   ``--match-implementation condition-unplaced-argument:yamcs`` copies
   Yamcs's leaving the condition out there, and only there. Checked at
   Yamcs 5.14.2.

A constant keeps its first value
   Yamcs puts the initial value of each parameter whose ``dataSource`` is
   ``constant`` in its last-value cache when the cache is made
   (``ProcessorData.java``, lines 137-143), and gives that value for the
   constant ever after (``LastValueCache.java``, lines 43-45). A packet
   that holds another value of the constant delivers it to the
   processor's subscribers (``ParameterProcessorManager.java``, line 256),
   and the cache then refuses it with an exception (line 258;
   ``LastValueCache.java``, lines 162-163), which also keeps the values
   decoded after it in the packet out of the cache; Yamcs logs it. What
   such a packet means is open in XTCE (`undefined 176
   <xtce-issues.html#undefined-176>`__); ``--match-implementation
   constant-changed:yamcs`` copies the delivering and the keeping of the
   first value, not the exception's side effects. Checked at Yamcs
   5.14.2.

An assignment to part of an argument names no argument
   ``MetaCommandProcessor`` matches each ``ArgumentAssignment`` of a
   ``BaseMetaCommand`` to an argument by the argument's whole name, so
   that one naming an element or member of an argument (``x[0]``,
   ``x.m``), which XTCE 1.3 allows, assigns nothing. Where a list assigns
   an argument whole and a part of it too, the whole value holds and the
   part is left out. What the part's value is there is open in XTCE
   (`undefined 173 <xtce-issues.html#undefined-173>`__);
   ``--match-implementation assignment-whole-and-part:yamcs`` copies
   Yamcs's reading, with ``--resolve-open assignment-whole-value:json``
   to read the whole value. Checked at Yamcs 5.14.2.

An argument assigned twice is refused only when the command is built
   ``XtceStaxReader.readArgumentAssignmentList`` (yamcs-xtce, lines
   3640-3655) adds each ``ArgumentAssignment`` of a list to the
   meta-command as it is read (``MetaCommand.addArgumentAssignment``,
   lines 278-283), without looking for one that names the same argument,
   so a document whose list assigns an argument twice loads.
   ``MetaCommand.getEffectiveArgumentAssignmentList`` (lines 172-184)
   joins the lists of the meta-command and of each of its bases, the
   topmost base's first. ``MetaCommandProcessor.buildCommand``
   (yamcs-core, lines 62-72) then starts from the values given when the
   command is sent and adds the joined list's assignments one by one,
   refusing the command with "Cannot overwrite the argument ... which is
   defined in the inheritance assignment list" when an argument already
   has a value. The message thus comes from any of three clashes: a
   value sent for an argument that a list assigns; a list that assigns
   one argument twice, the second assignment finding the first's value
   (`undefined 172 <xtce-issues.html#undefined-172>`__); and a derived
   meta-command that assigns an argument a base meta-command assigns
   too, though the class comment of ``MetaCommand`` (lines 25-27) and
   the Element Description's Table 4-20 have the derived assignment
   take the base's place. Each is refused when the command is built,
   not when the document is read. Checked at Yamcs 5.14.2.

An aggregate's whole value in an assignment may leave members out
   ``AggregateDataType.convertType`` reads an aggregate argument's whole
   value, an ``argumentValue`` among them, as JSON, and a member the JSON
   leaves out takes the member's ``initialValue``, or its type's
   (``fromJson``, lines 159-188). XTCE gives no form for such an
   ``argumentValue`` (`undefined 179 <xtce-issues.html#undefined-179>`__);
   tcs-xtce's ``--resolve-open assignment-whole-value:json`` reads it as
   JSON too, but refuses a member left out, as the assignment fixes the
   whole value. Nothing copies Yamcs's filling-in. Checked at Yamcs
   5.14.2.

Alarms
------

Alarm range bounds and ``rangeForm``
   An alarm range's bounds are the normal values': with
   ``minInclusive="-5" maxInclusive="5"``, -5 and 5 are normal, where the
   Element Description's example puts an inclusive bound in alarm, which
   settles a point the specification and schema leave open (`ambiguous 13
   <xtce-issues.html#ambiguous-13>`__; Yamcs 5.14.2's
   ``DoubleRange.fromXtceComplement`` and ``DoubleRange.inRange``). It
   never reads ``rangeForm``, so every range is of the outside form, the
   schema's default (`contradictory 33 <xtce-issues.html#contradictory-33>`__).

Extensions
----------

Documents written for Yamcs may also use constructs XTCE doesn't define,
which Yamcs adds on purpose: ``Yamcs:EmbeddedTc``, binary data of size
``-1``, ``_yamcs_ignore``, members named with ``/`` and others.
`Extensions to XTCE in other implementations
<xtce-extensions.html#yamcs>`__ lists them.

space_packet_parser
===================

LASP's space_packet_parser (6.2.0, November 2026), a Python decoder,
read in its source and run on the test documents in ``tests/interop``
(``tests/interop/tools/spp_harness.py``). It decodes only; it can't
encode packets.

``bitOrder`` is ignored
   As in Yamcs, above.

Little-endian values reversed as bit strings
   A ``leastSignificantByteFirst`` integer is read from its own bits, at
   its location, as a big-endian bit string, and its bytes, padded to
   whole bytes, reversed. For values of a byte or less, and whole bytes
   anywhere, that gives the values the Element Description's byte order
   gives. For other values, of which XTCE leaves the layout open
   (`undefined 3 <xtce-issues.html#undefined-3>`__), it is no reading
   the texts allow, as its values may need more bits than the field,
   where the schema makes ``sizeInBits`` the bits of the raw encoding:
   13 bits holding ``0x0123`` read as ``0x2301``. Checked at
   space_packet_parser 6.2.0 (``xtce/encodings.py``,
   ``IntegerDataEncoding._get_raw_value``); tcs-xtce copies it with
   ``--match-implementation partial-byte-order:spp``.

No byte order mark
   ``UTF-16`` and ``UTF-32`` need a byte order, from ``byteOrder`` or the
   character set's name, and a byte order mark isn't detected, where the
   Element Description says the encoded bits "must be prepended with a
   Byte Order Mark" (`contradictory 1
   <xtce-issues.html#contradictory-1>`__ is only about which byte order
   wins).

libxml2
=======

libxml2 (2.15.2, December 2026), the XML library ``xmllint`` is built
on, run as ``xmllint --schema`` to validate documents against the XTCE
1.3 schema. It isn't a reader of XTCE, but tools rely on its validation
to say whether a document is valid XTCE, as ``make editor-check`` does.

References with a path matched wrongly
   ``ExpandedNameReferenceWithPathType``'s pattern, the type of every
   ``parameterRef`` and ``outputParameterRef``, is matched as no reading
   of it gives: ``a[1]``, ``a.b`` and ``S/a[1]`` are taken, as the type's
   annotation reads them but its pattern doesn't (`contradictory 89
   <xtce-issues.html#contradictory-89>`__), and so is ``a[1]x``, which
   matches neither. ``a[]``, ``a.`` and ``a..b`` are refused, as they
   should be. Python's ``re.fullmatch`` refuses ``a[1]`` and ``a[1]x``,
   as XML Schema reads the pattern. The cause is general: in a group
   repeated with ``*`` whose content is a literal followed by a
   parenthesized group repeated with ``*`` or ``+``, libxml2 skips the
   literal, so that ``(a(b)*)*`` matches ``b``. No other pattern of the
   XTCE 1.3 or 1.2 schema is affected, as tcs-xtce's test
   ``rust/tcsxtce-parse/tests/schema_patterns.rs`` measures.

Public documents
================

The public XTCE documents that ``tests/external/sources.txt`` lists,
which ``make samples-check`` fetches, depart from XTCE's documents in
these places:

Binary data of size ``-1``
   ``yamcs/VariableBinary.xml``, ``yamcs/embedded-tc.xml`` and
   ``yamcs-examples/pus.xml`` have binary types with a ``SizeInBits``
   of ``-1``, which XTCE gives no meaning (`undefined 52
   <xtce-issues.html#undefined-52>`__); ``pus.xml``'s ``EmbeddedTcType``,
   used by ``pus19.xml``, also carries ``Yamcs:EmbeddedTc`` (see
   `Yamcs's extensions <xtce-extensions.html#yamcs>`__).
   ``--match-implementation negative-size:yamcs`` reads them much as Yamcs
   does, but for ``Yamcs:EmbeddedTc``.

``yamcs/strings-cmd.xml``
   Two string sizes from ``_yamcs_ignore``, which the document's own
   comment calls a workaround for XTCE's mandating a dynamic value (see
   `Yamcs's extensions <xtce-extensions.html#yamcs>`__).

``yamcs-examples/pus20.xml``
   A reference to ``number_of_parameters``, which no document of the
   PUS example defines, and a ``BaseMetaCommand`` of ``/PUS/pus-tc``,
   defined in ``pus.xml``, so the document can't be read alone.

``yamcs-examples/packet-viewer.xml``, ``yamcs-quickstart/xtce.xml``
   A ``SequenceContainer`` named ``CCSDSPacket`` and, in the same
   SpaceSystem, a ``MetaCommand`` whose ``CommandContainer`` has the same
   name, which the Element Description's one namespace for containers
   forbids (`ambiguous 12 <xtce-issues.html#ambiguous-12>`__). Both also
   refer to members of aggregate parameters with ``/``, as
   ``CCSDS_Packet_ID/Version`` (see `Yamcs's extensions
   <xtce-extensions.html#yamcs>`__).

``yamcs-cfs/CFE_EVS.xml``
   Thirty-two aggregate members named with brackets, from
   ``AppData[0]`` on, which the schema's ``NameType`` forbids
   (`contradictory 32 <xtce-issues.html#contradictory-32>`__); xmllint
   finds the same. Its references to the CCSDS
   headers, as ``cfs-ccsds/cfs-cmd``, are relative paths from
   ``/CFE_EVS`` to a SpaceSystem that ``cfs-ccsds.xml`` makes a root,
   ``/cfs-ccsds``: they name ``/CFE_EVS/cfs-ccsds/cfs-cmd``, which
   doesn't exist, and only Yamcs's upward search finds them (see
   Relative paths searched upward, above).

Some of the other documents break the XTCE schema too, as xmllint
reports; ``tests/external/expected.txt`` marks them "schema invalid",
or "facets only" where they break only a pattern or range of a simple
type.

Other implementations
=====================

XTCE Tools (xtcetools) and OpenC3 COSMOS also read XTCE; they haven't
been examined, so nothing is said of them here.

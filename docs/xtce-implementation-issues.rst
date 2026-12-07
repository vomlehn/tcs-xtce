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
and Green Books. It is for users of tcs-xtce who have documents written
for one of those tools, and need to know which of their readings XTCE
doesn't give and how tcs-xtce reads such a document.

The issues in XTCE's own documents, where they say nothing, can be read
more than one way or contradict each other, are not here: `Issues in the
XTCE specifications <xtce-issues.html>`__ lists them, and an entry here
links to one where the tool's reading is one of several that document
allows. What tcs-xtce does is in the `tcs-xtce manual
<tcs-xtce.html>`__; the readings of other tools that tcs-xtce can copy,
for documents written for them, are its ``--resolve-open`` choices
(`Resolving open issues: --resolve-open
<tcs-xtce.html#resolving-open-issues-resolve-open>`__), which are never
the default.

Each entry says what the implementation does, which statement of XTCE's
documents it departs from (or which issue in them it bears on), and how
tcs-xtce reads a document written for it. What is said of each tool was
found in its source and by running it, at the version named, or in the
documents themselves, which ``make samples-check`` fetches into
``tests/external/files`` (`tests/external/sources.txt` lists where each
comes from).

Yamcs
=====

Yamcs's XTCE loader and packet processing, read in its source and run on
the test documents in ``tests/interop`` (Yamcs 5.14.1, November 2026);
``tests/interop/tools/YamcsHarness.java`` is the program that ran it.
Where XTCE leaves a point open, tcs-xtce takes Yamcs's reading of it
with::

   --resolve-open=fixed-value-short:refuse,base-type:yamcs
   --resolve-open=alarm-bounds:yamcs,command-base:yamcs

Where Yamcs departs from a clear statement of XTCE, tcs-xtce doesn't copy
it: the resolutions that did were removed (see `Possible Future
Extensions <tcs-xtce.html#possible-future-extensions>`__), so tcs-xtce's
values differ from Yamcs's for ``leastSignificantBitFirst`` fields and
for little-endian ones off a byte boundary (see `How the implementations
compare <tcs-xtce.html#how-the-implementations-compare>`__). Nor does it
copy the errors listed below as such, or refuse what Yamcs refuses that
tcs-xtce supports.

Bit and byte layout
-------------------

``bitOrder`` is never read
   ``leastSignificantBitFirst`` changes nothing, though the schema gives every
   encoding a ``bitOrder`` and the Element Description says which bit it sends
   first (`ambiguous 1 <xtce-issues.html#ambiguous-1>`__ is only about whether
   that is each byte's or the whole value's). tcs-xtce follows the Element
   Description; ``--resolve-open bit-order:ignore``, which copied this, was
   removed, as it departs from XTCE (see `Possible Future Extensions
   <tcs-xtce.html#possible-future-extensions>`__).

``byteOrder`` only on integers and floats, and no byte order list
   ``byteOrder`` is read only on integer and float encodings, and only as
   ``mostSignificantByteFirst`` or ``leastSignificantByteFirst``; a byte
   order list, which XTCE 1.2 and 1.3 allow in the attribute and XTCE 1.1
   as ``ByteOrderList`` (`contradictory 3
   <xtce-issues.html#contradictory-3>`__), is refused ("Unsupported
   byteOrder"). tcs-xtce reads byte order lists.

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
   bits 0 to 4 and 9 to 15. So tcs-xtce offers no part of this layout;
   ``--resolve-open little-endian:yamcs``, which copied it, was removed,
   as it departs from XTCE (see `Possible Future Extensions
   <tcs-xtce.html#possible-future-extensions>`__).

Fields of both byte orders in one byte overwrite each other
   A big-endian and a little-endian field that share a byte overwrite
   each other's bits (`undefined 2 <xtce-issues.html#undefined-2>`__).
   tcs-xtce doesn't copy this.

Strings and binary on byte boundaries; a size tag's byte order
   Strings and binary must start on a byte boundary and be whole bytes,
   and a terminator is one byte. A string's size tag is written big
   endian but read in whatever byte order the field before it left.
   tcs-xtce places them anywhere, and doesn't copy the size tag's order.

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
   <xtce-issues.html#contradictory-1>`__): tcs-xtce takes it with
   ``--resolve-open byte-order-mark:big-endian``, which writes ``UTF-32``
   so too, with its mark. tcs-xtce always writes the mark and refuses a
   string without one, and refuses a character set the schema doesn't
   list; ``--resolve-open byte-order-mark:yamcs``, which copied Java's
   marks, was removed, as it departs from XTCE (see `Possible Future
   Extensions <tcs-xtce.html#possible-future-extensions>`__).

A container's ``BinaryEncoding``
   "BinaryEncoding not supported in the container definitions" (Yamcs's manual):
   a command is written into a zeroed buffer and isn't padded to its container's
   ``SizeInBits``, which the schema gives as the container's size
   (`contradictory 2 <xtce-issues.html#contradictory-2>`__, `ambiguous 9
   <xtce-issues.html#ambiguous-9>`__, which are only about what else it may hold
   and which entries it counts). tcs-xtce pads the command; ``--resolve-open
   container-size:none``, which didn't, was removed, as it departs from XTCE
   (see `Possible Future Extensions
   <tcs-xtce.html#possible-future-extensions>`__).

``FixedValueEntry``
   It keeps the low ``sizeInBits`` bits of its value, and refuses a
   value with fewer bits than its size (`ambiguous 3
   <xtce-issues.html#ambiguous-3>`__). It is never checked when decoding,
   and a telemetry container holding one fails when processed. tcs-xtce
   takes Yamcs's refusal, a reading of ambiguous 3, with
   ``--resolve-open fixed-value-short:refuse``.

Types and encodings
-------------------

Sizes and formats
   Integers are at most 64 bits, and ``BCD`` and ``packedBCD`` are
   refused, though the schema allows both. Floats are IEEE 754 of 32 or
   64 bits, or MIL-STD-1750A of 32 or 48; decoding a 48-bit
   MIL-STD-1750A value reads 64 bits. tcs-xtce supports these, and
   doesn't copy the 48-bit read.

``RelativeTimeParameterType`` is skipped
   tcs-xtce supports relative times.

Booleans held as strings
   A string boolean is true for anything but an empty string, ``0`` or
   the zero string (ignoring case), where the schema gives two strings,
   ``oneStringValue`` and ``zeroStringValue`` (`undefined 13
   <xtce-issues.html#undefined-13>`__). tcs-xtce refuses any other
   string (`its reading <tcs-xtce.html#reading-undefined-13>`__).

Rounding to an integer
   A calibrated value becomes an integer by Java's ``Math.round``, a
   negative one 0 for an unsigned type, and a float without a calibrator
   by a cast, which truncates (`undefined 14
   <xtce-issues.html#undefined-14>`__). This is tcs-xtce's default too.

The size of a string
   Yamcs's manual says a string's ``maxSizeInBits`` "refers to the size
   of the buffer", so the size tag and terminator are inside it
   (`undefined 12 <xtce-issues.html#undefined-12>`__), as tcs-xtce reads
   it.

Inheriting through ``baseType``
   A type keeps its base type's attributes only where it gives none,
   takes its base type's enumerations, alarms and context calibrators
   only if it gives none of its own, and fills in what its data encoding
   leaves out from its base type's, if that is of the same kind. That
   follows the schema's "any of which may be redefined" for attributes,
   but not the Element Description's Tables 4-1 and 4-2 for elements
   (`contradictory 9 <xtce-issues.html#contradictory-9>`__). tcs-xtce
   takes Yamcs's reading, the schema's side of contradictory 9, with
   ``--resolve-open base-type:yamcs``.

Containers, commands and names
------------------------------

Instance 0
   A ``ParameterInstanceRef``'s instance 0 is the first value in the
   packet in a ``DynamicValue`` or condition, and the last in a
   ``Comparison`` (`contradictory 28
   <xtce-issues.html#contradictory-28>`__). Neither of tcs-xtce's
   ``instance-zero`` resolutions copies both.

Relative paths searched upward
   A relative path that doesn't start with ``.`` or ``..`` is looked up
   from the SpaceSystem it is in, then from each enclosing one, as an
   unqualified name is (``ReferenceFinder``), where the Element
   Description (3.3.1 b) says "a qualified NameReference refers to an
   item specifically pointed to by the path" (`contradictory 29
   <xtce-issues.html#contradictory-29>`__ is only about unqualified
   names). tcs-xtce follows the Element Description, so a document
   written for Yamcs needs an absolute path or one from the SpaceSystem
   the reference is in; ``--resolve-open name-path:yamcs``, which copied
   Yamcs, was removed, as it departs from XTCE (see `Possible Future Extensions
   <tcs-xtce.html#possible-future-extensions>`__).

A meta-command always extends its base's container
   A meta-command with a ``BaseMetaCommand`` always extends its base's
   container, and a ``BaseContainer`` of its ``CommandContainer`` isn't
   encoded at all, where the Element Description says the container is
   inherited only through that ``BaseContainer`` (`contradictory 25
   <xtce-issues.html#contradictory-25>`__). tcs-xtce takes Yamcs's
   reading of the first of those points, a ``CommandContainer`` without
   a ``BaseContainer`` extending its base's, with ``--resolve-open
   command-base:yamcs``.

Alarms
------

Alarm range bounds and ``rangeForm``
   An alarm range's bounds are the normal values': with
   ``minInclusive="-5" maxInclusive="5"``, -5 and 5 are normal, where the
   Element Description's example puts an inclusive bound in alarm
   (`ambiguous 13 <xtce-issues.html#ambiguous-13>`__). It never reads
   ``rangeForm``, so every range is of the outside form, the schema's
   default (`contradictory 33 <xtce-issues.html#contradictory-33>`__).
   tcs-xtce takes Yamcs's reading of the bounds with ``--resolve-open
   alarm-bounds:yamcs``.

The Yamcs dialect
-----------------

Documents written for Yamcs use four constructs that XTCE doesn't
define, which tcs-xtce once read and now refuses as unsupported, naming
each as "a tcs-xtce extension that was removed" (see `Possible Future
Extensions <tcs-xtce.html#possible-future-extensions>`__):

Binary data of size ``-1``
   A binary ``SizeInBits`` of ``-1``, whose size Yamcs's decoding finds.
   The schema allows it, as a ``FixedValue`` is any ``xs:long``, but XTCE
   gives it no meaning.

``_yamcs_ignore``
   A string's ``Variable`` size from a ``ParameterInstanceRef`` to
   ``_yamcs_ignore``, a name for no parameter, so that the
   ``LeadingSize`` or ``TerminationChar`` alone gives the size; in XTCE
   1.3 the ``DynamicValue`` is simply left out. A reference to a name no
   parameter has is a mistake in XTCE; tcs-xtce refuses
   ``_yamcs_ignore`` as unsupported, naming it, when no parameter has
   that name.

``Yamcs:EmbeddedTc``
   Binary data of size ``-1`` whose type has an ``AncillaryData`` named
   ``Yamcs:EmbeddedTc``: a complete CCSDS packet, sized by its own packet
   length field. tcs-xtce ignores the ancillary data, as it does all
   ancillary data not its own, and refuses the size of ``-1``.

Members named with ``/``
   A parameter reference such as ``Hdr/Version`` that names no
   parameter, meaning the member ``Version`` of the aggregate parameter
   ``Hdr``. XTCE names a member as ``Hdr.Version`` (660.1-G-2, 3.3.3.2),
   and a ``/`` in a reference separates SpaceSystems. tcs-xtce refuses it
   as unsupported, and the message gives the XTCE form.

space_packet_parser
===================

LASP's space_packet_parser (6.2.0, November 2026), a Python decoder,
read in its source and run on the test documents in ``tests/interop``
(``tests/interop/tools/spp_harness.py``). It decodes only; it can't
encode packets. Where XTCE leaves a point open, tcs-xtce takes its
readings with ``--resolve-open little-endian:spp`` (`undefined 3
<xtce-issues.html#undefined-3>`__) and ``charset-byte-order:byte-order``
(`contradictory 1 <xtce-issues.html#contradictory-1>`__); with them it
gives the values space_packet_parser gave for every most significant
bit first packet of ``tests/interop``. Where it departs from a clear
statement of XTCE, below, tcs-xtce doesn't copy it: the resolutions that
did were removed (see `Possible Future Extensions
<tcs-xtce.html#possible-future-extensions>`__).

``bitOrder`` is ignored
   As in Yamcs, above; ``--resolve-open bit-order:ignore``, which copied
   this, was removed, as it departs from XTCE (see `Possible Future Extensions
   <tcs-xtce.html#possible-future-extensions>`__).

Little-endian values reversed as bit strings
   A ``leastSignificantByteFirst`` integer is read from its own bits, at
   its location, as a big-endian bit string, and its bytes, padded to
   whole bytes, reversed. For values of a byte or less, and whole bytes
   anywhere, that gives the values the Element Description's byte order
   gives. For other values, which XTCE leaves open (`undefined 3
   <xtce-issues.html#undefined-3>`__), it is one reading, though one
   whose values may need more bits than the field: 13 bits holding
   ``0x0123`` read as ``0x2301``. tcs-xtce takes it with
   ``--resolve-open little-endian:spp``, for most significant bit first
   values only, since space_packet_parser ignores ``bitOrder``.

No byte order mark
   ``UTF-16`` and ``UTF-32`` need a byte order, from ``byteOrder`` or the
   character set's name, and a byte order mark isn't detected, where the
   Element Description says the encoded bits "must be prepended with a
   Byte Order Mark" (`contradictory 1
   <xtce-issues.html#contradictory-1>`__ is only about which byte order
   wins). ``--resolve-open byte-order-mark:none``, which copied this,
   was removed, as it departs from XTCE (see `Possible Future Extensions
   <tcs-xtce.html#possible-future-extensions>`__).

Public documents
================

``make samples-check`` reads the public XTCE documents that
``tests/external/sources.txt`` lists, and ``tests/external/expected.txt``
records what tcs-xtce makes of each, with the default resolutions.

What it finds in them that departs from XTCE's documents:

Binary data of size ``-1``
   ``yamcs/VariableBinary.xml``, ``yamcs/embedded-tc.xml`` and
   ``yamcs-examples/pus.xml`` have binary types with a ``SizeInBits``
   of ``-1``; ``pus.xml``'s ``EmbeddedTcType``, used by ``pus19.xml``,
   also carries ``Yamcs:EmbeddedTc`` (see `The Yamcs dialect`_). The
   packets that use them are refused as unsupported.

``yamcs/strings-cmd.xml``
   Two string sizes from ``_yamcs_ignore``, which the document's own
   comment calls a workaround for XTCE's mandating a dynamic value (see
   `The Yamcs dialect`_). Both commands are refused as unsupported.

``yamcs-examples/pus20.xml``
   A reference to ``number_of_parameters``, which no document of the
   PUS example defines, and a ``BaseMetaCommand`` of ``/PUS/pus-tc``,
   defined in ``pus.xml``. Alone the document isn't compiled, and
   ``tests/external/missions.txt`` leaves it out of the PUS mission,
   which it would otherwise leave uncompiled.

``yamcs-examples/packet-viewer.xml``, ``yamcs-quickstart/xtce.xml``
   A ``SequenceContainer`` named ``CCSDSPacket`` and, in the same
   SpaceSystem, a ``MetaCommand`` whose ``CommandContainer`` has the same
   name, which the Element Description's one namespace for containers
   forbids (`ambiguous 12 <xtce-issues.html#ambiguous-12>`__). Neither
   document is compiled. Both also refer to members of aggregate
   parameters with ``/``, as ``CCSDS_Packet_ID/Version`` (see `The Yamcs
   dialect`_).

``yamcs-cfs/CFE_EVS.xml``
   Thirty-two aggregate members named with brackets, from
   ``AppData[0]`` on, which the schema's ``NameType`` forbids
   (`contradictory 32 <xtce-issues.html#contradictory-32>`__); xmllint
   finds the same. Neither the document nor the ``cfs-evs`` mission
   of ``missions.txt`` is compiled. Its references to the CCSDS
   headers, as ``cfs-ccsds/cfs-cmd``, are relative paths from
   ``/CFE_EVS`` to a SpaceSystem that ``cfs-ccsds.xml`` makes a root,
   ``/cfs-ccsds``: they name ``/CFE_EVS/cfs-ccsds/cfs-cmd``, which
   doesn't exist, and only Yamcs's upward search finds them (see
   Relative paths searched upward, above).

Every document ``tests/external/expected.txt`` marks "schema invalid"
breaks the XTCE schema, as xmllint reports; those marked "facets only"
break only a pattern or range of a simple type.

Other implementations
=====================

XTCE Tools (xtcetools) and OpenC3 COSMOS also read XTCE; tcs-xtce hasn't
been compared with them, so nothing is said of them here.

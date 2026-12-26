===========================================
Extensions to XTCE in other implementations
===========================================

.. contents:: Contents
   :depth: 2
   :local:

Purpose
=======

This is a record of the extensions other tools that read XTCE make to it:
constructs a document written for one of them may use that the documents
defining XTCE, the OMG XTCE specifications and their schemas and the CCSDS
Blue and Green Books, don't define. It is for users of tcs-xtce who have
documents written for one of those tools, and need to know what each such
construct means to the tool, and what tcs-xtce does with it.

An extension is a construct a tool adds on purpose, to say something XTCE
can't. Where a tool reads something XTCE does define differently from
XTCE, that is a departure, not an extension, and `Issues with other XTCE
implementations <xtce-implementation-issues.html>`__ records it; where
XTCE's own documents leave a point open, `Issues in the XTCE
specifications <xtce-issues.html>`__ does. What tcs-xtce itself does is in
the `tcs-xtce manual <tcs-xtce.html>`__.

What is said of each tool was found in its source and its own
documentation, at the version named.

How XTCE is extended
====================

XTCE has one mechanism for extensions: ``AncillaryData``, a name and a
value, in an ``AncillaryDataSet`` that most named elements may carry. The
schema says such data captures "platform/program/implementation specific
data about the parent element object that is non-standard and would not
fit into the schema" (XTCE 1.3 schema, line 4514). Nothing else in the schema is
open: it has no ``xs:any``, so an element or attribute it doesn't define makes a
document invalid.

The extensions below are of three kinds, which a reader treats
differently:

Through ``AncillaryData``
   The way XTCE intends. A tool that doesn't know the name ignores it,
   and loses only what the extension adds. tcs-xtce ignores every
   ``AncillaryData`` but its own (see Ancillary data under `Supported
   XTCE <tcs-xtce.html#supported-xtce>`__ in the manual).

Outside the schema
   An element, attribute or value the schema doesn't allow. The document
   is invalid XTCE, and a tool that checks it against the schema rejects
   it whole. tcs-xtce does, as ``make samples-check`` reports with
   "schema invalid".

A meaning given to valid XTCE
   Something the schema allows but XTCE gives no meaning, or another
   meaning: a reserved name, a value of no meaning, another syntax inside
   a name. The document is valid, so only a tool that knows the
   extension can tell it is one, and one that doesn't may read it as
   something else. tcs-xtce refuses each it knows, by name, as
   unsupported, so that such a document fails rather than means
   something else; ``--skip-unsupported`` skips what uses one.

Yamcs
=====

Yamcs's XTCE loader (``XtceStaxReader``), its Mission Database classes
and the post-processors that read them, at Yamcs 5.14.1, with Yamcs's
own `XTCE Loader
<https://docs.yamcs.org/yamcs-server-manual/mdb/loaders/xtce/>`__
documentation of the same version. Yamcs says it "does not seek full
compliance with XTCE" and is "on purpose tolerant": it ignores elements
it doesn't know rather than refusing the document, so a document that
loads in Yamcs may still be invalid XTCE.

Through ``AncillaryData``
-------------------------

Yamcs reads ``AncillaryData`` by name, sometimes as one named ``Yamcs``
whose value is a property or a ``key=value`` pair, and sometimes as one
whose name carries the meaning. tcs-xtce ignores all of them.

``Yamcs`` = ``UseAsPacketName`` on a ``SequenceContainer``
   The container's qualified name is the packet name Yamcs archives the
   packet under, counts it by and grants ``ReadPacket`` on. The older
   value ``UseAsArchivingPartition`` means the same, and is what Yamcs
   still writes. It is about Yamcs's archive, not the packet's layout.

``Yamcs`` = ``minLength=N`` and ``maxLength=N`` on a binary type
   The size range in bytes a binary value must be in. It checks values;
   it doesn't change how they are laid out.

``Yamcs:EmbeddedTc`` on a binary argument type
   The argument's value is a complete telecommand packet, such as the
   activities of a PUS TC(11,4), which Yamcs's PUS command post-processor
   completes as it does a top-level command: its sequence count, length
   and checksum. Its documents give such a type a ``SizeInBits`` of
   ``-1`` too (see `A meaning given to valid XTCE`_ below), which
   tcs-xtce refuses with ``Yamcs:EmbeddedTc``, so in practice the
   packets that use one are refused.

``Yamcs:CcsdsMapId`` on a meta-command
   The CCSDS MAP ID Yamcs's uplink sends the command on, in place of the
   link's default.

``Yamcs:AlgorithmMandatoryInput`` on an algorithm
   Its value names one of the algorithm's inputs, without which Yamcs
   doesn't run the algorithm.

``yamcs.onSuccess``, ``yamcs.onFail``, ``yamcs.onTimeout`` on a verifier
   What the verifier's outcome does to the command: ``SUCCESS`` or
   ``FAIL``, or, with no value, nothing, in place of the default for the
   verifier's stage.

``yamcs.requiresAttribute`` and ``yamcs.skipOthersOnSuccess`` on a verifier
   The verifier runs only for a command carrying the named attribute; and
   its success cancels the command's other verifiers, which Yamcs refuses
   unless ``yamcs.onSuccess`` is given.

tcs-xtce ignores ``VerifierSet`` with a warning, so the last two entries'
data is never reached.

Outside the schema
------------------

Each of these makes a document invalid XTCE, and tcs-xtce rejects such a
document whole. Yamcs's own documents name the first three as its own.

``encoding="STRING"`` on a ``FloatDataEncoding``
   A float sent as text: the ``StringDataEncoding`` the
   ``FloatDataEncoding`` then holds extracts the string, which is parsed
   as a float or double by the encoding's ``sizeInBits``. The schema's
   values: ``IEEE754_1985``, ``IEEE754``, ``MILSTD_1750A``, ``DEC``,
   ``IBM``, ``TI``.

A ``StringDataEncoding`` inside a numeric data encoding
   An integer or float sent as text, extracted by a ``StringDataEncoding``
   inside its ``IntegerDataEncoding`` or ``FloatDataEncoding``. The
   schema allows only ``DefaultCalibrator`` and
   ``ContextCalibratorList`` inside either.

``FromBinaryTransformAlgorithm`` on any data encoding
   An algorithm that turns the bits into the raw value, on any encoding.
   The schema allows it only on a ``BinaryDataEncoding`` (and a
   container's ``BinaryEncoding``).

``sizeInBitsOfSizeTag="0"`` on a command argument's string
   A string sent with no size tag at all, the receiver knowing its size
   some other way, as SCOS-2000 allows. The schema's type is
   ``PositiveLongType``, so 0 is invalid.

``Size`` inside a ``DimensionList``
   An array dimension given as its size rather than as a ``Dimension``'s
   ``StartingIndex`` and ``EndingIndex``. Yamcs's source marks it
   "FIXME not in XTCE ?"; the schema allows only ``Dimension``.

A meaning given to valid XTCE
-----------------------------

Each of these is valid XTCE, so only a reader that knows Yamcs can tell
it is an extension. tcs-xtce refuses each where it would change a packet,
naming the construct.

Binary data of size ``-1``
   A binary ``SizeInBits`` of ``-1``, whose size Yamcs's decoding finds:
   the rest of the packet; what a ``FromBinaryTransformAlgorithm`` that
   decodes it takes, as the PUS documents' time type has it; or, with
   ``Yamcs:EmbeddedTc``, the embedded packet's own length field. The
   schema allows it, as a ``FixedValue`` is any ``xs:long``, but XTCE
   gives it no meaning (`undefined 52
   <xtce-issues.html#undefined-52>`__). tcs-xtce refuses it as
   unsupported by default; ``--resolve-open negative-size:rest-of-packet`` reads
   it as Yamcs does, but for ``Yamcs:EmbeddedTc``, which it still
   refuses.

``_yamcs_ignore``
   A string's ``Variable`` size from a ``ParameterInstanceRef`` to
   ``_yamcs_ignore``, a name for no parameter, so that the
   ``LeadingSize`` or ``TerminationChar`` alone gives the size; Yamcs's
   test document calls it a workaround for XTCE's mandating a dynamic
   value. In XTCE 1.3 the ``DynamicValue`` is simply left out. A
   reference to a name no parameter has is an issue in XTCE; tcs-xtce
   refuses ``_yamcs_ignore`` as unsupported, naming it, when no
   parameter has that name.

Members named with ``/``
   A parameter reference such as ``Hdr/Version`` that names no
   parameter, meaning the member ``Version`` of the aggregate parameter
   ``Hdr``. XTCE names a member as ``Hdr.Version`` (660.1-G-2, 3.3.3.2),
   and a ``/`` in a reference separates SpaceSystems. tcs-xtce refuses it
   as unsupported, and the message gives the XTCE form.

The ``/yamcs`` SpaceSystems
   References into SpaceSystems no document defines, which Yamcs
   supplies: ``/yamcs/cmd/arg/<name>``, the command's argument
   ``<name>``, where XTCE allows only parameters, in verifiers and
   transmission checks; ``/yamcs/cmdHist/...``, the command's history;
   and Yamcs's system parameters under ``/yamcs``. tcs-xtce ignores
   ``VerifierSet`` and ``TransmissionConstraintList``, with a warning,
   where these are used; elsewhere such a reference names nothing, and
   is refused as any such reference is.

An array as an aggregate's member
   A ``Member`` whose ``typeRef`` is an array type. The schema's
   ``MemberType`` allows any type by name, but says "References to an
   array data type is currently not supported", and the Element
   Description allows it (`contradictory 77
   <xtce-issues.html#contradictory-77>`__). tcs-xtce refuses it as
   unsupported, unless ``--match-implementation aggregate-array:yamcs``
   is given, which lays it out as Yamcs does, packed.

space_packet_parser
===================

LASP's space_packet_parser, at 6.2.0, a Python decoder. It has no
extensions to XTCE: it reads no ``AncillaryData``, and nothing outside
the schema or of its own meaning. Two conventions of its own sit beside
the document rather than in it:

The root container
   Decoding starts from the container named ``CCSDSPacket`` unless the
   program names another. XTCE has no root container; tcs-xtce decodes a
   packet from the container the program names.

CCSDS framing
   By default it splits the stream it is given into CCSDS Space Packets
   by their primary headers before it decodes, as its documentation says
   "XTCE has no notion of the ccsds standard". Documents written for it
   describe the primary header as ordinary parameters, which any XTCE
   reader can decode.

Its way of sizing a field that fills the rest of a packet, from the
CCSDS packet length less the fixed fields after the header, is plain
XTCE: a ``DynamicValue`` with a ``LinearAdjustment``.

Other implementations
=====================

XTCE Tools (xtcetools) and OpenC3 COSMOS also read XTCE; their
extensions haven't been examined, so nothing is said of them here.

Adding an implementation
========================

A tool's extensions go in a section of their own, under the three
headings of `How XTCE is extended`_, with the tool and the version
read named at the start. Each entry gives the construct as a document
writes it, what it means to the tool, where XTCE stands (the schema's
rule it breaks, or the meaning it has in XTCE), and what tcs-xtce does
with it. What the tool reads differently from XTCE, rather than adds,
goes in `Issues with other XTCE implementations
<xtce-implementation-issues.html>`__ instead.

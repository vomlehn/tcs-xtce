.. _ambiguous 9:

Ambiguous 9: A container's ``SizeInBits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's ``BinaryEncoding``/``SizeInBits`` "is only needed to "force"
the bit length of the container to be a fixed value". The Element
Description says that if the size the entries give is "also specified in
the BinaryEncoding/SizeInBits element, then the two values should match",
and its Table 4-19 that a derived container "gets parent's content if
specified". None says whether a base container's size is that of its own
entries or of the whole packet, derived containers' entries included.
Where the base container is concrete, and so a packet itself, nor does
any say whether its own packet takes the size alone, or shares it with
the packets of the containers derived from it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ContainerType``'s ``BinaryEncoding`` (line 472), its
  annotation (line 474): "provide the size (when it can't be derived)";
  ``ContainerBinaryDataEncodingType`` (line 3892), its ``SizeInBits`` (line
  3902), annotation (line 3904): "This is only needed to "force" the bit
  length of the container to be a fixed value.  In most cases, the entry
  list would define the size of the container."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 435 and
  437), the same annotation, is a ``BinaryDataEncodingType``, whose
  required ``SizeInBits`` (lines 3702 and 3704) is "Number of bits this
  value occupies on the stream"; no "force".
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 25,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``ContainerType``'s ``BinaryEncoding`` (lines 312 and
  314), the same annotation; ``BinaryDataEncodingType``'s ``SizeInBits``
  (line 2289), unannotated.
* 660.1-G-2: 4.3.4.7, "BinaryEncoding Element", p. 4-137: "used to
  explicitly set the size of the container"; 4.3.4.8.2, "EntryList Entry
  Pattern", p. 4-141: "If also specified in the BinaryEncoding/SizeInBits
  element, then the two values should match."; 4.3.4.9.5.2, "Inheritance
  Rules", Table 4-19, "Container Inheritance Rules", p. 4-153: the row
  "BinaryEncoding/SizeInContainer", "otherwise, child gets parent's content
  if specified". Also 9.3.2.5, "MetaCommand", p. 9-7, and Annex A, p.
  A-3: the example's ``PWHTMRPacket`` has a ``SizeInBits`` of 32, its
  own entries' alone, without the header it extends; Table 9-2, p. 9-5,
  gives the data field's length as 4 bytes.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

The Element Description's example of a command, 9.3.2.5, p. 9-7 (again
in Annex A, p. A-3), settles the first question: its ``PWHTMRPacket``,
whose ``BaseContainer`` is ``Header``, has a ``SizeInBits`` of 32, the
8, 8 and 16 bits of its own three entries, without the header; Table 9-2
(p. 9-5) gives the data field's length as 4 bytes. A derived
container's own size counts its own entries only, and tcs-xtce follows
it with no option (the user, 2026-12-31, Q-dp-4). The
``LocationInContainerInBits`` annotations (XTCE 1.3 schema lines 679
and 716) still count a derived container's bit 0 from the start of the
entries it inherits, so its ``containerStart`` is the packet's start,
while its ``containerEnd``, which its size places, is the end of its
own entries' span: their start plus its size (the user, 2027-01-01,
Q-dp-6). What a size the Table 4-19 rule gives a derived container
without one of its own counts is still open: its own entries too, as
its own size would; nothing, the rule giving the encoding but not a
measure for it; or the whole packet, its bases' entries too. A
concrete base container's size sizes its own packet, which is its own
entries, under each.

What a packet is whose entries take more bits than the size is
`incomplete 36`_.

tcs-xtce's reading: `ambiguous 9 in the manual
<tcs-xtce.html#reading-ambiguous-9>`__.

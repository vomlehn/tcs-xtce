.. _undefined 6:

Undefined 6: The value of bits no entry occupies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Entries may leave gaps, a container's ``SizeInBits`` may be larger than
its entries, a string's size that another value gives may be larger than
its characters and the terminator or size tag that ends them, and a
packet is sent in whole octets, but XTCE never says what the bits no
entry occupies hold when encoding, nor whether they are checked when
decoding.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed. Gaps come from
  ``LocationInContainerInBitsType`` (lines 585 and 587), "A value of one
  means it is offset 1-bit from the previous entry", and ``RepeatType``'s
  ``Offset`` (line 5549 and following), "an optional offset in bits
  between repeats", and a container's size from ``ContainerType``'s
  ``BinaryEncoding`` (lines 472 and 474), "provide the size (when it can't
  be derived)"; and a string's from ``VariableStringType`` (line 4292 and
  following), whose ``DynamicValue`` or ``DiscreteLookupList`` gives "the
  container entry list allocation in bits" (line 4299), and whose
  ``LeadingSize`` or ``TerminationChar`` says how "the string content is
  encoded or decoded within" it (line 4314); none gives the value of the
  bits left over.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the same annotations,
  ``LocationInContainerInBitsType`` (lines 548 and 550) and
  ``ContainerType``'s ``BinaryEncoding`` (lines 435 and 437).
* XTCE 1.1 specification: not addressed; Annex A, p. 25, the container's
  ``BinaryEncoding``, "provide the size (when it can't be derived)".
* XTCE 1.1 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 312 and 314), the same annotation.
* 660.1-G-2: not addressed. 4.3.4.8.10.2.2, "referenceLocation
  Attribute", p. 4-148: by default entries "are all placed 'back to back'
  without gap"; 4.3.4.8.10.3.3.1, "General", p. 4-149: "The Offset
  element specifies a gap between the entries"; 5.3.2.2.2, "Example
  #1--PrevEntry", p. 5-4: "This example shows a gap created using it";
  none says what the gap holds.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).
* CCSDS 133.0-B-2 (*Space Packet Protocol*, not an XTCE document): section
  1.6.3, "Conventions", p. 1-5: "By CCSDS convention, all 'spare' bits
  shall be permanently set to '0'."

tcs-xtce's reading: `undefined 6 in the manual
<tcs-xtce.html#reading-undefined-6>`__.

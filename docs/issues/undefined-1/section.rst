.. _undefined 1:

Undefined 1: Where bit 0 is
~~~~~~~~~~~~~~~~~~~~~~~~~~~

"Each container starts at bit 0", but XTCE doesn't say which bit of the
first octet that is, nor that a container's bits are numbered in the order
they are sent.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (line 585), its
  annotation (line 587): "Each container starts at bit 0, thus
  "containerStart" is an offset from 0".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``LocationInContainerInBitsType``
  (lines 548 and 550). ``ParityType`` (lines 3961 and 3963) adds "Bit
  position starts with 'zero'", again without saying which bit that is
  (1.3's ``ParityType``, line 4197, drops it).
* XTCE 1.1 specification: Annex A (A.2 Schema Text) has the 1.1 schema's
  wording: p. 26, ``LocationInContainerInBits``, "If no LocationInContainer
  value is given, the entry is assumed to begin immediately after the
  previous entry", with no bit 0; p. 65, ``Parity``, "Bit position starts
  with 'zero'".
* XTCE 1.1 schema: not addressed; ``SequenceEntryType``'s
  ``LocationInContainerInBits`` (lines 361 and 363) has no such
  annotation. ``ErrorDetectCorrectType``'s ``Parity`` (lines 2501 and
  2503): "Bit position starts with 'zero'".
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148:
  "The containerStart address is calculated from zero"; 5.3.2.2.3,
  "Example #2--ContainerStart", p. 5-4: "absolute addressing from zero
  from the start of the container"; neither says which bit is zero. The
  nearest is the parity offsets of 4.3.2.2.5.3, "ErrorDetectCorrect
  Element", p. 4-25, counted in the order sent: "offset=0: the first bit
  in the stream of the item".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.
* CCSDS 133.0-B-2 (*Space Packet Protocol*, not an XTCE document): section
  1.6.3, "Conventions", p. 1-5: "The first bit in the field to be
  transmitted (i.e., the most left justified when drawing a figure) is
  defined to be 'Bit 0'".

tcs-xtce's reading: `undefined 1 in the manual
<tcs-xtce.html#reading-undefined-1>`__.

Why no option: the Element Description numbers a container's bits in the order
they are sent, defining ``bitOrder`` by which bit comes first in the stream
(4.3.2.2.5.2, p. 4-24), counting parity offsets from the first bit sent
(4.3.2.2.5.3, p. 4-25) and placing entries one after another with no gap
(4.3.4.8.10.2.2, pp. 4-147 and 4-148), so bit 0 can only be the first bit sent.

Differences between XTCE versions that bear on it: `1112-406
<xtce-version-differences.html#v1112-406>`__.

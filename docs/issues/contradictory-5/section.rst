.. _contradictory 5:

Contradictory 5: A location example
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description puts a parameter "44 bits past the end of" a
16-bit one starting at 0 at bit 50, "50 = 44 + 16". By its own words, and
by the schemas' definition of ``previousEntry``, it starts at 60.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (line 585), its
  annotation (line 587): "Positive "previouEntry" values are offsets from
  the previous entry - zero (0) is the default which means it follows
  contiguously from the last occupied bit of the previous entry";
  ``referenceLocation`` (lines 591 and 593): "0 bits from the end of the
  previousEntry"; ``ReferenceLocationType`` (lines 828 and 830): "relative
  to the end of the previous entry (previousEntry)".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``LocationInContainerInBitsType`` (lines 548
  and 550), ``referenceLocation`` (lines 554 and 556),
  ``ReferenceLocationType`` (lines 791 and 793).
* XTCE 1.1 specification: A.2, "Schema Text", p. 26, reprints the 1.1
  schema's annotation.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``LocationInContainerInBits``,
  its ``referenceLocation`` (lines 368 and 370): "relative to the end of
  the previous entry (previousEntry)".
* 660.1-G-2: 5.3.2.2.2, "Example #1--PrevEntry", p. 5-4: "Parameter P2
  should be placed 44 bits past the end of P1. If P1 is 16-bits wide, then
  P2's address is 50"; Table 5-1, "PrevEntry Example": "50 = 44 + 16".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 5 in the manual
<tcs-xtce.html#reading-contradictory-5>`__.

Why no option: the example's own words and the schemas' ``previousEntry`` give
60; its 50 is a slip in the sum, as 44 plus 16 is 60.

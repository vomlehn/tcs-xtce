.. _contradictory 50:

Contradictory 50: The order of an array's elements
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Every schema fixes the order of an array's elements: "The last dimension
is assumed to be the least significant - that is this dimension will
cycle through its combination before the next to last dimension
changes", which is row-major order. The Element Description quotes the
first half of that sentence, then says "It is up to the implementations
that exchange the data to designate whether the definitions refer to row
major order or column major order." A column-major layout agreed under
the Element Description puts elements where the schema doesn't. See also
`ambiguous 4`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DimensionListType`` (line 3447), its annotation
  (line 3449), as quoted.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``DimensionListType`` (lines 3294 and 3296).
* XTCE 1.1 specification: not addressed in its text; A.2, "Schema Text",
  p. 30, reprints the annotation.
* XTCE 1.1 schema: ``ArrayParameterRefEntryType``'s ``DimensionList``
  (lines 544 and 546), the same words.
* 660.1-G-2: 4.3.4.8.9.1, "General" (of ``ArrayParameterRefEntry``),
  p. 4-146: "It is up to the implementations that exchange the data to
  designate whether the definitions refer to row major order or column
  major order."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 50 in the manual
<tcs-xtce.html#reading-contradictory-50>`__.

Why row-major is the default: the schema states what the definitions mean,
and the Element Description, which is informative, can't make that depend
on an agreement made outside the document; column-major stays as a setting
for data exchanged under such an agreement.

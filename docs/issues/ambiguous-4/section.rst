.. _ambiguous 4:

Ambiguous 4: Array and aggregate layout
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Of arrays, "The last dimension is assumed to be the least significant",
which gives the order of the elements but not that they follow one another
with no padding. Of aggregates, the members "are assued to be added
sequentially" into the container; in XTCE 1.2 and 1.3 the aggregate types'
annotations add that they are "ordered and contiguous" and "Members are
contiguous", but only in annotations, and nothing says it of array
elements. The Element Description says entries of a container are packed,
but not elements or members.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DimensionListType`` (line 3447), its annotation (line
  3449): "The last dimension is assumed to be the least significant";
  ``MemberListType`` (line 3687), annotation (line 3689): "the members are
  assued to be added sequentially (in the order listed here) into the
  Container"; ``AggregateDataType`` (line 3163), annotation (line 3165):
  "The data members are ordered and contiguous in the MemberList element
  (packed)", likewise ``AggregateParameterType`` (line 877) and
  ``AggregateArgumentType`` (line 1335); ``AggregateDataType``'s
  ``MemberList`` (line 3172): "Members are contiguous."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``DimensionListType`` (lines 3294 and 3296),
  ``MemberListType`` (lines 3534 and 3536), ``AggregateDataType`` (lines
  3020, 3022 and 3029), ``AggregateParameterType`` (line 840).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", pp. 30 and 56,
  reprints the 1.1 schema's two annotations.
* XTCE 1.1 schema: ``ArrayParameterRefEntryType``'s ``DimensionList`` (lines
  544 and 546) and ``AggregateDataType``'s ``MemberList`` (lines 1885 and
  1887), the same words; nothing on contiguity.
* 660.1-G-2: 4.3.4.8.9.1, "General" (of ``ArrayParameterRefEntry``), p.
  4-146: "The last dimension is assumed to be the least significant";
  4.3.2.4.11.2, "MemberList/Member Elements", p. 4-110, and 4.3.2.5.4.2,
  "AggregateParameterType", p. 4-121: nothing on padding. Its packing is of
  container entries: 4.3.4.8.2, "EntryList Entry Pattern", p. 4-141:
  "'packed' together based on their bit widths"; 4.3.4.8.10.2.2,
  "referenceLocation Attribute", p. 4-148: "placed 'back to back' without
  gap".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 4 in the manual
<tcs-xtce.html#reading-ambiguous-4>`__.

Why no option: the XTCE 1.2 and 1.3 schemas call an aggregate's members
contiguous and packed (XTCE 1.3 schema, ``AggregateDataType``, lines 3165 and
3172), and no document gives a size to pad array elements by, so packing is the
only layout that can be computed from what XTCE says.

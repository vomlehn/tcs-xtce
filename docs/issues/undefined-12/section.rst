.. _undefined 12:

Undefined 12: What a string's size tag counts, and what its sizes include
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``LeadingSize`` tag gives "the size of the string contents", without a
unit: bytes, bits, characters or code units. ``Fixed`` is the size both of
the memory allocated and of the string in a container, and
``maxSizeInBits`` is an upper bound for allocation; neither says whether
it counts the tag or the terminator.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "the size in
  bits or variable size determined by either a termination character, or
  a leading size parameter", nothing more.
* XTCE 1.3 schema: ``SizeInBitsType``'s ``LeadingSize`` (lines 4243 and
  4245): "the size of the string contents (not the memory allocation
  size) is determined by a leading numeric value"; ``Fixed``'s
  ``FixedValue`` (lines 4230 and 4232): "Size in bits of this string data
  type for both the memory allocation in the implementing software and
  also the size in bits for this parameter when it appears in a
  container"; ``VariableStringType``'s ``maxSizeInBits`` (lines 4328 and
  4330): "The upper bound of the size of this string data type so that
  the implementation can reserve/allocate enough memory" (the same in
  ``ArgumentVariableStringType``, lines 4286 and 4288).
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: the same annotations: ``SizeInBitsType``'s
  ``LeadingSize`` (lines 3990 and 3992), ``FixedValue`` (lines 3977 and
  3979), ``VariableStringType``'s ``maxSizeInBits`` (lines 4059 and 4061).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9; Annex A,
  p. 61, ``LeadingSize``: "the size of the string is given as an integer
  at the start of the string".
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``LeadingSize`` (lines
  2259 and 2261): "Like PASCAL strings, the size of the string is given as
  an integer at the start of the string"; ``Fixed`` (line 2252) has no
  annotation, and there is no ``maxSizeInBits``.
* 660.1-G-2: 4.3.2.2.5.5.4, "SizeInBits/Fixed/FixedValue Element",
  p. 4-28: "If no other elements are set, then this is the specific size
  of the string" and "The SizeInBits should take into the account the
  character encoding information"; 4.3.2.2.5.5.6, "SizeInBits/LeadingSize
  Element", p. 4-29: "This element is the length in bits of that size
  tag", not of what it counts; 4.3.2.4.2.7.2, "Encoding Attribute",
  p. 4-70: "some have byte order marks or other meta data that should be
  accounted for in the size".
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

Partly settled: a fixed size counts the size tag and the terminator.
``FixedValue``'s annotation makes it the string's size in its container
(XTCE 1.3 schema, line 4232), and the Element Description says the string
fits within the "box" of ``FixedValue`` (4.3.2.2.5.5.5 and 4.3.2.2.5.5.6,
p. 4-29). What ``maxSizeInBits`` counts, and what a size tag counts, stay
open.

tcs-xtce's reading: `undefined 12 in the manual
<tcs-xtce.html#reading-undefined-12>`__.

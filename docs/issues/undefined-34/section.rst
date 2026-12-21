.. _undefined 34:

Undefined 34: Comparing a value that may be absent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A criterion may compare a value that an ``IncludeCondition`` leaves out of
some packets, and an entry left out is as if it did not exist, but nothing
says what a comparison with it gives.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (lines 687
  and 689): "When the include condition evaluates to false, it is as if the
  entry does not exist"; ``ComparisonType`` (line 4684) says nothing of an
  absent value.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IncludeCondition`` (lines 650 and 652).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 27: "A parameter
  that is not included will be treated as if it did not exist in the
  sequence at all."
* XTCE 1.1 schema: the same, ``IncludeCondition`` (lines 390 and 392).
* 660.1-G-2: not addressed; 4.3.4.8.10.4, "IncludeCondition Element",
  p. 4-149, and 5.3.4, "IncludeCondition", p. 5-8, say only that the entry
  is included when the condition holds; 4.3.4.8.8, on the
  ``IndirectParameterRefEntry``, and 5.5, p. 5-15, on including an
  abstract container, say only what is included.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 34 in the manual
<tcs-xtce.html#reading-undefined-34>`__.

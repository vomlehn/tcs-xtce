.. _incomplete 2:

Incomplete 2: A binary ``initialValue`` shorter than its size
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The same annotation says what becomes of a binary ``initialValue``
longer than its field: "Extra bits are truncated from the MSB
(leftmost)". It says nothing of one shorter than its field, which may
be padded with zeros at the front, as a number would be, or at the end,
or refused.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BinaryDataType``'s ``initialValue`` (lines 3363
  and 3365) and ``ArgumentBinaryDataType``'s (lines 3349 and 3351):
  "Extra bits are truncated from the MSB (leftmost)", and nothing on a
  shorter value.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 3196, 3198, 3210 and 3212.
* XTCE 1.1 specification: not addressed; Annex A, p. 57, the same
  annotation.
* XTCE 1.1 schema: the same, lines 1987 and 1989.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Settled: the annotation's "truncated from the MSB (leftmost)" aligns the
value at its right end, as a number, and only zeros at the front keep
such a number's value; tcs-xtce pads so, with no option.

tcs-xtce's reading: `incomplete 2 in the manual
<tcs-xtce.html#reading-incomplete-2>`__.

.. _incomplete 13:

Incomplete 13: More integer digits than ``maximumIntegerDigits``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat``'s ``maximumIntegerDigits`` is the upper bound of the
integer digits shown, but nothing says what a value with more shows: all
of them, its last digits alone (as Java's ``DecimalFormat`` does, which
drops the others), or an error.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``maximumIntegerDigits`` (line
  5413), an upper bound with no word on a value beyond it.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (line 5058).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's
  ``maximumIntegerDigits`` (line 2790), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Partly settled: ``maximumIntegerDigits`` is an "upper bound" (XTCE 1.3
schema, line 5415), so showing every digit is ruled out; whether the
value is refused, or its leading digits dropped, stays open.

tcs-xtce's reading: `incomplete 13 in the manual
<tcs-xtce.html#reading-incomplete-13>`__.

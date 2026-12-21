.. _incomplete 14:

Incomplete 14: A ``minimumIntegerDigits`` of 0
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat``'s ``minimumIntegerDigits`` may be 0, but nothing says
what a value whose integer part is zero then shows: ``0.5`` or ``.5``,
and ``0`` or nothing at all for zero itself.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``minimumIntegerDigits`` (line
  5408), a ``NonNegativeLongType``, 1 by default.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same (line 5053).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's
  ``minimumIntegerDigits`` (line 2789), a ``nonNegativeInteger``,
  without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 14 in the manual
<tcs-xtce.html#reading-incomplete-14>`__.

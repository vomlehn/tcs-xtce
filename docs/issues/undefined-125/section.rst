.. _undefined 125:

Undefined 125: How scientific and engineering notation are written
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``NumberFormat``'s ``notation`` may be ``scientific`` or
``engineering`` as well as ``normal``, but nothing says what either
looks like: how the power of ten is marked (``E``, ``e``, ``x10^``),
whether a positive power has a sign or a fixed number of digits, how
many integer digits the digits before it have, nor how the digit
counts and ``showThousandsGrouping`` of the ``NumberFormat`` apply to
them. The schema leaves "the precise characters" to the locale.

Known and not built, which tcs-xtce refuses as unsupported: either
notation in a hexadecimal, octal or binary ``numberBase``; scientific
notation with a ``minimumIntegerDigits`` of 0; and engineering notation
with a ``minimumIntegerDigits`` other than 1 or with a
``maximumFractionDigits``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``NumberFormatType``'s ``notation`` (line 5443),
  "Engineering, scientific, or traditional decimal notation", its
  characters "locale specific"; ``FloatingPointNotationType`` (line
  6099), which lists the three names alone.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``notation`` (line 5088),
  ``FloatingPointNotationType`` (line 5681).
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: the ``NumberFormat`` element's ``notation`` (line
  2796), without annotation.
* 660.1-G-2: not addressed beyond 4.3.2.4.4.6, "ToString Element",
  p. 4-86.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 125 in the manual
<tcs-xtce.html#reading-undefined-125>`__.

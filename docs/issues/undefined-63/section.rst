.. _undefined 63:

Undefined 63: A CRC, checksum or XOR in a data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A data encoding may hold an ``ErrorDetectCorrect``, which XTCE 1.3
deprecates there in favour of the container's. Each of its CRC, checksum
and XOR is described only as "applied to all or part of this container
definition", with bits that "may start at the beginning or the end of the
container" and a ``parameterRef`` to the parameter holding "the value of
the CRC based on this container". In a data encoding there is no
container of the encoding's own: nothing says which bits the check
covers -- the one value's, or the container's that holds it -- nor where
its value is, when no ``parameterRef`` is given, nor whether decoding a
value checks it. (Where a parity's bits are, the documents contradict
each other: see `contradictory 14`_.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DataEncodingType`` (line 3976), its
  ``ErrorDetectCorrect`` (line 3981), annotation (line 3983):
  "DEPRECATED: Use the ErrorDetectCorrect element in the container
  elements instead."; ``ErrorDetectCorrectType`` (line 4820), its
  ``Checksum``, ``CRC`` and ``XOR`` annotations (lines 4827, 4832 and
  4837): "applied to all or part of this container definition";
  ``ChecksumType``'s, ``CRCType``'s and ``XORType``'s ``reference``
  annotations (lines 2506, 3967 and 5715): "may start at the beginning or
  the end of the container", and their ``parameterRef`` annotations
  (lines 2543, 3972 and 5720): "the value of the CRC based on this
  container" (for the XOR, "this computed XOR").
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``DataEncodingType`` (line 3752), its
  ``ErrorDetectCorrect`` (line 3757), not deprecated.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``DataEncodingType`` (line 2147), its
  ``ErrorDetectCorrect`` (line 2152), not deprecated.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25, as
  cited under contradictory 14, which gives a parity's bit positions.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 63 in the manual
<tcs-xtce.html#reading-undefined-63>`__.

Differences between XTCE versions that bear on it: `1112-097
<xtce-version-differences.html#v1112-097>`__, `1112-098
<xtce-version-differences.html#v1112-098>`__, `1112-100
<xtce-version-differences.html#v1112-100>`__, `1112-101
<xtce-version-differences.html#v1112-101>`__, `1213-018
<xtce-version-differences.html#v1213-018>`__, `1213-021
<xtce-version-differences.html#v1213-021>`__.

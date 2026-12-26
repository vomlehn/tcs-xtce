.. _contradictory 14:

Contradictory 14: ``ErrorDetectCorrect`` in a data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description numbers the bits a parity covers from either end
of the item, and puts the parity at "length of item -1" for both, so with
``reference="end"`` the parity is the bit it also calls the first bit of
the item. The schema says only that bit positions start at zero (XTCE 1.1
and 1.2) or that the bits "may start at the beginning or the end of the
container" (XTCE 1.3). And XTCE 1.3's schema deprecates the element in a
data encoding, while the specification's text still lists error
detection among each encoding's properties.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: each of the
  four encodings comes "along with error detection (CRC or Parity
  checks)".
* XTCE 1.3 schema: ``DataEncodingType`` (line 3976), its
  ``ErrorDetectCorrect`` (line 3981), annotation (line 3983):
  "DEPRECATED: Use the ErrorDetectCorrect element in the container
  elements instead."; ``ContainerBinaryDataEncodingType``'s
  ``ErrorDetectCorrect`` (line 3897); ``ParityType`` (line 4197), its
  ``reference`` annotation (line 4213): "may start at the beginning or the
  end of the container".
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7, as XTCE 1.3.
* XTCE 1.2 schema: ``DataEncodingType`` (line 3752), its
  ``ErrorDetectCorrect`` (line 3757), not deprecated; ``ParityType``
  (lines 3961 and 3963): "Bit position starts with 'zero'".
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", pp. 8 and 9, as
  XTCE 1.3; A.2 "Schema Text", p. 65, reprints ``ErrorDetectCorrectType``.
* XTCE 1.1 schema: ``DataEncodingType`` (line 2147), its
  ``ErrorDetectCorrect`` (line 2152), not deprecated;
  ``ErrorDetectCorrectType`` (line 2496), its ``Parity`` (lines 2501 and
  2503): "Bit position starts with 'zero'".
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25: for
  ``Reference=start``, "offset=0: the first bit in the stream of the
  item" and "length of item -1: parity location"; for ``Reference=end``,
  "offset=length of item -1: the first bit in the stream of the item" and
  "length of item -1: parity location".
* 660.0-B-2: as XTCE 1.2, p. 17.

tcs-xtce's reading: `contradictory 14 in the manual
<tcs-xtce.html#reading-contradictory-14>`__.

Differences between XTCE versions that bear on it: `1213-041
<xtce-version-differences.html#v1213-041>`__.

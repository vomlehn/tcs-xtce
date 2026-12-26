.. _undefined 164:

Undefined 164: An XTCE 1.2 CRC's start and width
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An XTCE 1.2 ``CRC`` may leave out ``bitsFromReference``, the offset of the
checked bits from its ``reference`` point. The schema gives it no default
(nor did XTCE 1.1's), and doesn't say where the checked bits begin
without it; XTCE 1.3 gives it a default of 0. (XTCE 1.2's ``Checksum`` has the same optional
``bitsFromReference`` with no default.)

XTCE 1.2's ``CRC`` may also leave out ``width``, and nothing then says how
wide the CRC is: the type's annotation gives a width only in its CRC-32
example. The ``Polynomial`` doesn't settle it, being a truncated
hexadecimal value without its top coefficient, in whole octets, where a
CRC's width need not be a multiple of 8 bits. XTCE 1.3 makes ``width``
required. XTCE 1.1's ``CRC`` has no ``width``; its polynomial is a list of
terms. See also `undefined 25`_, on where the checked bits stop.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CRCType`` (line 3919): ``width`` (lines 3940 and
  3942), required, "the number of bits in the shift register";
  ``bitsFromReference`` (line 3960), ``default="0"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``CRCType`` (line 3730), whose annotation (line 3732)
  gives "width=32 bits" only for its CRC-32 example; ``Polynomial`` (line
  3742), ``hexBinary``; ``width`` (line 3746) and ``bitsFromReference``
  (line 3749), both optional, with no default or annotation.
  ``ChecksumType``'s ``bitsFromReference`` (line 2389) is the same;
  ``ParityType``'s (line 3966) is required.
* XTCE 1.1 specification: not addressed in its text; A.2, "Schema Text",
  p. 66, reprints the ``CRC`` element.
* XTCE 1.1 schema: ``ErrorDetectCorrectType``'s ``CRC`` (line 2525): a
  ``Polynomial`` (line 2531) of ``PolynomialType`` (line 2871), terms of
  coefficients and exponents, and ``bitsFromReference`` (line 2533),
  optional with no default; no ``width``.
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25, gives the
  CRC "the offset (bitsFromReference)" and says it is "similar to Parity",
  whose offset is required; no default and no width. For the polynomial
  it points to 4.3.2.2.6.3, "PolynomialCalibrator", p. 4-42, a list of
  terms rather than the 1.2 schema's ``hexBinary``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 164 in the manual
<tcs-xtce.html#reading-undefined-164>`__.

Differences between XTCE versions that bear on it: `1213-022
<xtce-version-differences.html#v1213-022>`__, `1213-029
<xtce-version-differences.html#v1213-029>`__.

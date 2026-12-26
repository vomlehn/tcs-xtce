.. _undefined 98:

Undefined 98: A float value too large for its encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``FloatDataEncoding`` gives a float's format and size, IEEE 754 by
default, and nothing says what an encoder does with a value too large
for it, such as 1e300 for a 32-bit IEEE 754 encoding: whether it is
refused, or encoded as IEEE 754's rounding gives it, an infinity, which
loses the value. The formats other than IEEE 754 have no infinity, and
can only refuse it. No document can be refused for it, as any IEEE 754
encoding narrower than a double may meet such a value: the readings
differ only in the values a program gives.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, says only that ``FloatDataEncoding`` "specifies the bit order,
  size in bits, the encoding".
* XTCE 1.3 schema: not addressed; ``FloatDataEncodingType`` (line 4046),
  its ``encoding`` (line 4064), "IEEE754_1985" by default, and its
  ``sizeInBits`` (line 4069).
* XTCE 1.2 specification: not addressed; 6.1.2.1, p. 7, as in 1.3.
* XTCE 1.2 schema: not addressed; ``FloatDataEncodingType`` (line 3810),
  its ``encoding`` (line 3828) and ``sizeInBits`` (line 3833).
* XTCE 1.1 specification: not addressed; 7.1.2.1, "ParameterTypeSet",
  p. 8, as in 1.3.
* XTCE 1.1 schema: not addressed; ``FloatDataEncodingType`` (line 2203),
  its ``encoding`` (line 2222) and ``sizeInBits`` (line 2230).
* 660.1-G-2: not addressed; 4.3.2.2.5.7, "FloatDataEncoding Element",
  pp. 4-33 and 4-34, lists the formats and sizes, and says nothing of a
  value too large for them.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 98 in the manual
<tcs-xtce.html#reading-undefined-98>`__.

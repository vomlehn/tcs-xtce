.. _undefined 21:

Undefined 21: A 1-bit signed integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An integer encoding may be any positive size, but the Element
Description's tables give signed sizes only from 2 bits, and nothing says
what a 1-bit two's complement, one's complement or sign-magnitude value
is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``sizeInBits`` (line
  4162), a ``PositiveLongType``: "Number of bits to use for the raw
  encoding, with 8 being the default."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``IntegerDataEncodingType``'s ``sizeInBits`` (line
  3926), the same.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``sizeInBits`` (line
  2199), a ``positiveInteger`` without annotation.
* 660.1-G-2: 4.3.2.2.5.6.3, "sizeInBits Attribute", p. 4-33: "The size in
  bits of the item can be any positive number"; 4.3.2.5.2, Table 4-6,
  "Settings for Uncalibrated Unsigned IntegerParameterType" (sic, the rows
  are signed), p. 4-112, and 4.3.2.5.3, Table 4-15, "Settings for
  Calibrated Signed IntegerParameterTypes", p. 4-117: signed sizes from
  "2-7".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 21 in the manual
<tcs-xtce.html#reading-undefined-21>`__.

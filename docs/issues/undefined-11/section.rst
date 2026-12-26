.. _undefined 11:

Undefined 11: BCD
~~~~~~~~~~~~~~~~~

The schema only lists ``BCD`` and ``packedBCD`` (``IntegerEncodingType``),
and the specification only names them. Neither says how they differ (a
digit in each byte, or in each 4 bits; many systems call the packed form
BCD), what fills the rest of a byte, whether there is a sign, or what
sizes are allowed. The Element Description gives ``BCD`` sizes of "4+ in 4
or 8 bit increments", on signed types too.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "the
  encoding (unsigned, signMagnitude, twosCompliment, onesCompliment, BCD,
  or packedBCD)".
* XTCE 1.3 schema: ``IntegerEncodingType`` (line 4175), the enumerations
  ``BCD`` (line 4181) and ``packedBCD`` (line 4182), without annotations.
* XTCE 1.2 specification: 6.1.2.1, "ParameterTypeSet", p. 7: the same
  words.
* XTCE 1.2 schema: ``IntegerEncodingType`` (line 3939), ``BCD`` (line
  3945) and ``packedBCD`` (line 3946), without annotations.
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8: the same
  words. (In the text of Annex A, p. 60, ``IntegerDataEncodingType``'s
  body is not found.)
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  2187), ``BCD`` (line 2194) and ``packedBCD`` (line 2195), without
  annotations.
* 660.1-G-2: 4.3.2.2.5.6.2, "encoding Attribute", p. 4-33, lists "Binary
  Coded Decimal (BCD)" and "packedBCD"; 4.3.2.5.2, "Uncalibrated
  ParameterTypes", Table 4-7, "Settings for Uncalibrated BCD
  IntegerParameterType", p. 4-112: "4+ in 4 or 8 bit increments", for
  signed and unsigned types, with the example ``sizeInBits="40"
  encoding="BCD"`` (p. 4-113); 4.3.2.5.3, "Calibrated ParameterTypes",
  Table 4-16, p. 4-118, the same sizes.
* 660.0-B-2: as XTCE 1.2, p. 17; and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 11 in the manual
<tcs-xtce.html#reading-undefined-11>`__.

The sizes are settled: the specification and the schemas leave them open, and
the Element Description gives ``BCD`` sizes of 4 bits or more, in steps of 4 or
8 (Table 4-7, p. 4-112), so tcs-xtce follows it (`where the Element Description
settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__).
How the digits are laid out, what fills a byte, and the sign stay open.

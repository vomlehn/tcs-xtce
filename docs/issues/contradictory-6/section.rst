.. _contradictory 6:

Contradictory 6: Float formats and sizes
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema allows 16 bits "only valid in cases of IEEE754 and vendor
specific MILSTD_1750A variation", 80 "only valid in the case of
IEEE754_1985", and 128 "only valid in the case of IEEE754_1985 and
IEEE754", among six formats. The specification's text names only
"IEEE754_1985 or MILSTD_1750A". The Element Description lists all six
formats and sizes from 16 to 128, then says "Both IEEE-754 and MIL-1750A
are supported", other formats being binary, and "The sizeInBits attribute
supports sizes 32, 64, or 128 bits"; its Table 4-8 gives an 80-bit value
as 32 bits with ancillary data saying "interpret as 80". Nothing says
which 80-bit layout is meant, or which 64-bit DEC format. Some pairs of
format and size have no layout in any of the documents: a 16-bit
``MILSTD_1750A``, the schema's "vendor specific" variation, a 48-bit
``DEC``, a 64-bit ``TI``, a 40-bit ``IEEE754``, and the like. The
Element Description also says "Setting the value to 'non-32' is a
workaround for the MIL-1750A 48 bits", which could be read as describing
a 48-bit ``MILSTD_1750A`` value as a 64-bit field, though nothing says
where its 48 bits lie within the 64. The schema says ``IEEE754`` and
``IEEE754_1985`` are "allowed in this case and the interpretation is the
same" only at 32, 64 and 128 bits; at 16 bits and at 80, where the two
formats' standards differ, it says nothing of the kind.

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7:
  "FloatDataEncoding: specifies the bit order, size in bits, the encoding
  (IEEE754_1985 or MILSTD_1750A)".
* XTCE 1.3 schema: ``FloatDataEncodingType`` (line 4046): ``encoding``
  (line 4064) of ``FloatEncodingType`` (line 4122), six formats;
  ``sizeInBits`` (lines 4069 and 4071): "Not every number of bits is valid
  for each encoding method."; ``FloatEncodingSizeInBitsType`` (line 4083):
  16 (lines 4085 and 4087), 32 (line 4090), 40 (line 4095, "TI"), 48
  (lines 4100 and 4102, "48 bit encoding size is only valid in the case of
  MILSTD_1750A"), 64 (line 4105, "IEEE754_1985, IEEE754, DEC, and IBM"), 80
  (lines 4110 and 4112) and 128 (lines 4115 and 4117). No layout is named
  for 80 bits or for ``DEC``. At 32, 64 and 128 bits alone (lines 4092,
  4107 and 4117): "The IEEE754 enumeration and the IEEE754_1985
  enumeration are allowed in this case and the interpretation is the
  same."
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: the same, ``FloatDataEncodingType`` (line 3810),
  ``FloatEncodingSizeInBitsType`` (lines 3847 to 3881),
  ``FloatEncodingType`` (line 3886).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 8, as XTCE 1.3;
  A.2, "Schema Text", p. 61, reprints the 1.1 schema's two formats.
* XTCE 1.1 schema: ``FloatDataEncodingType`` (line 2203): ``encoding``
  (line 2222), ``IEEE754_1985`` or ``MILSTD_1750A``, and ``sizeInBits``
  (line 2230), 32, 64 or 128, agreeing with its text.
* 660.1-G-2: 4.3.2.2.5.7.1, "General", pp. 4-33 and 4-34: six formats and
  "values are as follows: 16, 32, 40, 48, 64, 80, 128."; 4.3.2.2.5.7.2,
  "encoding Attribute", p. 4-36: "Both IEEE-754 and MIL-1750A are supported.
  If another floating-point format is needed, BinaryEncoding is used";
  4.3.2.2.5.7.3, "sizeInBits Attribute", p. 4-36: "The sizeInBits attribute
  supports sizes 32, 64, or 128 bits. Setting the value to 'non-32' is a
  workaround for the MIL-1750A 48 bits."; 4.3.2.5.2, "Uncalibrated
  ParameterTypes", Table 4-8, "Settings for Uncalibrated
  FloatParameterType", p. 4-113: a 128-bit float in 32 bits, ancillary data
  ``@name="IEEE754_1985_EXTENDED"``, "interpret as 80". Also 4.3.2.4.6.3,
  "sizeInBits Attribute", p. 4-95, gives a float type's ``sizeInBits`` "for
  extended, 80", which the type's ``FloatSizeInBitsType`` (XTCE 1.3 schema
  line 4132, XTCE 1.2 line 3896), of 32, 64 and 128, doesn't allow.
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

Why no option for a size the schema's notes give only other formats:
the schema's ``appinfo`` on ``sizeInBits`` (XTCE 1.3 schema, line 4072)
has the size checked against the format, and its notes say which sizes
each format takes; the Element Description's leaving that to the
implementation (4.3.2.2.5.7.1, p. 4-34) conflicts with it, and the
schema is XTCE's normative part (XTCE 1.3, clause 2, p. 1, and 6.3,
p. 16).

tcs-xtce's reading: `contradictory 6 in the manual
<tcs-xtce.html#reading-contradictory-6>`__.

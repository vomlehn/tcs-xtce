.. _contradictory 46:

Contradictory 46: Integer constants in a comparison
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 says an integer in a comparison's ``value`` "is base 10 form",
and its ``value`` attribute that an integer is an ``xs:integer``. XTCE
1.1 and 1.2 said "Numerical values are assumed to be base 10 unless
proceeded by 0x (hexadecimal), 0o (octal), or 0b (binary)", and the
Element Description recommends the hexadecimal, octal and binary forms
of the schema's own ``HexadecimalType``, ``OctalType`` and
``BinaryType``, which XTCE 1.3 still defines. So ``0x1F`` is a valid
constant under XTCE 1.1, 1.2 and the Element Description, and not under
XTCE 1.3's wording. None says whether a sign may precede the prefix. The
same change was made to integer types' ``initialValue``. Within the
XTCE 1.2 schema itself, an integer argument type's ``initialValue`` is a
``FixedIntegerValueType``, which takes the prefixes, while an integer
parameter type's is an ``xs:long``, which doesn't, under the same
annotation inviting them: a prefixed parameter ``initialValue`` is
invited by the annotation and refused by its type. The Element
Description also writes a ``ParameterToSet``'s ``NewValue``, an
``xs:integer`` in XTCE 1.2 and 1.3 alike, in hexadecimal.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (line 4684), its annotation (line
  4686): "For integer types it is base 10 form."; its ``value`` (line
  4695), its annotation (line 4697): "integer=xs:integer";
  ``ArgumentComparisonType`` (line 1368), "Identical to ComparisonType";
  ``FixedIntegerValueType`` (line 4847), "A simple union type combining
  integer, octal, binary, and hexadecimal types", with
  ``HexadecimalType`` (line 4900), ``0[xX][0-9a-fA-F]+``, ``OctalType``
  (line 5449) and ``BinaryType`` (line 4573); ``IntegerDataType``'s
  ``initialValue`` (lines 3652 and 3654): "Specify the value as a base 10
  integer."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ComparisonType`` (line 4410), its annotation (line
  4412): "Numerical values are assumed to be base 10 unless proceeded by
  0x (hexadecimal), 0o (octal), or 0b (binary)."; its ``value`` (lines
  4421 and 4423): "integer=xs:integer"; ``ArgumentComparisonType`` (line
  1331); ``FixedIntegerValueType`` (line 4551); ``IntegerDataType``'s
  ``initialValue`` (lines 3499 and 3501), an ``xs:long``: "binary, octal,
  or hexadecimal values may be given by preceding value with 0[b|B],
  0[o|O|, 0[x|X] respectively."; ``ArgumentIntegerDataType``'s
  ``initialValue`` (lines 3452 and 3454), a ``FixedIntegerValueType``,
  with the same annotation.
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 63,
  ``ComparisonType``: "Numerical values are assumed to be base 10 unless
  proceeded by 0x (hexadecimal), 0o (octal), or 0b (binary)."
* XTCE 1.1 schema: ``ComparisonType`` (line 2397), the same annotation
  (line 2399); its ``value`` (line 2404), a plain ``string`` without an
  annotation; ``FixedIntegerValueType`` (line 2546).
* 660.1-G-2: 3.4.3.2.6, value Attribute, p. 3-8, among its
  recommendations: "Numerical integer values use xsd:integer,
  xtce:HexadecimalType, xtce:OctalType, and xtce:BinaryType rules." Also
  4.4.5.3.5, p. 4-174: ``value="0xffff"``; 9.3.2.9, "ParameterToSet", p.
  9-8, and Annex A, pp. A-3 and A-4: ``<xtce:NewValue>0x00</xtce:NewValue>``
  and ``0x55``, where ``ParameterToSetType``'s ``NewValue`` is
  "integer=xs:integer" (XTCE 1.3 schema lines 2266 and 2268, XTCE 1.2 lines
  2202 and 2204).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 46 in the manual
<tcs-xtce.html#reading-contradictory-46>`__.

Differences between XTCE versions that bear on it: `1112-268
<xtce-version-differences.html#v1112-268>`__, `1112-272
<xtce-version-differences.html#v1112-272>`__, `1112-278
<xtce-version-differences.html#v1112-278>`__, `1112-585
<xtce-version-differences.html#v1112-585>`__, `1213-048
<xtce-version-differences.html#v1213-048>`__, `1213-055
<xtce-version-differences.html#v1213-055>`__, `1213-067
<xtce-version-differences.html#v1213-067>`__.

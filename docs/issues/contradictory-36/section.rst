.. _contradictory 36:

Contradictory 36: Table 4-6's title says unsigned, its rows signed
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Table 4-6 has the same title as Table 4-5,
"Settings for Uncalibrated Unsigned IntegerParameterType", but every row
of it is signed, with ``twosComplement``, ``onesComplement`` or
``signedMagnitude`` encodings, as in Table 4-15, "Settings for Calibrated
Signed IntegerParameterTypes". Its example ``SignedLongType`` gives its
``IntegerDataEncoding`` only a ``sizeInBits``, and the schema's default
``encoding`` is ``unsigned``: the type is signed (``signed`` defaults to
true) but the raw value the example describes is unsigned, which neither
the title nor the rows mean. Table 4-6 is also where signed sizes start
at 2 bits (`undefined 21`_).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  4157), its annotation (line 4159): "with the default being
  "unsigned""; ``IntegerDataType``'s ``signed`` (line 3662),
  ``default="true"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``encoding`` (lines 3921 and 3923) and
  ``signed`` (line 3509).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 59:
  ``IntegerDataType``'s ``signed``, ``default="true"``; its
  ``IntegerDataEncodingType`` (p. 60) is cut off at the page break,
  without the ``encoding`` attribute.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  2187), ``default="unsigned"``, without an annotation;
  ``IntegerDataType``'s ``signed`` (line 2084), ``default="true"``.
* 660.1-G-2: 4.3.2.5.2, Uncalibrated ParameterTypes, p. 4-111, Table
  4-5: "Settings for Uncalibrated Unsigned IntegerParameterType"; p.
  4-112, Table 4-6, the same title, rows "signed (use default)" with
  "twosComplement onesComplement signedMagnitude", and the example
  ``<xtce:IntegerParameterType name="SignedLongType">`` with
  ``<xtce:IntegerDataEncoding sizeInBits="32"/>``; 4.3.2.5.3, Calibrated
  ParameterTypes, p. 4-117, Table 4-15: "Settings for Calibrated Signed
  IntegerParameterTypes".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 36 in the manual
<tcs-xtce.html#reading-contradictory-36>`__.

Why no option: the schema's default ``encoding``, ``unsigned`` (XTCE 1.3 schema,
line 4157), decides the example, which gives none; the table's title is a copy
of Table 4-5's.

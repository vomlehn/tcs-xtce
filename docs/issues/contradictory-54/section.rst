.. _contradictory 54:

Contradictory 54: What ``signed`` means, and its values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description ties an integer type's ``signed`` to its raw
encoding: "The signed attribute is set to 'unsigned' if encoding is
unsigned (default is 'signed')", and its Tables 4-5, 4-7, 4-14 and 4-16
give ``@signed`` "unsigned" for every unsigned or BCD encoding, even for
a calibrated type whose values may be negative. The schema makes
``signed`` a boolean about the engineering value: "Flag indicating if
the engineering/calibrated data type used should support signed
representation. This should not be confused with the encoding type for
the raw value. The default is true." Under the schema an unsigned count
calibrated to negative values needs ``signed="true"``; under the
Element Description it is unsigned. Nor are "unsigned" and "signed"
values of ``xs:boolean``.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 8, says only that type attributes "provide hints on the precision
  required to store the data".
* XTCE 1.3 schema: ``IntegerDataType``'s ``signed`` (line 3662), its
  annotation (line 3664); ``ArgumentIntegerDataType``'s (lines 3615 and
  3617); ``type="boolean" default="true"``.
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.1, p. 8.
* XTCE 1.2 schema: the same, lines 3509 and 3511, and 3462 and 3464.
* XTCE 1.1 specification: A.2, "Schema Text", p. 59: a boolean, default
  true, without an annotation.
* XTCE 1.1 schema: ``IntegerDataType``'s ``signed`` (line 2084), a
  boolean, default true, without an annotation; only the form of the
  value conflicts.
* 660.1-G-2: 4.3.2.4.4.4, "signed Attribute", p. 4-86, as quoted; Table
  4-5, p. 4-111; Table 4-7, p. 4-112; Table 4-14, p. 4-116; Table 4-16,
  p. 4-118.
* 660.0-B-2: as XTCE 1.2, p. 18, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 54 in the manual
<tcs-xtce.html#reading-contradictory-54>`__.

Planned, and not yet implemented, is ``--resolve-open signed-encoding``,
with the resolutions ``reject`` (an integer type is refused where the
readings give it different values: where its ``signed`` disagrees with
its raw encoding under the Element Description's rule, such as
``signed="false"`` with ``twosComplement``, and a raw value with its top
bit set can occur, as only there do ``keep-raw`` and ``wrap`` differ),
``keep-raw`` (``signed`` is only a hint, and the value is the
encoding's: an 8-bit ``twosComplement`` ``FF`` is -1) and ``wrap`` (the
type's sign governs: the raw bits are read as unsigned for an unsigned
type and as two's complement for a signed one, so that the same ``FF``
is 255 for ``signed="false"``, and an ``unsigned`` encoding's ``FF`` is
-1 for ``signed="true"``). Its default will be ``keep-raw``, with
``reject`` and ``wrap`` selectable: an exception, approved by the user,
to the rule that the most restrictive reading is the default, as
``keep-raw`` is the schema's reading and what tcs-xtce does now. See
`Not implemented in the manual <tcs-xtce.html#not-implemented>`__.

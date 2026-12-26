.. _incomplete 1:

Incomplete 1: A binary ``initialValue`` whose size another value gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A binary type's ``initialValue`` is ``hexBinary``, whose "Extra bits are
truncated from the MSB (leftmost)": extra, that is, beyond the size of
the field. A binary encoding's ``SizeInBits`` is an
``IntegerValueType``, which may be a ``DynamicValue`` that another
parameter or argument gives. Then the field has no size of its own to
truncate to: the rule is given for a fixed size and not for one that
varies. Nothing says whether the value is truncated to the size that
other value has when the initial values are set, kept whole and the
other value set to match it, or refused.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: "BinaryDataEncoding: specifies the bit order, the size in bits".
* XTCE 1.3 schema: ``BinaryDataType``'s ``initialValue`` (lines 3363
  and 3365) and ``ArgumentBinaryDataType``'s (lines 3349 and 3351):
  "Extra bits are truncated from the MSB (leftmost)";
  ``BinaryDataEncodingType``'s ``SizeInBits`` (line 3863), an
  ``IntegerValueType``, whose ``DynamicValue`` (line 4933) another value
  gives.
* XTCE 1.2 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7: the same words.
* XTCE 1.2 schema: ``BinaryDataType``'s ``initialValue`` (lines 3210 and
  3212) and ``ArgumentBinaryDataType``'s (lines 3196 and 3198), the same
  annotation.
* XTCE 1.1 specification: not addressed; Annex A, p. 57,
  ``BinaryDataType``'s ``initialValue``: "Extra bits are truncated from
  the MSB (leftmost)".
* XTCE 1.1 schema: ``BinaryDataType``'s ``initialValue`` (lines 1987
  and 1989), the same annotation; ``BinaryDataEncodingType``'s
  ``SizeInBits`` (line 2289), an ``IntegerValueType``.
* 660.1-G-2: not addressed; 4.3.3.4, "initialValue Attribute", p. 4-125:
  "Any supplied initialValue should be interpreted as a format
  compatible with the referenced ParameterType".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 1 in the manual
<tcs-xtce.html#reading-incomplete-1>`__.

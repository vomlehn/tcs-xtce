.. _undefined 62:

Undefined 62: An array ``initialValue`` whose count another value gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An array type's ``initialValue`` gives "Initial values for the
individual elements of the array". A dimension's ``EndingIndex`` is an
``IntegerValueType``, which may be a ``DynamicValue`` that another
parameter or argument gives, so that the array has no count of its own.
Nothing says how many elements such an array starts with: as many as the
JSON gives, the other value then set to match; as many as that other
value has when the initial values are set, the JSON cut or filled out;
or whether the ``initialValue`` is allowed at all. Nor, where elements
must be added, what they start with.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayDataTypeType``'s ``initialValue`` (lines 3195
  and 3197): "Initial values for the individual elements of the array
  may be provided here at the type definition using JSON style array
  notation"; ``DimensionType``'s ``EndingIndex`` (line 3431) and
  ``ArgumentDimensionType``'s (line 3444), each an
  ``IntegerValueType``, whose ``DynamicValue`` (line 4933) another value
  gives.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no ``initialValue`` on an array type;
  ``DimensionType``'s ``EndingIndex`` (line 3278) is an
  ``IntegerValueType``.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; no array ``initialValue``.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 62 in the manual
<tcs-xtce.html#reading-undefined-62>`__.

.. _ambiguous 18:

Ambiguous 18: How the JSON ``initialValue`` of an array of several dimensions is laid out
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An array type's ``initialValue`` "may be multi-dimension, in which case
the sequence matches the sequence of the Dimension elements in the
DimensionList". That fits JSON arrays inside arrays, the first dimension
outermost, and as well one JSON array of every element, the dimensions
in their order. Yamcs reads arrays inside arrays.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayDataTypeType``'s ``initialValue`` (lines 3195
  and 3197): "It may be multi-dimension, in which case the sequence
  matches the sequence of the Dimension elements in the DimensionList."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no ``initialValue`` on an array type.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 18 in the manual
<tcs-xtce.html#reading-ambiguous-18>`__.

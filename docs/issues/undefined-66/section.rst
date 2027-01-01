.. _undefined 66:

Undefined 66: The ``initialValue`` of an entry that holds part of an array
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``ArrayParameterRefEntry`` or ``ArrayArgumentRefEntry`` with a
``DimensionList`` holds only part of its array, a subset, while the
parameter's or argument's ``initialValue`` gives every element of the
whole array. Nothing says which elements the part starts with: those at
the part's own indices; the first ones, as many as the part holds; or
whether the ``initialValue`` is allowed at all with a subset. A
``DimensionList`` the same size as the type's is, the schema says, not a
subset, and keeps the whole ``initialValue``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArrayParameterRefEntryType`` (lines 404 and 406):
  "Specify the dimension sizes if you subsetting the array ... otherwise
  the ones in the ParameterType are assumed"; its sequence (lines 410
  and 412): "Only used for subsetting an array"; its ``DimensionList``
  (lines 414 and 416): "The dimension here if used for subsetting must be less than
  the ones in the type. It's not a subset if its the same size";
  ``ArgumentArrayArgumentRefEntryType``'s ``DimensionList`` (lines 279
  and 281) and ``ArgumentArrayParameterRefEntryType``'s (lines 300 and
  302), the same. ``ParameterType``'s ``initialValue`` (lines 1104 and
  1106) and ``ArgumentType``'s (lines 1689 and 1691) give "arrays using
  JSON syntax", and ``ArrayDataTypeType``'s (lines 3195 and 3197) "the
  individual elements of the array", each of the whole array.
  ``DimensionType`` (lines 3423 and 3429), which an entry's
  ``DimensionList`` is a list of: for partial entries of an array, a
  starting and an ending index, counted from zero, which settles the
  point (see the reading).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same ``ArrayParameterRefEntryType`` (lines 367
  and 369) and its ``DimensionList`` (lines 377 and 379); no
  ``initialValue`` on an array type, and ``ParameterType``'s
  ``initialValue`` (lines 1067 and 1069) lists scalar forms only.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ArrayParameterRefEntryType`` (lines 537 and 539):
  "the entry may represent only a part of the Array"; no array
  ``initialValue``.
* 660.1-G-2: 4.3.2.5.4.1, p. 4-120: an entry's dimension sizes "can be
  subset", saying nothing of the ``initialValue``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 66 in the manual
<tcs-xtce.html#reading-undefined-66>`__.

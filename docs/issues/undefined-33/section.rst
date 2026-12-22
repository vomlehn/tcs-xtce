.. _undefined 33:

Undefined 33: An enumeration or integer that chooses an indirect entry
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IndirectParameterRefEntry``'s value is a parameter's name or, with
``aliasNameSpace``, its alias, but nothing says which of an enumeration's
raw value or label that is, nor how an integer is one. (A
``ParameterInstance`` uses the calibrated value by default.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IndirectParameterRefEntryType`` (line 572), its
  annotation (line 574): "The value of the parameter in ParameterInstance
  must use either the name of the Parameter or its alias"; its
  ``aliasNameSpace`` (line 581); ``ParameterInstanceRefType``'s
  ``useCalibratedValue`` (line 1040), default ``true``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IndirectParameterRefEntryType`` (lines 535
  and 537; ``aliasNameSpace``, line 544) and ``useCalibratedValue`` (line
  1003).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 29, the same
  annotation.
* XTCE 1.1 schema: the same, ``IndirectParameterRefEntryType`` (lines 524
  and 526; ``aliasNameSpace``, line 533) and ``useCalibratedValue`` (line
  681).
* 660.1-G-2: 4.3.4.8.8, "IndirectParameterRefEntry", pp. 4-144 and 4-145:
  "The value of the parameter in parameter instance must use either the
  name of the parameter or its alias" and "The ParameterInstance should hold
  the name of a parameter", without types.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 33 in the manual
<tcs-xtce.html#reading-undefined-33>`__.

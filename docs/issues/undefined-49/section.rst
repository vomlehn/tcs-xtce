.. _undefined 49:

Undefined 49: Comparing floats
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Nothing says at what precision ``==`` compares a float: the schema gives a
comparison's value as an ``xs:double``, converted to the parameter's type
and "truncated" to its size in bits, while the Element Description uses
``xsd:float`` or ``xsd:double`` "depending on the precision".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType`` (lines 4684 and 4686): the value
  "needs to be converted to a type matching the Parameter being compared
  to" and "is truncated to use the least significant bits that match the
  bit size of the Parameter"; its ``value`` (lines 4695 and 4697):
  "float=xs:double".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonType`` (lines 4410 and 4412; its
  ``value``, lines 4421 and 4423).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 63: the same
  annotation of ``ComparisonType``.
* XTCE 1.1 schema: the same, ``ComparisonType`` (lines 2397 and 2399); the
  ``value`` has no annotation.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", p. 3-8: "For
  FloatParameterType, xsd:float or xsd:double is used, depending on the
  precision."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 49 in the manual
<tcs-xtce.html#reading-undefined-49>`__.

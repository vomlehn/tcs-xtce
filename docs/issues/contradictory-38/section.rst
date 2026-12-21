.. _contradictory 38:

Contradictory 38: ``useCalibratedValue="false"`` for parameters and commands
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says how a comparison's ``value`` string is to be
converted, and its two cases are the reverse of each other: for telemetry
parameters, ``useCalibratedValue="false"`` converts the value to the
data encoding's type and ``true`` to the parameter type's; for command
parameters, ``false`` uses the parameter type's and otherwise the data
encoding's. The schema makes no such difference: ``ArgumentComparisonType``
is "Identical to ComparisonType", and an argument reference's
``useCalibratedValue``, like a parameter's, defaults to the calibrated
value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType``'s ``useCalibratedValue``
  (line 1040), ``default="true"``; ``ArgumentInstanceRefType``'s (line
  1556), its annotation (line 1558): "Typically the calibrated/engineering
  value is used and that is the default."; ``ArgumentComparisonType``
  (line 1368), its annotation (line 1370): "Identical to ComparisonType
  but supports argument instance references."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (line 1003),
  ``ArgumentInstanceRefType`` (lines 1509 and 1511) and
  ``ArgumentComparisonType`` (line 1331).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 33:
  ``useCalibratedValue``, ``default="true"``; it has no comparisons of
  arguments.
* XTCE 1.1 schema: ``ParameterInstanceRefType``'s ``useCalibratedValue``
  (line 681), ``default="true"``; no argument comparisons.
* 660.1-G-2: 3.4.3.2.6, value Attribute, p. 3-8: "For telemetry
  parameters: 1) If the useCalibratedValue is 'false', then the value
  should be converted to the ParameterType's DataEncoding data type
  ... 2) If the flag is 'true', then the ParameterType's data type should
  be used." and "For command parameters: 1) If the useCalibratedValue is
  'false', then the data type represented by the ParameterType is used.
  2) Otherwise, the data type represented by the DataEncoding is used.";
  3.4.4, ParameterInstanceReferences, p. 3-18: "The default value of
  useCalibratedValue is 'true'."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 38 in the manual
<tcs-xtce.html#reading-contradictory-38>`__.

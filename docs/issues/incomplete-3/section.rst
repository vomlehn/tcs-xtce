.. _incomplete 3:

Incomplete 3: A value of a type without a data encoding in a packet
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A type's data encoding is optional: the schema says it "is only necessary
when the type is telemetered in some form", and the Element Description
calls a parameter of such a type a session variable, supplied by the
processing system. Nothing says what a container or command that lays one
out holds: the rule is given for local values, and not for such an entry.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203), its annotation (line
  3205): "The encoding elements are optional because they describe the raw
  wire encoded form of the data type. Encoding is only necessary when the
  type is telemetered in some form. Local variables and derived typically
  do not require encoding"; ``ArgumentBaseDataType`` (line 3247), "Identical
  to BaseDataType".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BaseDataType`` (lines 3050 and 3052),
  ``ArgumentBaseDataType`` (line 3094).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BaseDataType`` (line 1919), whose encodings are
  optional, with no annotation on them.
* 660.1-G-2: 5.10, "Defining Session Variables", p. 5-30: "Session
  variables or parameters are parameters with a ParameterType that has no
  DataEncoding element ... The method of delivery is not specified in
  XTCE".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 3 in the manual
<tcs-xtce.html#reading-incomplete-3>`__.

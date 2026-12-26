.. _contradictory 28:

Contradictory 28: Instance 0
~~~~~~~~~~~~~~~~~~~~~~~~~~~~

By the schema, an ``instance`` of 0 selects a parameter's present value,
or, inside a container, its first occurrence there; the Element Description says
it means the last value decoded. They differ for a parameter that is
twice in one container.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  annotation (line 1035): "a 0 value for count means use the current
  value of the parameter or the first value in a container"; ``instance``
  (line 1039), ``default="0"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 996 and 998), ``instance`` (line 1002).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 674 and 676), ``instance`` (line 680).
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", p. 3-18: "An instance
  of zero means the last decommutated value of the named Parameter (Last
  Recorded Value)"; also 4.3.2.3.6, "AlarmConditions", p. 4-56: "parameter
  instance zero (last recorded value)"; and 5.8.3, "In RestrictionCriteria",
  p. 5-29: unqualified references "that ... have an instance of zero first
  refer to the entries in that container". Also 3.4.3.2.3, "instance
  Attribute", p. 3-7: "The instance defaults to zero or the last value";
  4.3.4.9.5.3, p. 4-154: "The default instance is 'zero' (the most recent
  instance)".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 28 in the manual
<tcs-xtce.html#reading-contradictory-28>`__.

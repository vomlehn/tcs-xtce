.. _undefined 71:

Undefined 71: A size or count from a value that isn't an integer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A size, a count or an index is an integer (``IntegerValueType``), and a
``DynamicValue`` takes it from "a parameter instance", any parameter or
argument, adjusted by a ``LinearAdjustment`` whose slope and intercept are
doubles. Nothing says what a value that isn't an integer gives: a float, an
enumeration, or an integer whose adjusted value isn't a whole number.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerValueType`` (line 4923), its annotation (line
  4925): "Contains an Integer value; value may be provided directly or via
  the value in a parameter"; ``DynamicValueType`` (line 4803), its
  annotation (line 4805): "Uses a parameter instance to obtain the value";
  ``ArgumentDynamicValueType`` (line 1485); ``LinearAdjustmentType`` (line
  6147), whose ``slope`` and ``intercept`` are ``double``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IntegerValueType`` (line 4627),
  ``DynamicValueType`` (line 4524), ``ArgumentDynamicValueType`` (line
  1443), ``LinearAdjustmentType`` (line 5729).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``IntegerValueType`` (line 2605), its ``DynamicValue``
  (line 2613), the same annotation, and its ``LinearAdjustment``.
* 660.1-G-2: 3.4.5.3, "DynamicValue Element", p. 3-19: "uses a
  ParameterInstanceRef to look up the size in the named parameter value
  table. The value may be adjusted using the slope and intercept of a
  line", nothing on a value that isn't whole.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 71 in the manual
<tcs-xtce.html#reading-undefined-71>`__.

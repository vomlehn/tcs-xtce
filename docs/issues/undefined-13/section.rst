.. _undefined 13:

Undefined 13: Values that a boolean or enumeration doesn't list
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A boolean has "two values only", and ``oneStringValue`` and
``zeroStringValue`` name them, but nothing says what a raw 2, or a string
that is neither, is. For enumerations, nothing says what a raw value that
no label lists means, nor what a label given twice, or a ``maxValue``
range's label, encodes as. The nearest is the alarm's
``defaultAlarmLevel``, which is about alarms, not validity.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BooleanDataType`` (lines 3396 and 3398): "has two
  values only: "True" (1) or "False" (0)"; its ``oneStringValue`` (lines
  3408 and 3410): "Enumeration string representing the 1 value";
  ``EnumeratedDataType``'s ``EnumerationList`` (lines 3503 and 3505):
  "Unordered list of label/value pairs where values cannot be
  duplicated" (nothing of labels); ``ValueEnumerationType``'s ``maxValue``
  (line 5688): "the label maps to a range"; ``EnumerationAlarmType``'s
  ``defaultAlarmLevel`` (lines 6091 and 6093): "Alarm state name for when
  no enumeration alarms evaluate to true".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``BooleanDataType`` (lines 3243
  and 3245), ``oneStringValue`` (lines 3255 and 3257),
  ``EnumerationList`` (lines 3350 and 3352), ``maxValue`` (line 5328),
  ``defaultAlarmLevel`` (lines 5673 and 5675).
* XTCE 1.1 specification: not addressed; Annex A, p. 57, ``BooleanDataType``:
  "Contains a boolean value"; p. 58, ``EnumeratedDataType``.
* XTCE 1.1 schema: ``BooleanDataType`` (lines 1995 and 1997), "Contains a
  boolean value", ``oneStringValue`` (line 2007) without annotation;
  ``EnumeratedDataType`` (line 2012) and ``ValueEnumerationType`` (line
  2965), with no ``maxValue``; ``EnumerationAlarmType``'s
  ``defaultAlarmLevel`` (line 3078) without annotation.
* 660.1-G-2: 4.3.2.4.3.3, "initialValue Attribute", p. 4-77: "The mapping
  of values to labels is defined by the implementation"; 4.3.2.4.3.6,
  "EnumerationList/Enumeration Element", p. 4-78: "specifies the
  value/label pairs of the enumeration"; 4.3.2.4.3.8, "MaxValue
  Attribute", p. 4-79: "the value and maxValue attributes form a range
  associated with the label"; 4.3.2.4.3.11.3, "defaultAlarmLevel
  Attribute", p. 4-80: "the alarm level for labels/values not matched";
  4.3.2.4.7.2, "oneStringValue Attribute", p. 4-98: "the string associated
  with value '1'". None says what an unlisted value is.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 13 in the manual
<tcs-xtce.html#reading-undefined-13>`__.

Differences between XTCE versions that bear on it: `1112-669
<xtce-version-differences.html#v1112-669>`__.

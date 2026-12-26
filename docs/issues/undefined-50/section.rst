.. _undefined 50:

Undefined 50: Ordering enumerations
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Comparisons are on calibrated values, which for an enumeration are labels,
and ``<`` and the like are allowed, but nothing says how labels order; a
label may stand for several raw values.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonOperatorsType`` (line 4671) includes ``<``,
  ``<=``, ``>`` and ``>=``; ``ComparisonType``'s ``value`` (line 4697):
  "enum=xs:string from EnumerationList"; ``EnumerationAlarmType`` (line
  6079): "Enumeration labels may represent several raw/uncalibrated
  values".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonOperatorsType`` (line 4397),
  ``ComparisonType``'s ``value`` (line 4423) and ``EnumerationAlarmType``
  (line 5661).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", pp. 63
  and 64: ``ComparisonOperatorsType``.
* XTCE 1.1 schema: not addressed; ``ComparisonOperatorsType`` (line 2408).
* 660.1-G-2: 3.4.3.2.5, "comparisonOperator Attribute", p. 3-8: "==, <, <=,
  >, >=, and !="; 3.4.3.2.6, "value Attribute", p. 3-9: "for enumerations
  one of the valid labels for the ParameterType is specified"; 4.3.2.4.3.8,
  "MaxValue Attribute", p. 4-79: value and maxValue "form a range associated
  with the label".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 50 in the manual
<tcs-xtce.html#reading-undefined-50>`__.

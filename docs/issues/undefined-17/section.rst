.. _undefined 17:

Undefined 17: What a time written in a document means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison's or an assignment's value is a string in the XML Schema
type of the XTCE type, ``xs:duration`` for a relative time and
``xs:dateTime`` for an absolute one. Nothing says how an
``xs:dateTime``, a civil time, compares with a value counted from an
epoch whose time scale is undefined (`undefined 15`_).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonType``'s ``value`` (lines 4695 and 4697),
  ``ArgumentAssignmentType``'s ``argumentValue`` (lines 1362 and 1364)
  and ``ParameterToSetType``'s ``NewValue`` (lines 2266 and 2268):
  "Specify value as a string compliant with the XML schema (xs) type
  specified for each XTCE type: ... absolute time=xs:dateTime".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation: ``ComparisonType``'s ``value``
  (lines 4421 and 4423), ``ArgumentAssignmentType``'s ``argumentValue``
  (lines 1325 and 1327), ``ParameterToSetType``'s ``NewValue`` (lines
  2202 and 2204).
* XTCE 1.1 specification and schema: not addressed; ``ComparisonType``'s
  ``value`` (line 2404) has no annotation.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", pp. 3-8 to 3-9: "In the case
  of RelativeTimeParameterType and AbsoluteTimeParameterType values,
  xsd:duration and xsd:dateTime are used. Specifying the time zone is
  recommended."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 17 in the manual
<tcs-xtce.html#reading-undefined-17>`__.

Differences between XTCE versions that bear on it: `1112-469
<xtce-version-differences.html#v1112-469>`__, `1112-529
<xtce-version-differences.html#v1112-529>`__.

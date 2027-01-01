.. _undefined 18:

Undefined 18: The regular expressions of string types
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string type's ``restrictionPattern`` is "a regular expression", but
nothing gives its syntax, nor whether the pattern must match all of the
string. The schema says as much of the string alarm's patterns.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringDataType``'s ``restrictionPattern`` (lines
  3760 and 3762): "restriction pattern is a regular expression" (the same
  in ``ArgumentStringDataType``, lines 3729 and 3731); ``StringDataType``
  (line 3744): "The restriction pattern is a regular expression enforcing
  the string value to this pattern"; ``StringAlarmLevelType`` (lines 6215
  and 6217): "The specific implementation of the regular expression
  syntax is not specified in the schema at this time."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``restrictionPattern`` (lines
  3603 and 3605), ``StringDataType`` (line 3587), ``StringAlarmLevelType``
  (lines 5797 and 5799).
* XTCE 1.1 specification: Annex A, p. 60, ``restrictionPattern``:
  "restriction pattern is a regular expression"; p. 77, the string alarm:
  "Pattern may be a regular expression".
* XTCE 1.1 schema: ``StringDataType``'s ``restrictionPattern`` (lines 2131
  and 2133), the same annotation; ``StringAlarmType``'s ``StringAlarm``
  (lines 3156 and 3158): "Pattern may be a regular expression".
* 660.1-G-2: 4.3.2.4.2.4, "RestrictionPattern Attribute", p. 4-69: "used
  to restrict the string with this regular expression"; its examples use
  anchored patterns, ``restrictionPattern="^PSU-B:"`` (4.3.2.2.3.3.2,
  p. 4-20), "Only strings that start with 'PSU-B:'", and ``"^REDALERT"``
  (4.3.2.4.2.9.4, "defaultAlarmLevel Attribute", p. 4-74), restricted to
  strings that start with it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 18 in the manual
<tcs-xtce.html#reading-undefined-18>`__.

Why no option for the match: the Element Description's examples settle
that a part of the string may match (4.3.2.2.3.3.2, p. 4-20;
4.3.2.4.2.9.4, p. 4-74), so tcs-xtce follows them (`where the Element
Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). The
syntax stays open.

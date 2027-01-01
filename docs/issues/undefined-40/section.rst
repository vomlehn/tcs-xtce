.. _undefined 40:

Undefined 40: The regular expressions of string alarms
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The syntax of a string alarm's regular expression is not specified, nor
whether a pattern must match the whole string or a part of it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``StringAlarmLevelType`` (lines 6215 and 6217): "The
  specific implementation of the regular expression syntax is not specified
  in the schema at this time"; its ``matchPattern`` (line 6220).
  ``StringAlarmType`` (line 6230), which the manual names, has no such
  text.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``StringAlarmLevelType`` (lines 5797 and 5799).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 77: "Pattern may be
  a regular expression".
* XTCE 1.1 schema: ``StringAlarmType`` (line 3146), its ``StringAlarm``
  (lines 3156 and 3158): "Pattern may be a regular expression"; no syntax.
* 660.1-G-2: the syntax is not addressed; 4.3.2.4.2.9, "StringAlarm
  Element", p. 4-74: "used to set an alarm against an associated string
  pattern". On matching part of the string, its example in
  4.3.2.4.2.9.4, "defaultAlarmLevel Attribute", p. 4-74, restricts a
  ``StringParameterType`` to "strings that start with 'REDALERT'"
  (``restrictionPattern="^REDALERT"``) and gives it a critical
  ``StringAlarm`` with ``matchPattern="SHIELDS DOWN TO"``, "the critical
  alarm regarding 'SHIELDS DOWN TO'"; that alarm can be raised only if a
  pattern may match part of the string.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 40 in the manual
<tcs-xtce.html#reading-undefined-40>`__.

Why no option for the match: the specification and schemas leave open
whether a pattern matches the whole string, and the Element Description's
example settles that a part of it may match (4.3.2.4.2.9.4, p. 4-74), so
tcs-xtce follows it (`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). The
syntax stays open.

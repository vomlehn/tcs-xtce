.. _undefined 46:

Undefined 46: Raw values no label lists, in an alarm
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An enumeration's raw values that map to no label are to be an alarm case,
but what that alarm is, is left to the implementation; and
``defaultAlarmLevel`` is for values that no alarm in the list matches,
without saying whether these are among them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EnumerationAlarmType`` (lines 6077 and 6079):
  "Implementations should implicitly define this as an alarm case, of which
  the manifestation of that is program/implementation specific"; its
  ``defaultAlarmLevel`` (lines 6091 and 6093): "Alarm state name for when no
  enumeration alarms evaluate to true".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EnumerationAlarmType`` (lines 5659 and 5661;
  ``defaultAlarmLevel``, lines 5673 and 5675).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", pp. 75
  and 76: "Alarm conditions for Enumerations", and ``defaultAlarmLevel``
  without annotation.
* XTCE 1.1 schema: not addressed; ``EnumerationAlarmType`` (lines 3057 and
  3059), its ``defaultAlarmLevel`` (line 3078) without annotation.
* 660.1-G-2: 4.3.2.4.3.11.3, "defaultAlarmLevel Attribute", p. 4-80: "the
  alarm level for labels/values not matched in the EnumerationAlarmList",
  not saying whether a raw value with no label is one.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 46 in the manual
<tcs-xtce.html#reading-undefined-46>`__.

Differences between XTCE versions that bear on it: `1112-669
<xtce-version-differences.html#v1112-669>`__.

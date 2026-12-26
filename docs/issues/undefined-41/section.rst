.. _undefined 41:

Undefined 41: How kinds of alarm combine
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An alarm may have static ranges, change ranges, multi-ranges, labels or
patterns, and ``AlarmConditions`` (or a ``CustomAlarm``). Within
``AlarmConditions`` the alarm is the highest level to test true, and within
multi-ranges the most severe range's, but nothing says how the kinds
combine with each other.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), its ``AlarmConditions`` (lines
  5806 and 5808): "the alarm should be the highest level to test true";
  ``NumericAlarmType`` (line 6173) adds ``StaticAlarmRanges``,
  ``ChangeAlarmRanges`` and ``AlarmMultiRanges`` (lines 6180, 6185 and
  6190), all optional; ``AlarmMultiRangesType`` (line 5837): "The most
  severe range level of value within the ranges is the level of the alarm".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419; ``AlarmConditions``,
  lines 5427 and 5429), ``NumericAlarmType`` (line 5755) and
  ``AlarmMultiRangesType`` (line 5454).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 75: "the alarm
  should be the highest level to test true".
* XTCE 1.1 schema: the same, ``AlarmType`` (line 3010; ``AlarmConditions``,
  lines 3015 and 3017) and ``NumericAlarmType`` (line 3101).
* 660.1-G-2: 4.3.2.3.6, "AlarmConditions", p. 4-56: "the alarm 'returns' the
  most severe level to test 'true'"; 4.3.2.3.8, "MultiRange", p. 4-62:
  "processed so that the most severe range is the level of the alarm";
  neither across kinds.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 41 in the manual
<tcs-xtce.html#reading-undefined-41>`__.

Differences between XTCE versions that bear on it: `1112-720
<xtce-version-differences.html#v1112-720>`__.

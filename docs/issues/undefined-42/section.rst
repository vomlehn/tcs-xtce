.. _undefined 42:

Undefined 42: Which level a ``CustomAlarm`` raises
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomAlarm``'s algorithm returns a boolean, and ``CustomAlarmType`` has
no level attribute, so the level that ``true`` raises is unstated.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CustomAlarmType`` (lines 4720 and 4722): "The
  algorithm is assumed to return a boolean value: true or false"; its
  ``InputAlgorithm`` (lines 4727 and 4729): "Algorithm returns a boolean."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``CustomAlarmType`` (lines 4446 and 4448; its
  ``InputAlgorithm``, lines 4453 and 4455).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 75:
  ``CustomAlarm`` is "An escape for ridiculously complex alarm conditions".
* XTCE 1.1 schema: not addressed; ``AlarmType``'s ``CustomAlarm`` (lines
  3020 and 3022) is an ``InputAlgorithmType``, with no return value stated.
* 660.1-G-2: not addressed; 4.3.2.3.3.4, "CustomAlarm", pp. 4-51 and 4-53.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 42 in the manual
<tcs-xtce.html#reading-undefined-42>`__.

Why no option: the schema has a ``CustomAlarm``'s algorithm return a boolean and
gives no level (XTCE 1.3 schema, ``CustomAlarmType``, lines 4722 and 4729), and
tcs-xtce's hook returns a level, so the application that writes the hook already
chooses the level it means.

Differences between XTCE versions that bear on it: `1112-633
<xtce-version-differences.html#v1112-633>`__.

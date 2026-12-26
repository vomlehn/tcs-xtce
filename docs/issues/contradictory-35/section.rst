.. _contradictory 35:

Contradictory 35: Whether ``ValidRange`` applies to raw or calibrated values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's ``validRangeAppliesToCalibrated`` defaults to ``true``, and
its annotation recommends ranges in calibrated values; the Element
Description says so once ("after calibration (typically)"), but elsewhere
that a valid range applies to the raw value, before calibration, and
that for a float type ``validRangeAppliesToCalibrated`` is ignored. Its
command-side figure allows either.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``validRangeAppliesToCalibrated`` of
  ``FloatDataType``'s and ``IntegerDataType``'s ``ValidRange`` (lines
  3569 and 3642) and of ``ValidFloatRangeSetType`` and
  ``ValidIntegerRangeSetType`` (lines 3796 and 3813), ``default="true"``,
  each annotated (lines 3571, 3644, 3798 and 3815): "By default and
  general recommendation, the valid range is specified in
  engineering/calibrated values, although this can be adjusted."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 3416, 3489, 3635 and 3652, annotated
  at lines 3418, 3491, 3637 and 3654.
* XTCE 1.1 specification: not addressed in the text; Figure 7.3, p. 8,
  shows "validRangeAppliesToCalibrated =true".
* XTCE 1.1 schema: ``validRangeAppliesToCalibrated``, ``default="true"``,
  without annotation, on ``NumericDataType`` (line 2103) and on the
  argument types' ``ValidRangeSet`` (lines 909 and 931).
* 660.1-G-2: 4.3.2.3.9, "ValidRange and Alarms", p. 4-64: "the legal
  range of values for this numeric DataEncoding after calibration
  (typically)"; against it, 4.3.2.4.4.2, "validRangeAppliesToCalibrated
  Attribute", p. 4-86: "ValidRange occurs on the raw values, before
  Calibration"; 4.3.2.4.6.2, "validRangeAppliesToCalibrated Attribute",
  p. 4-94: "The validRangeAppliesToCalibrated attribute is ignored since
  the ValidRange check is always applied before calibration"; Figure
  4-10, "Relationship of ParameterType Elements", p. 4-17, puts the
  "ValidRange Check" before "Calibration"; and for commands, 4.4.2.1,
  "General", p. 4-160: "ValidRange checks may be applied before
  calibration (units to raw) to the encoding data type or applied after
  reverse calibration".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 35 in the manual
<tcs-xtce.html#reading-contradictory-35>`__.

Differences between XTCE versions that bear on it: `1112-127
<xtce-version-differences.html#v1112-127>`__, `1112-318
<xtce-version-differences.html#v1112-318>`__, `1112-701
<xtce-version-differences.html#v1112-701>`__, `1112-703
<xtce-version-differences.html#v1112-703>`__, `1112-707
<xtce-version-differences.html#v1112-707>`__.

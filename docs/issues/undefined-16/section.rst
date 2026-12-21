.. _undefined 16:

Undefined 16: A calibrator on an enumeration or boolean
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets an enumeration's or a boolean's ``IntegerDataEncoding``
have a ``DefaultCalibrator``, and the Element Description says a
calibrator may be applied to "various other ParameterTypes", but not
whether the labels then match the raw or the calibrated value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203), the base of
  ``EnumeratedDataType`` (line 3496) and ``BooleanDataType`` (line 3396),
  allows an ``IntegerDataEncoding`` (line 3226), whose
  ``IntegerDataEncodingType`` has ``DefaultCalibrator`` (line 4146):
  "Calibrator to be applied to the raw uncalibrated value to arrive at the
  engineering/calibrated value"; ``ValueEnumerationType``'s ``value``
  (line 5683): "Numeric raw/uncalibrated value to associate with a string
  enumeration label", which doesn't say what a calibrated value matches.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``BaseDataType`` (line 3050),
  ``DefaultCalibrator`` (line 3910), ``ValueEnumerationType`` (line 5319).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same structure, without annotations:
  ``BaseDataType`` (line 1919), ``IntegerDataEncodingType``'s
  ``DefaultCalibrator`` (line 2175); ``ValueEnumerationType`` (line 2965).
* 660.1-G-2: 4.3.2.2.5.6.1, "General", p. 4-31: "it is not impossible in
  XTCE for the calibrator to be applied from the IntegerDataEncoding to
  IntegerParameterType, or even various other ParameterTypes";
  4.3.2.4.3.5, "IntegerDataEncoding Element", p. 4-78, of enumerations:
  "They can be calibrated or uncalibrated"; 4.3.2.5.3, "Calibrated
  ParameterTypes", p. 4-116: "Only certain integer telemetry parameters
  and float parameters will use calibrators".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 16 in the manual
<tcs-xtce.html#reading-undefined-16>`__.

Differences between XTCE versions that bear on it: `1112-312
<xtce-version-differences.html#v1112-312>`__.

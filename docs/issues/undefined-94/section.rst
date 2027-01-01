.. _undefined 94:

Undefined 94: No context and no default calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An integer or float encoding's ``DefaultCalibrator`` is optional, and
applies when none of its context calibrators' criteria hold. Where it has
context calibrators and no default, and none of their criteria hold,
nothing says whether the engineering value is the raw value, as for a
type with no calibrator, or whether the value is in error. The schema
says only that a context that doesn't match "results in the default
element being used". `Contradictory 13`_ is near it: a context that
replaces the default with nothing, which the schema describes and can't
express.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerDataEncodingType``'s ``DefaultCalibrator``
  (line 4146), whose annotation (line 4148) applies it "when no Context
  Calibrators are provided or evaluate to true", and its
  ``ContextCalibratorList`` (line 4151); ``FloatDataEncodingType``'s
  (lines 4053, 4055 and 4058); ``ContextMatchType`` (line 4712), whose
  annotation (line 4714) says "It is possible that no match evaluates to
  true, which results in the default element being used".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``IntegerDataEncodingType``'s ``DefaultCalibrator``
  (lines 3910 and 3912) and ``ContextCalibratorList`` (line 3915), and
  ``FloatDataEncodingType``'s (lines 3817 and 3822), annotated as in 1.3;
  ``ContextMatchType`` (line 4438) without the sentence.
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``DefaultCalibrator``
  (line 2175) and ``ContextCalibratorList`` (line 2176), "Use the first
  one that tests true"; ``FloatDataEncodingType``'s (lines 2210 and
  2211). Neither says what applies when none does.
* 660.1-G-2: 4.3.2.2.5.7.4, "DefaultCalibrator and ContextCalibratorList
  Elements", p. 4-36: the ``DefaultCalibrator`` "may be used to define a
  calibrator that will apply by default", without saying what applies
  where there is none.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 94 in the manual
<tcs-xtce.html#reading-undefined-94>`__.

Why no option: the XTCE 1.3 schema's ``ContextMatchType`` (line 4714)
leaves the default in use where no context matches, and the
``DefaultCalibrator`` is optional, so with none nothing calibrates the
value; for XTCE 1.2 the Green Book's contexts saying when calibrations
are active (3.4.3.7, p. 3-16) carries the same reading.

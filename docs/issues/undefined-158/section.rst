.. _undefined 158:

Undefined 158: Whether encoding inverts a telemetry type's calibrator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE's documents describe a calibrator in one direction only: it maps a
telemetry parameter type's raw value, as the packet holds it, to its
engineering value. A tool that builds a telemetry packet, such as a
simulator or a test tool, may be given the engineering value, and then
needs the raw value the calibrator maps to it. Nothing says whether such
a tool takes the value back through the calibrator, or must be given the
raw value instead; nor, for a calibrator that maps several raw values to
one engineering value, such as a polynomial of degree 2, or none to
some, such as a spline without extrapolation, which raw value it gives
or whether it refuses. Decoding never meets the point, so no document
raises it by itself: only encoding a value from its engineering value
does.

Two other points touch it. `Undefined 151`_ is how a
``MathOperationCalibrator`` in particular is taken back, which this
point leaves open too. `Contradictory 57`_ is the direction of a
command's calibrator, an argument type's or a parameter type's in a
``CommandMetaData``, whose readings each say how encoding uses it, so
this point concerns telemetry parameter types only. A time type's
``scale`` and ``offset`` are attributes of its encoding, not a
calibrator, and aren't part of it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, lists calibrations among the information on how a parameter's
  value is encoded, without saying how one is applied when it is.
* XTCE 1.3 schema: ``CalibratorType`` (line 2813), whose annotation
  gives the transform from the raw value to the engineering value only;
  ``PolynomialCalibratorType`` (line 2883) and ``SplineCalibratorType``
  (line 2900), the same; ``ContextCalibratorType`` (line 4703).
* XTCE 1.2 specification: the same, 6.1.2.1, p. 7.
* XTCE 1.2 schema: the same, ``CalibratorType`` (line 2670),
  ``PolynomialCalibratorType`` (line 2740), ``SplineCalibratorType``
  (line 2757) and ``ContextCalibratorType`` (line 4429).
* XTCE 1.1 specification and schema: not addressed; ``CalibratorType``
  (line 1574).
* 660.1-G-2: not addressed; 4.3.2.2.6, "Numeric
  Calibrators--FloatDataEncoding and IntegerDataEncoding", pp. 4-40 to
  4-44, describes the calibrators only as calibrations.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 158 in the manual
<tcs-xtce.html#reading-undefined-158>`__.

Text to add, for a committee proposal: the schema's annotation of
``CalibratorType`` should say whether a tool that encodes a telemetry
parameter's value from its engineering value takes it back through the
calibrator, and if so which raw value it gives where several calibrate
to the engineering value and what it does where none does; or that such
a tool must be given the raw value. tcs-xtce refuses to invert one by
default, and inverts it on request, until the committee settles it.

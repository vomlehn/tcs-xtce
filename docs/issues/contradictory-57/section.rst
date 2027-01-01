.. _contradictory 57:

Contradictory 57: Which way a command's calibrator runs
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema defines every calibrator as one that transforms "a source
data type raw/uncalibrated value (e.g. an integer count from a
spacecraft) to an engineering unit/calibrated value", for arguments as
for parameters. The Element Description says command calibrators "take
values that are already in their proper units and convert them to an
encoding for uplink": the same polynomial or spline maps engineering
values to raw ones. A tool must invert the curve to send a command under
the schema, and evaluate it directly under the Element Description, and
the two give different bits.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CalibratorType`` (line 2813), its annotation (line
  2815), as quoted; ``DefaultCalibrator`` (lines 4053 and 4055, and 4146
  and 4148).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``CalibratorType`` (lines 2670 and 2672),
  ``DefaultCalibrator`` (lines 3817 and 3819, and 3910).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``CalibratorType`` (lines 1574 and
  1576): "convert to and from bit compacted numerical data".
* 660.1-G-2: 4.4.2.1, "General" (of command parameter types), p. 4-160,
  its third bullet, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 57 in the manual
<tcs-xtce.html#reading-contradictory-57>`__.

Why no option: every normative text that gives a calibrator's direction
runs it from the raw value to the engineering value, with no exception
for commands (XTCE 1.3 schema, lines 2815, 4055 and 4148); only the
informative Element Description reverses it, and where it contradicts
the normative text, the normative text is followed.

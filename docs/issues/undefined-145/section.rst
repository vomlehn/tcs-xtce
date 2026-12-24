.. _undefined 145:

Undefined 145: A unit's ``uncalibrated`` and ``raw`` forms
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Unit``'s ``form`` says which value the unit is of: ``calibrated``,
the default, ``uncalibrated`` or ``raw``. The XTCE 1.2 schema names the
three and says nothing of how ``uncalibrated`` and ``raw`` differ. The
XTCE 1.3 schema gives each a meaning of its own (``uncalibrated``, the
value taken from the data before calibration, in the system's own data
type; ``raw``, the value as the data holds it, before that conversion),
but its ``UnitFormType`` says the two are "typically synonymous, but
there are exceptions" and names none, and ``form``'s own annotation
speaks of "the raw/uncalibrated value" as one. The Element Description
names only the calibrated and the raw value. Nothing says when the two
differ.

Locations:

* XTCE 1.3 specification: not addressed; 6.2.3, "Unit", p. 16, says
  nothing of ``form``.
* XTCE 1.3 schema: ``UnitType``'s ``form`` (line 5662), its annotation
  (line 5664); ``UnitFormType`` (line 6339), its annotation (line 6341),
  as quoted, and the annotations of its values.
* XTCE 1.2 specification: not addressed; the same section, p. 16.
* XTCE 1.2 schema: ``form`` (line 5302); ``UnitFormType`` (line 5906),
  whose values have no annotations.
* XTCE 1.1 specification: not addressed; 7.2.3, "Unit", p. 17.
* XTCE 1.1 schema: not addressed: ``UnitType`` (line 2957) has no
  ``form``.
* 660.1-G-2: 4.3.2.2.4.2, "Form Attribute", p. 4-23, which speaks of the
  calibrated value and the raw value only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 145 in the manual
<tcs-xtce.html#reading-undefined-145>`__.

Why no option: tcs-xtce computes nothing from a unit or its ``form``; it
only reports the ``form`` as written, so none of its output depends on
the reading. The schema's type decides only what a document may hold.

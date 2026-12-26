.. _undefined 15:

Undefined 15: Time types: calibrators, epochs and ``OffsetFrom``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A time encoding's ``scale`` and ``offset`` describe "a y=mx+b
relationship", but nothing says whether they apply before or after the
calibrator of the integer encoding inside it. The epochs are TAI, J2000,
UNIX and GPS: TAI is a time scale, not an instant, though the Element
Description, and the XTCE 1.1 schema, give it one (1 January 1958); no
other epoch's instant, no epoch's time scale and not that of a date
without a zone is given. ``OffsetFrom`` says times are relative to others
without saying how the values combine.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EncodingType`` (lines 3998 and 4000): "Use scale and
  offset to describe a y=mx+b relationship"; its ``IntegerDataEncoding``
  (line 4013) of ``IntegerDataEncodingType``, whose ``DefaultCalibrator``
  is at line 4146; ``EpochType`` (lines 4040 and 4042): "The enumerations
  are TAI (used by CCSDS and others), J2000, UNIX (also known as POSIX),
  and GPS", a union of ``date``, ``dateTime`` and ``EpochTimeEnumsType``
  (line 4436); ``ReferenceTimeType`` (lines 5530 and 5532): "Most time
  values are relative to another time e.g. seconds are relative to
  minutes", with ``OffsetFrom`` (line 5535).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations: ``EncodingType`` (lines 3762 and
  3764), ``EpochType`` (lines 3804 and 3806), ``EpochTimeEnumsType`` (line
  4167), ``ReferenceTimeType`` (lines 5175 and 5177), ``OffsetFrom`` (line
  5180).
* XTCE 1.1 specification: Annex A, p. 57, the time ``Encoding``: "Scale
  and offset are used in a y =mx +b type relationship"; p. 62,
  ``EpochType``: "TAI (which correlates to 1 January 1958)"; p. 72,
  ``ReferenceTimeType``: "Most time values are relative to another time".
* XTCE 1.1 schema: ``BaseTimeDataType``'s ``Encoding`` (lines 1957 and
  1959): "Scale and offset are used in a y =mx +b type relationship";
  ``EpochType`` (lines 2304 and 2306): "Epochs may be specified as a date
  or TAI (which correlates to 1 January 1958)", TAI the only name;
  ``ReferenceTimeType`` (lines 2898 and 2900), the same annotation, with
  ``OffsetFrom`` (line 2903).
* 660.1-G-2: 4.3.2.4.8.3, "units, scale, and offset Attributes", p. 4-102:
  "The scale attribute supplies a scaling factor for the encoded value";
  4.3.2.4.8.5, "ReferenceTime--OffsetFrom Element", p. 4-102: "the
  stringing together of several dissimilar but related time parameters";
  4.3.2.4.8.6, "ReferenceTime--Epoch Element", p. 4-102: "the string
  International Atomic Time (TAI, January 1, 1958)".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 15 in the manual
<tcs-xtce.html#reading-undefined-15>`__.

The TAI epoch's date is settled: the specification and the XTCE 1.2 and 1.3
schemas leave it open, and the Element Description gives it, January 1, 1958
(4.3.2.4.8.6, p. 4-102), so tcs-xtce follows it (`where the Element Description
settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__).
The order of a calibrator and ``scale`` and ``offset``, the other epochs'
instants, the time scales and how ``OffsetFrom`` combines values stay open.

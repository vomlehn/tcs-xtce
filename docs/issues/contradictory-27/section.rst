.. _contradictory 27:

Contradictory 27: Change alarms: absolute or signed
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says the absolute value of each range and of each sampled
change is taken to evaluate a change alarm. The Element Description's
examples have signed ranges, a negative bound for a fall and a positive
one for a rise. Read one way, a change of -12 against a range of 10 is
in alarm; read the other, the ranges are compared with the signed change.
The schema's annotation sets the ranges with ``maxInclusive`` alone, and
doesn't say what the absolute value of a range with a negative bound is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its annotation
  (line 5920): "To set the ranges use maxInclusive" and "it is further
  assumed the absolute value of each range and sampled value it taken to
  evaluate the alarm".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ChangeAlarmRangesType`` (lines
  5524 and 5526).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; the ``ChangeAlarmRanges`` annotation
  (lines 3113 and 3115) has no such sentence.
* 660.1-G-2: 4.3.2.3.7.4, "ChangeAlarmRanges--Delta", p. 4-61: "severe
  range: x <= -10 and x >= 10"; 4.3.2.3.7.5, "ChangeAlarmRanges--Rate of
  Change", p. 4-62: "severe range: x <= -10% and x >= 10%". Its
  4.3.2.3.7.3.3, "changeBasis Attribute", p. 4-61, says of
  ``absoluteChange`` "the absolute value change between samples is
  calculated", which can be read either way.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 27 in the manual
<tcs-xtce.html#reading-contradictory-27>`__.

Why no option for a ``ChangeAlarmRanges``: the schema's annotation
compares the change and the ranges without their signs, and sets the ranges
with ``maxInclusive`` (XTCE 1.3 schema, line 5920); the Element
Description's examples use only ranges symmetric about zero, where the
signed and absolute change agree, so nothing contradicts it. A time's
``ChangePerSecondAlarmRanges`` (``TimeAlarmRangesType``, lines 6279 and
6281) says nothing of absolute values, and stays open.

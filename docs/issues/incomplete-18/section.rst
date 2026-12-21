.. _incomplete 18:

Incomplete 18: A change alarm before enough samples exist
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A change alarm judges a sample by how much the value changed since the
sample ``spanOfInterestInSamples`` before it. The first samples a
monitor sees have no such sample before them. The schema says the alarm
requires the span "to have passed before it is to trigger", so that it
raises nothing then, but not what the alarm reports for those samples:
that the value is normal, or that it has no alarm level at all, as it
hasn't been judged. The two differ for every change alarm, on its first
samples.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920): "The alarm also requires the spanOfInterest in
  both samples and seconds to have passed before it is to trigger";
  ``TimeAlarmType``'s ``ChangePerSecondAlarmRanges`` (line 6279), whose
  annotation says nothing of it.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ChangeAlarmRangesType``
  (lines 5524 and 5526).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", p.
  4-61, which says which samples are used, not what comes before them.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 18 in the manual
<tcs-xtce.html#reading-incomplete-18>`__.

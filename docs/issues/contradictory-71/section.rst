.. _contradictory 71:

Contradictory 71: ``spanOfInterestInSamples`` for a change per second
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says ``spanOfInterestInSamples`` "should be
ignored if changeType is set to 'changePerSecond'", and that
``spanOfInterestInSeconds`` "must be set to a positive value" then. The
schema says "The alarm also requires the spanOfInterest in both samples
and seconds to have passed before it is to trigger", and its defaults
are ``changeType="changePerSecond"`` and
``spanOfInterestInSeconds="0"``: a ``ChangeAlarmRanges`` that gives
neither is valid under the schema and an issue under the Element
Description, and a change per second waits for both spans under the
schema and for the seconds alone under the Element Description.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), its attributes (lines 5924 to 5927).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5524, 5526 and 5530 to 5533.
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same "both
  samples and seconds".
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115), its attributes (lines 3136 and 3137).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", and
  4.3.2.3.7.3.5, "spanOfInterestInSeconds Attribute", p. 4-61, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 71 in the manual
<tcs-xtce.html#reading-contradictory-71>`__.

The two agree on one thing: the span in samples doesn't set how far back
a change per second is taken. The schema calculates a time based change
with ``spanOfInterestInSeconds`` (line 5920), and the Element Description
ignores the span in samples then, so taking the change since the sample
``spanOfInterestInSamples`` before, where that is above 1, is no
reading.

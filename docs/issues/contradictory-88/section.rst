.. _contradictory 88:

Contradictory 88: ``spanOfInterestInSamples`` above 1
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a change alarm's change "is calculated over the number
of samples specified in spanOfInterestInSamples": with a span of 2,
each sample is compared with the one two before it, the change taken
whole or, as the words also allow, per sample over the span. The Element
Description says a span of 2 means "every other sample is used in the
calculation": only every second sample is judged, against the one
judged before it, and the samples between are left out. For a span of
1 the two agree, as every sample is compared with the one before it;
above 1 they judge different samples. This is a change per sample's
span; for a change per second, whose span the Element Description says
to ignore, see `contradictory 71`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), and its ``spanOfInterestInSamples`` (line
  5926), default 1.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ChangeAlarmRangesType`` (lines 5524 and
  5526).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115) and its ``spanOfInterestInSamples`` (line 3136).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", p.
  4-61: a value of two means "every other sample is used in the
  calculation".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 88 in the manual
<tcs-xtce.html#reading-contradictory-88>`__.

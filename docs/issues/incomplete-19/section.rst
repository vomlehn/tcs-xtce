.. _incomplete 19:

Incomplete 19: A sample between those a change alarm judges
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description reads ``spanOfInterestInSamples`` as choosing
which samples a change alarm uses: with a span of two, "every other
sample is used in the calculation". Read so (`contradictory 88`_), an
alarm judges only one sample in every span, against the one a span
before it. Neither the Element Description nor the schema says what the
alarm reports for the samples between those judged: that the value is
normal, that it has no alarm level at all, as it hasn't been judged, or
that it keeps the level last reported, as nothing new is known. The
three differ for every such alarm whose span is above 1.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), whose
  annotation (line 5920) takes the change over the span, and says
  nothing of samples left out.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ChangeAlarmRangesType`` (lines 5524 and
  5526).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115).
* 660.1-G-2: 4.3.2.3.7.3.4, "spanOfInterestInSamples Attribute", p.
  4-61, which says which samples are used, not what the others are
  given.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 19 in the manual
<tcs-xtce.html#reading-incomplete-19>`__.

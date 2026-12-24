.. _incomplete 30:

Incomplete 30: A change per second over ``spanOfInterestInSeconds``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

For a change per second, the schema says that the time
``spanOfInterestInSeconds`` gives "is used to calculate the change",
and that the alarm waits for that time to pass before it is to trigger.
It doesn't say which earlier sample the change is taken from, though
samples seldom come exactly ``spanOfInterestInSeconds`` apart: the
latest at least that long before, the earliest within it, or another;
nor whether the change over the span is divided by the time between the
samples, a change per second as ``changePerSecond``'s name says, or
compared with the ranges as it is. The two agree only where the span is
1 second and the samples are exactly that far apart; which sample is
open for every span. The Element Description says the span must be
positive for a change per second (`contradictory 71`_), and its example
of a percentage change "per second" gives a span of 1, without saying
how another span is used. What the alarm reports before the span has
passed is `incomplete 18`_.

A tool may refuse a change per second with a ``spanOfInterestInSeconds``,
or take the change since the latest sample at least that long before,
divided by the time between the two samples.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), as quoted, and its ``spanOfInterestInSeconds``
  (line 5927).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5524, 5526 and 5533.
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115), and its ``spanOfInterestInSeconds`` (line 3137).
* 660.1-G-2: 4.3.2.3.7.3.5, "spanOfInterestInSeconds Attribute", p.
  4-61, which says only that it must be positive for a change per
  second; 4.3.2.3.7.5, "ChangeAlarmRanges--Rate of Change", pp. 4-61
  and 4-62, whose example gives a span of 1.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 30 in the manual
<tcs-xtce.html#reading-incomplete-30>`__, ``--resolve-open
change-seconds-span``.

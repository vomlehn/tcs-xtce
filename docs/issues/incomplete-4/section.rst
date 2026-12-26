.. _incomplete 4:

Incomplete 4: How long a day, a month and a year are
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A time's units, and the ``timeUnits`` of a time's alarm ranges, may be
``days``, ``months`` and ``years``, and a relative time's value, an
``xs:duration``, may count years, months and days. The schema says how
long none is: it warns of "ambiguity involving leap seconds and leap
days", and asks only that "the system should document how the leaps are
handled". A day may be 86,400 seconds, or 86,401 where it has a leap
second. A month may be a calendar month, whose length depends on the
date it is counted from, as XML Schema's own arithmetic on durations has
it; a mean month; or a fixed one, such as 30 days; likewise a year.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``TimeUnitsType`` (line 5626), its annotation (line
  5628): "It is best practice to avoid days, months, and years due to
  ambiguity involving leap seconds and leap days. If these are used, the
  system should document how the leaps are handled."; the time
  encoding's ``units`` (line 4024), ``TimeAlarmRangesType``'s
  ``timeUnits`` (line 6291), and a relative time's ``initialValue`` of
  type ``duration`` (lines 3701 and 3711).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``TimeUnitsType`` (line 5271), its annotation (line
  5273): "days, months, years have obvoius ambiguity and should be
  avoided"; ``units`` (line 3788).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TimeUnits`` (line 2945), its annotation (line 2947),
  as in 1.2; ``units`` (line 1968), and ``timeUnits`` (lines 3187 and
  3199); ``RelativeTimeType`` (lines 2907 and 2909): "nY represents the
  number of years, nM the number of months", without their length.
* 660.1-G-2: 4.3.2.4.8.2, "initialValue Attribute", p. 4-101: "The
  initialValue attribute is a string formatted to xsd:duration. (See
  javax.xml.datatype for an implementation of this type.)" and the
  example "P1Y2M3DT10H30M (1 year, 2 months, 3 days, 10 hours, and 30
  minutes)". ``javax.xml.datatype``'s ``Duration`` gives a length in
  seconds only from a start instant, as calendar arithmetic does.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 4 in the manual
<tcs-xtce.html#reading-incomplete-4>`__.

Differences between XTCE versions that bear on it: `1213-084
<xtce-version-differences.html#v1213-084>`__.

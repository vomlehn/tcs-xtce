.. _undefined 43:

Undefined 43: The level of a value outside every ``AlarmMultiRanges`` range
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Values outside every range of ``AlarmMultiRanges`` are "non-normal", but
not which level they are; and a ``Range``'s ``level`` has no default and
isn't required.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmMultiRangesType`` (lines 5835 and 5837) and its
  ``Range`` (lines 5842 and 5844): "Ranges within the value spectrum
  non-specified are non-normal"; ``MultiRangeType``'s ``level`` (line 6165),
  optional, with no default. Against the first, ``MultiRangeType``'s
  ``rangeForm`` (line 6162) draws the inside form's bands from "-normal"
  to "+normal", so that values beyond every inside range are normal.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmMultiRangesType`` (lines 5452 and 5454;
  ``Range``, lines 5459 and 5461, both spelling it "sprectrum") and
  ``MultiRangeType``'s ``level`` (line 5747); ``rangeForm`` (line 5744)
  draws the inside form from "-green" at its low end only.
* XTCE 1.1 specification and schema: not addressed; there is no
  ``AlarmMultiRanges``.
* 660.1-G-2: not addressed; 4.3.2.3.8, "MultiRange", pp. 4-62 and 4-64:
  "the most severe range is the level of the alarm", and ranges "may
  overlap, be of the same level, and so forth".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 43 in the manual
<tcs-xtce.html#reading-undefined-43>`__.

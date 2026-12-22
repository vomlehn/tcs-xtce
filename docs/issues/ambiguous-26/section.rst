.. _ambiguous 26:

Ambiguous 26: Whether the middle of an outside ``AlarmMultiRanges`` range is normal
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Range`` of an ``AlarmMultiRanges`` whose ``rangeForm`` is
``outside``, the schema's default for it, puts in alarm the values below
its minimum and above its maximum. The documents leave open what the
values between the two are. The schema's note on ``rangeForm`` describes
the outside form as a run of levels with normal in the middle, so those
values would be normal. Its note on ``AlarmMultiRanges`` says values in
no range are non-normal, and the outside form's range, as both that note
and the Element Description spell it out, is only the two stretches
beyond the bounds; so those values, where no other range covers them,
would be in no range, and not normal, at a level `undefined 43`_ leaves
open. The readings differ on every such value the type can have.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmMultiRangesType`` (lines 5835 and 5837) and its
  ``Range`` (lines 5842 and 5844): the outside form is the two stretches
  "(-inf, min) or (-inf,min] and [max, +inf) or (max,+inf)", and
  "Ranges within the value spectrum non-specified are non-normal";
  ``MultiRangeType`` (lines 6154 and 6156), "a 'barber pole'
  definition", and its ``rangeForm`` (lines 6160 and 6162), ``outside``
  by default, a run of levels from severe below through normal to severe
  above.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmMultiRangesType`` (lines 5452 and
  5454; ``Range``, lines 5459 and 5461), without the intervals;
  ``MultiRangeType`` (lines 5736 and 5738) and its ``rangeForm`` (lines
  5742 and 5744), the run of levels alone.
* XTCE 1.1 specification and schema: not addressed; there is no
  ``AlarmMultiRanges``.
* 660.1-G-2: 4.3.2.3.8.1, "AlarmMultiRange--rangeForm", p. 4-64: for
  outside, the ranges are the stretches below the minimum and above the
  maximum, and nothing is said of the values between them; 4.3.2.3.8,
  "MultiRange", p. 4-62: the most severe range gives the level.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 26 in the manual
<tcs-xtce.html#reading-ambiguous-26>`__.

.. _ambiguous 13:

Ambiguous 13: Inclusive bounds of alarm ranges
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

For ``rangeForm="outside"``, "each min, max pair are a range: (-inf, min)
or (-inf, min], and [max, inf) or (max, inf)", without saying which
attribute gives which: whether ``minInclusive`` puts the bound in the
alarm range or in the range inside it. The Element Description reads
``minInclusive="-5"`` and ``maxInclusive="5"`` as "the normal range is -5
< x < 5", so inclusive bounds are in alarm, and says "the 'min'
specification always implies that it 'points' towards -Infinity". Read as
the closed range [min, max], as ``FloatRangeType``'s "including itself"
suggests, a value at an inclusive bound is normal.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmRangesType`` (line 5758), its ``rangeForm``
  (line 5791), annotation (line 5793): "This means each min, max pair are a
  range: (-inf, min) or (-inf, min], and [max, inf) or (max, inf)";
  ``AlarmMultiRangesType`` (lines 5835 and 5837): "outside -- (-inf, min)
  or (-inf,min] and [max, +inf) or (max,+inf)"; ``FloatRangeType`` (line
  6106): ``minInclusive`` (lines 6111 and 6113), "Minimum decimal/real
  number value including itself."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``AlarmRangesType`` (line 5378), its ``rangeForm``
  (lines 5411 and 5413), gives only the order of the bands, without
  intervals; ``FloatRangeType`` (lines 5688 and 5693) as XTCE 1.3.
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 74,
  reprints the 1.1 schema's annotation.
* XTCE 1.1 schema: ``AlarmRangesType`` (lines 2998 and 3000): "The ranges
  given are valid for numbers lower than the min and higher than the max
  values"; ``FloatRangeType`` (line 3048), its attributes "borrowed from
  the W3C schema language" (line 3050).
* 660.1-G-2: 4.3.2.3.7.2.1, "rangeForm - Outside Alarms", p. 4-58: "the
  normal range is -5 < x < 5;", p. 4-59: "the warning range is -20 < x <=
  -5 and 5 <= x < 20;" and "In XTCE, the 'min' specification always
  implies that it 'points' towards -Infinity"; 4.3.2.3.8.1,
  "AlarmMultiRange--rangeForm", p. 4-64: for outside, "(-inf, min];",
  "(-inf, min);", "[max, inf);" and "(max, inf);".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 13 in the manual
<tcs-xtce.html#reading-ambiguous-13>`__.

Why no option: the specification and the schemas leave the point open, and the
Element Description settles it with its example, "the normal range is -5 < x <
5" for ``minInclusive="-5"`` and ``maxInclusive="5"`` (4.3.2.3.7.2.1, p. 4-58),
so tcs-xtce follows it (`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). Yamcs reads
the range as ``[min, max]``, which ``--match-implementation alarm-bounds:yamcs``
copies.

Differences between XTCE versions that bear on it: `1213-159
<xtce-version-differences.html#v1213-159>`__, `1213-160
<xtce-version-differences.html#v1213-160>`__, `1213-161
<xtce-version-differences.html#v1213-161>`__.

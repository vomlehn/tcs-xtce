.. _undefined 45:

Undefined 45: Static alarm ranges that don't nest
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In the 1.2 and 1.3 schemas, less severe static ranges are a subset of more
severe ones (or the reverse, for ``inside``), but nothing says what ranges
that aren't mean. The 1.1 schema says ranges should not overlap, and that
the most severe applies when they do.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmRangesType`` (lines 5758 and 5760): "either less
  severe ranges are a subset of more severe ranges (outside), or more severe
  ranges are a subset of less severe ranges (inside)".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmRangesType`` (lines 5378 and 5380).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 74: "These ranges
  should not overlap, but if they do, assume the most severe range is to be
  applied."
* XTCE 1.1 schema: the same, ``AlarmRangesType`` (lines 2998 and 3000).
* 660.1-G-2: 4.3.2.3.7.2, "StaticAlarmRanges--Fixed Ranges",
  pp. 4-58 and 4-59, gives only nested examples, in which a value in the
  ranges of two levels is at the more severe (4.3.2.3.7.2.1 and
  4.3.2.3.7.2.2).
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 45 in the manual
<tcs-xtce.html#reading-undefined-45>`__.

Why no option: the nesting is stated only in documentation, which can't
make a document invalid (XTCE 1.3, 6.3, p. 16), and every meaning given to
ranges that don't nest puts a value at the most severe level whose range
holds it.

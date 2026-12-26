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
* 660.1-G-2: not addressed; 4.3.2.3.7.2, "StaticAlarmRanges--Fixed Ranges",
  pp. 4-58 and 4-59, gives only nested examples.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 45 in the manual
<tcs-xtce.html#reading-undefined-45>`__.

Differences between XTCE versions that bear on it: `1112-695
<xtce-version-differences.html#v1112-695>`__.

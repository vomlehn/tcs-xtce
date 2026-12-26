.. _contradictory 26:

Contradictory 26: The default of ``minConformance``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3 the schema gives ``minConformance`` ``default="1"``, while its
annotation says that when the attribute is not given it is equal to
``minViolations``. The two differ whenever ``minViolations`` is more than
1. XTCE 1.2 has no ``default``, so there the annotation alone applies.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType``'s ``minConformance`` (line 5822) has
  ``default="1"``; its annotation (line 5824): "If this attribute is not
  specified, it is treated as being equal to minViolations (symmetric)."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no contradiction; ``AlarmType``'s ``minConformance``
  (line 5444) has the same annotation (line 5446) and no ``default``.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no ``minConformance``, only
  ``minViolations`` (line 3026).
* 660.1-G-2: not addressed; 4.3.2.3.3.2, "minConformance", p. 4-49: "the
  number of successive non-violations that remove the alarm state",
  without a default.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (no default).

tcs-xtce's reading: `contradictory 26 in the manual
<tcs-xtce.html#reading-contradictory-26>`__.

Differences between XTCE versions that bear on it: `1112-620
<xtce-version-differences.html#v1112-620>`__, `1213-143
<xtce-version-differences.html#v1213-143>`__.

.. _contradictory 33:

Contradictory 33: The default ``rangeForm``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's default ``rangeForm`` is ``outside``. The Element
Description agrees in one place and calls ``inside`` "the default" in two
others, one of which also says ``inside`` is "the opposite of its
default".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmRangesType`` (line 5758), its ``rangeForm``
  (line 5791), and ``MultiRangeType`` (line 6154), its ``rangeForm``
  (line 6160): ``default="outside"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmRangesType`` (lines 5378 and 5411)
  and ``MultiRangeType`` (lines 5736 and 5742).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no ``rangeForm``.
  ``AlarmRangesType`` (line 2998) is always outside: "The ranges given
  are valid for numbers lower than the min and higher than the max
  values" (line 3000).
* 660.1-G-2: 4.3.2.3.7.2.1, "rangeForm - Outside Alarms", p. 4-58: "When
  the attribute rangeForm is 'outside' (the default)"; against it,
  4.3.2.3.7.6, "ChangeAlarm rangeForm--Outside/Inside", p. 4-62:
  "Inside, the default, and outside here have a consistent
  interpretation", and 4.3.2.3.8.1, "AlarmMultiRange--rangeForm", p. 4-64,
  the same sentence, after "the rangeForm should be set to the opposite
  of its default, to inside".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 33 in the manual
<tcs-xtce.html#reading-contradictory-33>`__.

Differences between XTCE versions that bear on it: `1112-683
<xtce-version-differences.html#v1112-683>`__, `1112-695
<xtce-version-differences.html#v1112-695>`__.

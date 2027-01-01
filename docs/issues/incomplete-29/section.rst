.. _incomplete 29:

Incomplete 29: The order of a change alarm's ranges of the inside form
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema's ``ChangeAlarmRangesType`` says a change alarm's ranges are
set by their ``maxInclusive``, each level's, taken as an absolute value,
at least the less severe level's, from watch to severe. That order fits
the outside form, in which each more severe range lies outside the less
severe ones. ``AlarmRangesType``, which ``ChangeAlarmRangesType``
extends, gives an inside form too, in which each more severe range lies
within the less severe ones, so that its ``maxInclusive`` is at most
theirs. The change alarm's annotation doesn't say whether its order
holds for the inside form, which it contradicts there, or what order
inside ranges take. The Element Description says that a change alarm's
two forms are read as a static alarm's are, without speaking of the
order.

A tool may refuse a change alarm of the inside form with more than one
range, where an order matters, or take the order as the outside form's
alone, reading inside ranges as ``AlarmRangesType``'s inside form
nests them.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), which orders the ranges' ``maxInclusive``
  from normal through severe; ``AlarmRangesType`` (lines 5758 and 5760),
  whose two forms nest the other way round, and its ``rangeForm`` (line
  5791).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ChangeAlarmRangesType`` (lines 5524 and
  5526), ``AlarmRangesType`` (lines 5378 and 5380) and ``rangeForm``
  (line 5411).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed: ``ChangeAlarmRanges`` (line 3113)
  gives no order, and ``AlarmRangesType`` (line 2998) has no
  ``rangeForm``.
* 660.1-G-2: 4.3.2.3.7.3.1, p. 4-61, that change ranges are like static
  ones and "similar rules apply"; 4.3.2.3.7.6, "ChangeAlarm
  rangeForm--Outside/Inside", p. 4-62, that the two forms read
  consistently with the static ranges'; neither gives an order.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 29 in the manual
<tcs-xtce.html#reading-incomplete-29>`__.

Why no option: the Element Description reads a change alarm's
``rangeForm`` as a static alarm's, making the schema's order the outside
form's.

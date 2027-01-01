29. .. _reading-incomplete-29:

    **The order of a change alarm's ranges of the inside form**
    (`incomplete 29`_). tcs-xtce reads a ``ChangeAlarmRanges`` of the
    inside form as ``AlarmRangesType``'s inside form says: each range
    raises its level where the change lies inside it, and the most severe
    level among those that hold the change is the alarm's. The schema's
    order of a change alarm's ranges is the outside form's. tcs-xtce
    doesn't check that a change alarm's ranges, of either form, keep an
    order or nest; static ranges that don't nest are taken as written,
    too (`reading-undefined-45`_).

    Why no option: ``ChangeAlarmRangesType`` extends ``AlarmRangesType``
    (XTCE 1.3 schema, line 5923), so it has its ``rangeForm``, whose
    inside form inverts the ranges, more severe ones lying within less
    severe ones (lines 5760 and 5791). ``ChangeAlarmRangesType``'s own
    annotation gives one order of ``maxInclusive`` values, with no
    condition on the form (line 5920), which for an inside alarm of more
    than one range is the outside form's nesting. The Element
    Description, in the section on exactly this, says a change alarm's
    inside and outside forms read as a static alarm's do (660.1-G-2,
    4.3.2.3.7.6, p. 4-62), and so the annotation's order is the outside
    form's alone. The ``--resolve-open`` issue ``change-inside-order``,
    with its ``reject`` reading, is gone; ``outside-only``, which was its
    ``tcsxtce-0`` pin too, is what tcs-xtce does.

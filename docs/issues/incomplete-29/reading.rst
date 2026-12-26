29. .. _reading-incomplete-29:

    **The order of a change alarm's ranges of the inside form**
    (`incomplete 29`_). By default tcs-xtce refuses, as unsupported, a
    ``ChangeAlarmRanges`` of the inside form (``rangeForm="inside"``, or
    no ``rangeForm`` under ``--resolve-open range-form:inside``) that
    gives more than one range (``--resolve-open
    change-inside-order:reject``); with one range there is no order.
    ``change-inside-order:outside-only`` takes the schema's order as the
    outside form's alone, and reads an inside change alarm's ranges as
    ``AlarmRangesType``'s inside form says: each raises its level where
    the change lies inside it, and the most severe level among those
    that hold the change is the alarm's. It was tcs-xtce 0's reading,
    which ``change-inside-order:tcsxtce-0`` and ``all:tcsxtce-0`` give
    too. Under either reading, tcs-xtce doesn't check that a change
    alarm's ranges, of either form, keep an order or nest;
    ``--resolve-open alarm-nesting`` reads static ranges only
    (`reading-undefined-45`_).

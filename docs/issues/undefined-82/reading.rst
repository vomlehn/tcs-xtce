82. .. _reading-undefined-82:

    **An alarm in an array that reads an element of the array**
    (`undefined 82`_). tcs-xtce rejects a ``ContextMatch``,
    ``AlarmConditions`` or ``CustomAlarm`` input of a value in an array
    that reads an element of that array by index (``--resolve-open
    alarm-own-array:reject``, its only resolution): no reasonable reading
    exists, as an index taken as written reads one element for every
    element's alarm, an element that may come after the value and isn't
    yet decoded, and nothing in XTCE says how one would be taken relative
    to the value. With ``--skip-unsupported`` a context is dropped, and
    the others drop the alarm.

46. .. _reading-undefined-46:

    **Raw values no label lists, in an alarm** (`undefined 46`_). Only
    ``--resolve-open unlisted-enum:accept`` lets a packet hold such a
    value; the other readings of `undefined 13`_ refuse it first. Under
    ``--resolve-open unlisted-enum-alarm:default-level`` tcs-xtce gives it
    the alarm's ``defaultAlarmLevel``, normal unless the document says
    otherwise, as for a label that no ``EnumerationAlarm`` names. Under
    ``unlisted-enum-alarm:watch``, ``warning``, ``distress``, ``critical``
    or ``severe`` it is at that level, as the schema calls such a value an
    alarm case, while labels that no ``EnumerationAlarm`` names keep the
    ``defaultAlarmLevel``. Normal isn't offered as a level of its own, as
    the schema makes such a value an alarm case. The run-time codec and the
    generated Python, Rust, C and C++ give the same levels.

    By default tcs-xtce refuses, under ``unlisted-enum:accept``, an alarm on
    an enumerated type whose integer encoding can hold a raw value no label
    lists as unsupported (``--resolve-open unlisted-enum-alarm:reject``);
    the reading of tcs-xtce 0 is ``unlisted-enum-alarm:default-level``,
    which ``unlisted-enum-alarm:tcsxtce-0`` and ``all:tcsxtce-0`` give
    too.

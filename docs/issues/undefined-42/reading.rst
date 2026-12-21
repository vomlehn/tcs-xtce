42. .. _reading-undefined-42:

    **Which level a** ``CustomAlarm`` **raises** (`undefined 42`_).
    tcs-xtce's hook returns a level, 0 (normal) to 5 (severe).

    Why no option: the schema has a ``CustomAlarm``'s algorithm return a boolean
    and gives no level (XTCE 1.3 schema, ``CustomAlarmType``, lines 4722 and
    4729), and tcs-xtce's hook returns a level, so the application that writes
    the hook already chooses the level it means.

42. .. _reading-undefined-42:

    **Which level a** ``CustomAlarm`` **raises** (`undefined 42`_). By
    default tcs-xtce refuses a ``CustomAlarm`` as unsupported
    (``--resolve-open custom-alarm-level:reject``), as its algorithm
    returns a boolean and nothing says which level ``true`` raises.
    Under ``custom-alarm-level:hook-level``, tcs-xtce 0's reading,
    tcs-xtce's own, the application's hook for the alarm returns a level
    rather than a boolean, 0 (normal) to 5 (severe), so the application
    that writes the hook chooses the level it means (see Custom
    algorithms); ``custom-alarm-level:tcsxtce-0`` and ``all:tcsxtce-0``
    give it too. A level above 5 is the error ``AlarmLevel``, and a hook
    that can't give one says so, the error ``AlarmFailed``; a hook that
    isn't set gives 0.

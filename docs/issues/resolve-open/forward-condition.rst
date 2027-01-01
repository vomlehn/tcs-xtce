* - ``forward-condition``
  - ``reject``
  - A criterion, ``IncludeCondition`` or ``IndirectParameterRefEntry`` on
    a value the telemetry packet decodes after it is refused as
    unsupported (`contradictory 79`_). For an
    ``IndirectParameterRefEntry`` or a lookup's criteria it is the only
    reading, as the value isn't known when the condition is. For a
    telemetry ``IncludeCondition`` it is the only one implemented:
    ``history``, the parameter's value from the last packet that held
    it, is planned (see `Not implemented`_). A derived container's
    ``RestrictionCriteria`` on its own entries are no part of it (see
    `reading-contradictory-17`_), and a command's ``IncludeCondition`` on
    a later argument is ``forward-argument-condition``.

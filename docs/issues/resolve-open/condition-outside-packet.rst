* - ``condition-outside-packet``
  - ``reject``
  - An alarm's ``AlarmConditions`` or ``ContextMatch``, or a
    ``ValidityCondition``, that tests a parameter its packet doesn't
    carry is refused as unsupported (`undefined 161`_). It is the only
    resolution, as no known implementation reads these otherwise. An
    ``IncludeCondition`` or ``RestrictionCriteria`` on such a parameter
    is no point of it: the Green Book settles them (see
    `reading-undefined-161`_).

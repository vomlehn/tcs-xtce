* - ``forward-condition``
  - ``reject``
  - A criterion, ``IncludeCondition`` or ``IndirectParameterRefEntry`` on
    a value the telemetry packet decodes after it, or a command's
    ``IncludeCondition`` on an argument whose entry comes after it, is
    refused as unsupported (`contradictory 79`_). For an
    ``IndirectParameterRefEntry`` or a lookup's criteria it is the only
    reading, as the value isn't known when the condition is. For a
    telemetry ``IncludeCondition`` it is the only one implemented:
    ``history``, the parameter's value from the last packet that held
    it, is planned (see `Not implemented`_).
* -
  - ``decode-then-test``
  - A derived container's ``RestrictionCriteria`` on its own entries
    are tested once those are decoded; where they don't hold, the next
    derived container is tried from the same place (`contradictory
    17`_). Source: the Green Book, 5.8.3 (p. 5-29) and its example in
    4.3.4.9.3 (p. 4-151). A command's ``IncludeCondition`` on a later
    argument stays refused.
* -
  - ``given-value``
  - A command's ``IncludeCondition`` on an argument whose entry comes
    after it in the command, or one a base meta-command's condition
    compares that a derived meta-command places, tests, when the command
    is built, the value the program gives that argument; decoding such a command fails with
    ``Undecodable``, as the argument isn't read yet (see
    `reading-contradictory-79`_). Telemetry's conditions and criteria
    are read as under ``reject``. Source: the Green Book's example in
    5.8.4 (p. 5-29), whose condition compares a value that comes later.

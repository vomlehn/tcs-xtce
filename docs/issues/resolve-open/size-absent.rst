* - ``size-absent``
  - ``reject``
  - A size, count or index from a value with an ``IncludeCondition`` is
    refused as unsupported, as XTCE doesn't say what it is when the
    value is absent (`undefined 72`_).
* -
  - ``runtime-error``
  - Decoding and encoding fail with ``Missing`` when the value is
    absent.
* -
  - ``last-value``
  - Not built yet: when the value is absent, the size or count would be
    the one its last recorded value gives, read from the current value
    table. Giving it is an error that says so. Source: the Green Book,
    3.4.4, p. 3-17, where instance 0 is "the last decommutated value"
    (Last Recorded Value), and 3.4.5.3, p. 3-18, where a
    ``DynamicValue`` looks the size up "in the named parameter value
    table".

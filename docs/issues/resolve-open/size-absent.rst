* - ``size-absent``
  - ``reject``
  - A size, count or index from a value with an ``IncludeCondition`` is
    refused as unsupported, as XTCE doesn't say what it is when the
    value is absent (`undefined 72`_).
* -
  - ``runtime-error``
  - Decoding and encoding fail with ``Missing`` when the value is
    absent.

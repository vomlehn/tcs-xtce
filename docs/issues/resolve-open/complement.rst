* - ``complement``
  - ``reject``
  - A MathOperation's ``~`` is refused as unsupported, as the schema
    calls it a bitwise not whose result "can only be 0 or 1"
    (`contradictory 30`_).
* -
  - ``bitwise``
  - ``~`` gives the 64-bit two's complement of its operand, truncated
    to an integer. It was the default before 1.0; ``tcsxtce-0`` takes
    it. Source: the schema, "Bitwise not operation".
* -
  - ``logical``
  - ``~`` gives 1 for 0 and 0 otherwise, as ``!`` does. Source: the
    schema, "The result of this can only be 0 or 1" (XTCE 1.3 schema, line
    5160).

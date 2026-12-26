* - ``modulo-sign``
  - ``reject``
  - A ``%`` whose operands may be of different signs is refused as
    unsupported, as the schema leaves the sign of its result open
    (`contradictory 30`_). Only a constant, the raw value of an
    ``unsigned``, ``BCD`` or ``packedBCD`` ``IntegerDataEncoding`` (the
    value calibrated, or a parameter's read with
    ``useCalibratedValue="false"`` when no algorithm gives it values),
    and what operators keep of their operands' signs are known before a
    packet is read.
* -
  - ``floored``
  - The result takes the sign of the divisor. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as a modulo
    is in mathematics.
* -
  - ``truncated``
  - The result takes the sign of the dividend, as C's ``fmod`` gives
    it. Source: tcs-xtce's own, as a remainder is in C.

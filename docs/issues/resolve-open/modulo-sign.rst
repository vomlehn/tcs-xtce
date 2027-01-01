* - ``modulo-sign``
  - ``reject``
  - A ``%`` whose operands may not both be at least zero is refused as
    unsupported, as the schema leaves the sign of its result open
    (`contradictory 30`_): of different signs, floored and truncated
    differ; both negative, Euclidean differs from them. Only a constant, the raw value of an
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
* -
  - ``euclidean``
  - The result is never below zero: the remainder of the Euclidean
    division whose quotient the operator ``div`` gives, so that
    ``-7 % -3`` is ``2``. Source: the schema's ``div``, "Euclidean
    division quotient" (XTCE 1.3 schema, ``MathOperatorsType``, line
    5182), paired with ``%``; Boute (1992) defines the pair.

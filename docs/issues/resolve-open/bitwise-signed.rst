* - ``bitwise-signed``
  - ``reject``
  - A bitwise operator (``<<``, ``>>``, ``&``, ``|``, ``xor`` or
    ``~``) with an operand that may be negative is refused as
    unsupported, as the schema says to use them only on unsigned
    operands (`undefined 47`_). Only a constant, the raw value of an
    ``unsigned``, ``BCD`` or ``packedBCD`` ``IntegerDataEncoding`` (the
    value calibrated, or a parameter's read with
    ``useCalibratedValue="false"`` when no algorithm gives it values),
    and what operators keep of their operands' signs are known before a
    packet is read.
* -
  - ``twos-complement``
  - The operands, truncated to integers, are taken as 64-bit two's
    complement integers. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: tcs-xtce's own.

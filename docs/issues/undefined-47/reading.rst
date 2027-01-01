47. .. _reading-undefined-47:

    **Undefined operations** (`undefined 47`_). The schema names
    conditions in which an operator is undefined, such as ``/`` by 0, and
    doesn't say what follows. Under ``--resolve-open
    undefined-arithmetic:runtime-error``, the default, a value one of
    whose operations is undefined fails with ``Undefined``
    (``XTCE_PK_UNDEFINED`` in C), naming the field and the operation and
    saying which operand is at fault: decoding a field whose calibrator
    has one fails, and a ``MathAlgorithm``'s output fails, written
    ``error(Undefined)`` (``Failed(Undefined)`` in Rust, ``error``
    ``XTCE_PK_UNDEFINED`` in C, the ``PacketError`` returned in Python).
    Under ``undefined-arithmetic:float-result``, tcs-xtce 0's reading,
    the operation gives what IEEE 754 arithmetic gives, an infinity for
    ``/`` by 0 and NaN for most of the rest, and the value carries on.
    Both readings are tcs-xtce's own, applied alike in the generated
    Rust, C and Python and in the run-time codec.

    An operation counts as undefined where the schema calls it so, or
    where IEEE 754 signals an invalid operation or a division by zero;
    an operand that is already NaN, such as a float raw value, isn't
    counted, and gives NaN under both readings. A result too large for a
    double, such as ``e^x`` of 1000 or ``x!`` of 171, is an overflow,
    not an undefined operation, and is an infinity under both. ``x1`` is
    the first operand, ``x2`` the second, as the schema names them:

    .. list-table::
       :header-rows: 1
       :widths: 12 30 29 29

       * - Operator
         - Undefined where
         - XTCE 1.3 schema
         - IEEE 754
       * - ``/``
         - ``x2`` is 0; or both are infinities
         - "if x2 is 0"
         - 0 by 0 and an infinity by an infinity are invalid; another
           number by 0 is a division by zero
       * - ``%``
         - ``x2`` is 0, or ``x1`` is an infinity
         - "if x2 is 0"
         - both invalid
       * - ``div``
         - ``x2`` is 0, or either is an infinity
         - not addressed
         - not an operation of IEEE 754's; tcs-xtce 0 gave NaN
       * - ``^``, ``y^x``
         - the base is below 0 and the power isn't a whole number; or the
           base is 0 and the power below 0
         - "if an imaginary number is the result"
         - the first is invalid, the second a division by zero
       * - ``ln``, ``log``
         - ``x`` is 0 or below
         - "if x is less than or equal to 0"
         - below 0 is invalid, 0 a division by zero
       * - ``1/x``
         - ``x`` is 0 or below
         - "if x is less than 0", though 1/x of a number below 0 is one;
           0 isn't named
         - 0 is a division by zero; below 0 is defined
       * - ``x!``
         - ``x`` is below 0 or not a whole number
         - "if x is less than 0"; a number that isn't whole is not
           addressed
         - not an operation of IEEE 754's; tcs-xtce 0 gave NaN
       * - ``atan2``
         - both are 0
         - "if x1 and x2 are 0"
         - defined: ±0 or ±π
       * - ``atanh``
         - ``x`` is -1, 1, or outside them
         - "if x is outside the range [-1.0,+1.0]"
         - outside is invalid, -1 and 1 divisions by zero
       * - ``acosh``
         - ``x`` is below 1
         - "if n is less than 1"
         - invalid
       * - ``acos``, ``asin``
         - ``x`` is below -1 or above 1
         - not addressed
         - invalid
       * - ``sin``, ``cos``, ``tan``
         - ``x`` is an infinity
         - not addressed
         - invalid
       * - ``+``, ``-``, ``*``
         - infinities of opposite signs added (or of one sign
           subtracted), or 0 times an infinity
         - not addressed
         - invalid
       * - ``<<``, ``>>``, ``&``, ``|``, ``xor``, ``~``
         - an operand a 64-bit integer can't hold, or a shift by a count
           below 0 or above 63
         - not addressed, beyond using them on unsigned operands only
           (``bitwise-signed``)
         - not operations of IEEE 754's; tcs-xtce 0 gave NaN

    No other operator is undefined for any operand that isn't NaN.

    Refusing the document isn't offered, so ``undefined-arithmetic`` has
    no ``reject``, an exception the user approved to the rule that the
    most restrictive reading is the default: nearly every operator is
    undefined for some operand, and only a value a packet holds relies on
    the point, which the default refuses when it comes. The reading of
    tcs-xtce 0 is ``undefined-arithmetic:float-result``, which
    ``undefined-arithmetic:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    The bitwise operators, ``<<``, ``>>``, ``&``, ``|``, ``xor`` and
    ``~``, are read two ways where an operand may be negative, which the
    schema says they are not to be used on ("Use bitwise operators only
    on unsigned operands", XTCE 1.3 schema, ``MathOperatorsType``, lines
    5133 and 5136). Under ``--resolve-open
    bitwise-signed:twos-complement``, tcs-xtce 0's reading, tcs-xtce's
    own, each operand, truncated to an integer, is taken as a 64-bit
    two's complement integer: ``-1 & 255`` is 255, and ``-8 >> 1`` is
    -4. A shift by a count below 0 or above 63, or an operand a 64-bit
    integer can't hold, gives NaN.

    By default tcs-xtce refuses as unsupported a bitwise operator an
    operand of which may be negative (``--resolve-open
    bitwise-signed:reject``). As for ``modulo-sign`` (see
    `reading-contradictory-30`_), it knows an operand is at least zero
    before any packet is read only for:

    * a constant at least zero;
    * the raw value a ``MathOperationCalibrator`` calibrates, named by a
      ``ParameterInstanceRefOperand`` with ``useCalibratedValue="false"``,
      where its ``IntegerDataEncoding`` is ``unsigned``, ``BCD`` or
      ``packedBCD``;
    * a ``ParameterInstanceRefOperand`` with
      ``useCalibratedValue="false"``, in a calibrator or a
      ``MathAlgorithm``, that names a whole parameter whose type's
      ``IntegerDataEncoding`` is ``unsigned``, ``BCD`` or ``packedBCD``,
      and which no algorithm lists as an output: decoding gives its raw
      value, which such an encoding can't make negative;
    * what operators such as ``abs``, ``&``, ``|``, ``xor`` and ``>>``
      keep of their operands' signs.

    Any other operand may be of either sign, so a bitwise operator on
    one is refused: a parameter's calibrated value (the default,
    ``useCalibratedValue="true"``), even where its encoding is unsigned,
    as a calibrator may make it negative; a raw value whose encoding is
    signed, a float or not an integer; a member or element of a
    parameter; and an algorithm's output, whose values the algorithm
    gives, not decoding. One in a
    ``ParameterToSet``'s ``Derivation``, which tcs-xtce reports and
    doesn't compute, isn't. The reading of tcs-xtce 0 is
    ``bitwise-signed:twos-complement``, which
    ``bitwise-signed:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

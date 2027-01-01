30. .. _reading-contradictory-30:

    **The math operators** (`contradictory 30`_). tcs-xtce: ``!`` and
    ``~`` take one operand, ``~`` is read as ``complement`` says, ``over``
    follows its notation, and ``div`` takes two operands (see Calibrators
    under `Supported XTCE`_). The operators' number of operands and
    ``over`` have each no reasonable reading but one, so they have no
    ``--resolve-open`` resolution: a logical or bitwise not has one
    operand and a quotient two, whatever the notation shows, as an
    operator of another number computes nothing those names say; and
    ``over``'s notation, ``(x1 x2 -- x1 x2 x1)``, is what an operator of
    that name does in stack languages such as Forth, while its words,
    "Duplicate top item on the stack", are ``dup``'s.

    The sign of ``%``'s result is read two ways. The schema calls it "the
    modulo" and says "Implementations should verify modulo versus
    remainder behavior" (XTCE 1.3 schema, ``MathOperatorsType``, lines
    5001 and 5002). Under ``--resolve-open modulo-sign:floored``, tcs-xtce
    0's reading, tcs-xtce's own, the result takes the sign of the
    divisor, as a modulo does in mathematics and Python: ``7 % -3`` is
    ``-2``. Under ``modulo-sign:truncated``, tcs-xtce's own too, it
    takes the sign of the dividend, as a remainder does in C (``fmod``)
    and Rust: ``7 % -3`` is ``1``. Under ``modulo-sign:euclidean`` it
    is never below zero, the remainder of a Euclidean division, as the
    same list of operators names ``div`` the "Euclidean division
    quotient" (line 5182) and ``%`` can be read as its pair: ``7 % -3``
    is ``1`` and ``-7 % -3`` is ``2``. The Euclidean quotient and
    remainder are defined by Raymond T. Boute, "The Euclidean definition
    of the functions div and mod", ACM Transactions on Programming
    Languages and Systems 14(2), 127-144, 1992,
    https://doi.org/10.1145/128861.128862. The three agree where neither
    operand is below zero, or the dividend is zero; floored and
    truncated also agree where both are below zero, where Euclidean
    differs: ``-7 % -3`` is ``-1`` under the two.

    By default tcs-xtce refuses as unsupported a ``%`` whose operands
    may not both be at least zero (``--resolve-open
    modulo-sign:reject``), as the three readings may differ there.
    It knows an operand's sign before any packet is read only for a
    constant, the raw value of an ``unsigned``, ``BCD`` or ``packedBCD``
    ``IntegerDataEncoding`` (the value calibrated, or a parameter's that
    a ``ParameterInstanceRefOperand`` with ``useCalibratedValue="false"``
    reads, unless an algorithm gives the parameter its values), and what
    operators such as ``abs`` keep of their operands' signs, as
    `reading-undefined-47`_ lists in full: a parameter's calibrated
    value, a signed or float raw value, and an algorithm's output may be
    of either sign, so a ``%`` of one is refused. A ``%`` in a ``ParameterToSet``'s ``Derivation``,
    which tcs-xtce reports and doesn't compute, isn't. The reading of
    tcs-xtce 0 is ``modulo-sign:floored``, which ``modulo-sign:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

    ``~`` is read two ways too. The schema calls it a "Bitwise not
    operation" and says "The result of this can only be 0 or 1" (XTCE
    1.3 schema, ``MathOperatorsType``, line 5244), though a bitwise
    complement is 0 or 1 only for -1 and -2. Under ``--resolve-open
    complement:bitwise``, tcs-xtce 0's reading, ``~`` gives the 64-bit
    two's complement of its operand truncated to an integer: ``~0`` is
    -1, ``~5`` is -6. Under ``complement:logical`` it gives 1 for 0 and
    0 otherwise, as ``!`` does. By default tcs-xtce refuses as
    unsupported every ``~`` in a calibrator or a ``MathAlgorithm``
    (``--resolve-open complement:reject``), as the readings differ on
    every operand but -1; one in a ``ParameterToSet``'s ``Derivation``,
    which tcs-xtce reports and doesn't compute, isn't. The reading of
    tcs-xtce 0 is ``complement:bitwise``, which ``complement:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

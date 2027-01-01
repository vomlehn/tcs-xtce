46. .. _reading-contradictory-46:

    **Integer constants in a comparison** (`contradictory 46`_). In an
    XTCE 1.3 document, tcs-xtce takes an integer in a comparison's
    ``value``, an argument's assignment and a parameter's, argument's or
    member's ``initialValue`` as an ``xs:integer`` in base 10 only, and
    refuses one written with a ``0x``, ``0o`` or ``0b`` prefix as
    invalid, giving its value in base 10 to write instead. An integer
    type's own ``initialValue`` is an ``xs:long`` in the XTCE 1.3 schema
    (lines 3605 and 3652), which the reader refuses a prefix in before
    this point is reached. A ``FixedIntegerValueType``, such as a
    container's ``idlePattern``, still takes ``HexadecimalType``
    (``0x1F``), ``OctalType`` (``0o17``) and ``BinaryType`` (``0b101``),
    as the XTCE 1.3 schema says (lines 4847 to 4851).

    Why no option in XTCE 1.3: its ``ComparisonType`` says "For integer
    types it is base 10 form" (XTCE 1.3 schema, line 4686), and its
    ``value`` that an integer is an ``xs:integer`` (line 4697), which has
    no prefix; the ``initialValue`` of a ``MemberType`` says the same
    (line 3680). XTCE 1.2's annotation, which allowed the prefixes (1.2
    schema, line 4412), was replaced, so XTCE 1.3 took them away on
    purpose (see
    `1213-048 <xtce-version-differences.html#v1213-048>`__). The Element
    Description recommends the prefixed forms (660.1-G-2, 3.4.3.2.6, p.
    3-8), but it describes XTCE 1.2 (1.1, p. 1-1), so it says nothing
    about XTCE 1.3. Earlier versions had an issue, ``integer-prefix``,
    whose reading ``prefixed``, tcs-xtce 0's, read the prefixes; it is
    gone, and naming it is refused as naming no issue.

    In an XTCE 1.2 document the point stays open: XTCE 1.2's
    ``ComparisonType`` allows the prefixes for a number ("Numerical
    values are assumed to be base 10 unless proceeded by 0x
    (hexadecimal), 0o (octal), or 0b (binary)", 1.2 schema, line 4412),
    while its ``value`` is an ``xs:integer`` (line 4423), which has none.
    It is read as the document is converted to XTCE 1.3, as tcs-xtce
    reads every XTCE 1.2 document. By default tcs-xtce refuses a
    comparison whose ``value`` has such a prefix and is compared with an
    integer or a float, as a calibrated value its parameter's type says
    or as a raw value its encoding does (``--resolve-open
    integer-prefix-12:reject``). Under ``integer-prefix-12:prefixed``,
    tcs-xtce 0's reading, which ``integer-prefix-12:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too, the value is read in the prefix's base
    and the converted document writes it in base 10. A prefixed
    ``value`` compared with a string, an enumeration's label or anything
    else that isn't a number is taken as it is written, as the prefix is
    then no part of the point; one compared with a parameter the
    conversion can't find is refused under both readings, as the
    conversion can't tell which it is. XTCE 1.2's
    ``ArgumentComparisonType``, "Identical to ComparisonType", gives its
    ``value`` as an ``xs:integer`` with no word of prefixes, so a prefix
    there is invalid in either version. An XTCE 1.2 member's and an
    integer argument type's ``initialValue``, which XTCE 1.2 lets take the
    prefixes with nothing to say otherwise, are written in base 10 by
    the conversion in every case (`1213-055 <xtce-version-differences.html#v1213-055>`__, `1213-067 <xtce-version-differences.html#v1213-067>`__).


46. .. _reading-contradictory-46:

    **Integer constants in a comparison** (`contradictory 46`_). tcs-xtce
    takes an integer as an ``xs:integer`` in base 10, as XTCE 1.3 says:
    "For integer types it is base 10 form" (XTCE 1.3 schema,
    ``ComparisonType``, line 4686). Under ``--resolve-open
    integer-prefix:prefixed``, tcs-xtce 0's reading, it also takes, as
    XTCE 1.1 and 1.2 did and the Element Description recommends
    (3.4.3.2.6), one of the forms of the schema's
    ``FixedIntegerValueType``: ``HexadecimalType`` (``0x1F``),
    ``OctalType`` (``0o17``) or ``BinaryType`` (``0b101``), with no sign
    (``-0x1F`` is refused), in a comparison's ``value``, an argument's
    assignment and a parameter's, argument's or member's
    ``initialValue`` alike (see Criteria under `Supported XTCE`_). An
    integer type's own ``initialValue`` is an ``xs:long`` in the XTCE 1.3
    schema (lines 3605 and 3652), so a prefix there is refused as
    invalid under every reading.

    By default tcs-xtce refuses as unsupported an integer written with a
    ``0x``, ``0o`` or ``0b`` prefix, in either case (``--resolve-open
    integer-prefix:reject``); the reading of tcs-xtce 0 is
    ``integer-prefix:prefixed``, which ``integer-prefix:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

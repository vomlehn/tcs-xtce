21. .. _reading-contradictory-21:

    ``idlePattern`` (`contradictory 21`_). Under ``--resolve-open
    idle-pattern:whole-container`` tcs-xtce follows the Element
    Description, under which the pattern is that of a whole container
    sent when there is no telemetry, which a packet codec never makes, so
    it ignores it, and unallocated bits are zero (`undefined 6`_).

    By default tcs-xtce refuses as unsupported (``--resolve-open
    idle-pattern:reject``) a packet that may have bits no entry occupies
    (gaps, padding to a ``SizeInBits``, or the bits that round it up to
    whole octets, as ``unused-bits`` counts them) where its container, or a
    container it is derived from, has an ``idlePattern`` other than 0, as
    the schema puts the pattern in those bits. The reading of tcs-xtce 0 is
    ``idle-pattern:whole-container``, which ``idle-pattern:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. An ``idlePattern`` that isn't an integer
    as XTCE writes one (``FixedIntegerValueType``: base 10, or hexadecimal
    after ``0x``, octal after ``0o`` or binary after ``0b``) is refused as
    invalid under either reading.

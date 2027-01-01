21. .. _reading-contradictory-21:

    ``idlePattern`` (`contradictory 21`_). tcs-xtce refuses as unsupported
    (``--resolve-open idle-pattern:reject``, its only resolution for now)
    a packet that may have bits no entry occupies (gaps, padding to a
    ``SizeInBits``, or the bits that round it up to whole octets, as
    ``unused-bits`` counts them) where its container, or a container it is
    derived from, has an ``idlePattern`` other than 0: the schema puts the
    pattern in those bits, and XTCE doesn't say how it is laid there. A
    container with no such bits has nowhere to put its pattern, and is
    read as any other. An ``idlePattern`` that isn't an integer as XTCE
    writes one (``FixedIntegerValueType``: base 10, or hexadecimal after
    ``0x``, octal after ``0o`` or binary after ``0b``) is refused as
    invalid.

    Why the old reading is gone: the schema says the pattern "is part of
    any unallocated space in the container" (XTCE 1.3 schema,
    ``SequenceContainerType``, line 666; 1.2, line 629), so leaving those
    bits zero contradicts it. Earlier versions offered the reading
    ``whole-container`` of ``idle-pattern``, tcs-xtce 0's, which took the
    pattern for that of a whole idle container, as the Element Description
    describes it, and left the bits zero; it is gone, and
    ``all:tcsxtce-0`` refuses such a packet too. The Element
    Description's example (4.3.4.4, p. 4-135), an idle packet with no
    entries of its own and no ``SizeInBits``, has no unallocated bits, so
    it doesn't bear on the point. Where the pattern starts in those bits,
    whether it repeats, and how it is cut stay open.

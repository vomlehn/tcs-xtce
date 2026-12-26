11. .. _reading-undefined-11:

    **BCD** (`undefined 11`_). By default tcs-xtce refuses every
    ``BCD`` and ``packedBCD`` encoding as unsupported, whole bytes too
    (``--resolve-open bcd-size:reject``): no document says how either
    lays out its digits, and 8 bits hold two packed digits, but one
    ``BCD`` digit. ``bcd-size:nibbles`` takes a size of 4\ *n* bits:
    ``packedBCD`` holds *n* digits, two to a byte, and ``BCD`` a digit in
    the low 4 bits of each byte, whose high 4 bits are zero, after a digit
    in its first 4 bits where the size isn't whole bytes. Both are
    unsigned, and decoding fails with ``InvalidValue`` for any other bits.
    tcs-xtce 0 read whole bytes as ``nibbles`` does and refused other
    sizes, which ``bcd-size:tcsxtce-0`` and ``all:tcsxtce-0`` still do. A
    size that isn't a multiple of 4 bits leaves bits that hold no digit,
    and is refused as unsupported under either (``--resolve-open
    bcd-bits:reject``, its only resolution, tcs-xtce's own, as no
    document gives such a size a layout). A reading would cost too
    much: the spare bits could come first or last, and be zero or
    anything, and each choice is a layout of its own in every language's
    codec, for a size no known document uses.

    The sizes ``BCD`` may have are settled: the specification and the
    schemas leave them open, and the Element Description gives them, "4+
    in 4 or 8 bit increments" (Table 4-7, p. 4-112). tcs-xtce follows it,
    as `Where the Element Description settles a point`_ says:
    ``bcd-size:nibbles`` takes only such sizes, and ``bcd-bits`` refuses
    any other. The digits' layout, filler and sign stay open.

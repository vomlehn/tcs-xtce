26. .. _reading-undefined-26:

    **A check value of another size than its field** (`undefined 26`_).
    By default tcs-xtce refuses a CRC's or checksum's field that is larger
    or smaller than its value as unsupported (``--resolve-open
    check-size:reject``). ``check-size:low-bits`` holds the value's low
    bits in the field: a smaller value with zeros above it, and a larger
    one cut to the field's size, as CRC tools hold a truncated CRC, and
    a decoded field is checked against those bits of the value computed.
    It is tcs-xtce's own reading. Decoding a field larger than its value
    needs the field's bits above the value to be zero, as encoding writes
    them (``zero-above`` behaviour): a field with any of them set fails
    with ``BadChecksum``, as one whose low bits differ from the value
    does. Checking the low bits alone, leaving those above free, isn't
    offered, as no document needs it: a protocol that packs other data
    above a check would give that data a field of its own. ``check-size:tcsxtce-0`` and
    ``all:tcsxtce-0`` give tcs-xtce 0's behaviour exactly: ``low-bits``
    for a smaller value, and a refusal, as unsupported, of a larger one,
    as tcs-xtce 0 refused it; ``check-size:low-bits`` takes it.

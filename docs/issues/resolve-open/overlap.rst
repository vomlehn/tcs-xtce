* - ``overlap``
  - ``reject``
  - A packet in which a location may place an entry back over bits already
    placed is rejected, worked out from positions that don't depend on the
    data, and assumed where they do. An entry located a fixed distance
    from the end of a packet whose size varies, itself of a fixed size,
    may, unless nothing is placed before it, as a short packet puts it
    over the entries before it. Where a value gives the distance or the
    entry's size, such as the count of copies of a repeated entry laid
    back a fixed distance from the end, ``overlap`` doesn't cover the
    place: decoding a packet that puts it over the entries before it
    fails with ``BadPosition`` under every reading, and the document
    isn't refused for it. The same
    holds for an entry located from the next entry whose start a value
    gives, through the distance or its size; the entry after it, which
    starts no earlier than it ends, isn't refused for lying over it.
* -
  - ``overwrite``
  - An entry placed back over bits already placed overwrites them when
    encoding, and reads them again when decoding (`undefined 8`_). It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``runtime-error``
  - Placing an entry before the end of the one before it fails with
    ``BadPosition``.

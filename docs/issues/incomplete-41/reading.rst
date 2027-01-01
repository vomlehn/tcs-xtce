41. .. _reading-incomplete-41:

    **A matched container's own size in a union of containers**
    (`incomplete 41`_). Of the derived containers laid over one another
    (`reading-contradictory-22`_), each one whose criteria hold has as its
    extent its own ``SizeInBits``, where its ``BinaryEncoding`` gives one,
    fixed or from a value, measured from the start of the included
    container, where its inherited entries are, as any container's size
    is; a match without a size reaches as far as its entries do. The
    union ends at the furthest extent of those that match, and the
    entries after it follow. A match's padding, the bits from the end of
    its entries to its size, is padding only where no other match's
    entries lie: encoding doesn't refuse it with ``BadOverlay`` where
    another match's fields are, and decoding treats as padding, governed
    by ``unused-bits``, only the bits after every match's entries.

    Why no option where the size always holds the container's entries:
    the schema says a container's ``SizeInBits`` is the "Number of bits
    this container occupies on the stream" (XTCE 1.3 schema,
    ``ContainerBinaryDataEncodingType``'s ``SizeInBits``, line 3904),
    with no exception for a container laid over others, and the Element
    Description says a container's ``BinaryEncoding`` sizes it (660.1-G-2,
    5.4.3, p. 5-15). The Element Description conflicts with it: it sizes
    the block the containers laid over one another take as one "large
    enough to hold the largest EntryList among them" (5.5, p. 5-15).
    tcs-xtce follows the schema: the XTCE 1.3 specification makes the
    schema its normative part (clause 2, p. 1, and 6.3, p. 16), and
    660.1-G-2 is an Informational Report.

    Where the container's entries may run past its size, as where the
    size comes from a value, XTCE doesn't say how far the union reaches
    when they do, and the point stays open: by default,
    ``--resolve-open union-size:reject``, the container that includes
    the abstract one is refused as unsupported when the mission is read
    (the user's decisions Q214 D4, 2026-12-22, and Q-union-1,
    2026-12-30). Under ``union-size:declared-size`` the size is the
    match's extent there too, and a size smaller than its container's
    entries is read as ``--resolve-open size-overrun`` says
    (`reading-incomplete-36`_), failing with ``BadSize`` under
    ``runtime-error``.

    A ``SizeInBits`` on both a derived container and the abstract one,
    or on a container it derives from, and a derived container's
    ``ErrorDetectCorrect`` checks or transform algorithms, are still
    refused as unsupported whatever ``union-size`` says (see `Not
    implemented`_).

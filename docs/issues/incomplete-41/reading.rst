41. .. _reading-incomplete-41:

    **A matched container's own size in a union of containers**
    (`incomplete 41`_). Under ``--resolve-open dynamic-match:overlay``
    (`reading-contradictory-22`_), a derived container whose criteria
    hold and whose ``BinaryEncoding`` gives a ``SizeInBits`` is read as
    ``--resolve-open union-size`` says (the user's decisions Q214 D4,
    2026-12-22, and Q-union-1, 2026-12-30). By default, ``union-size:reject``, the
    container that includes the abstract one is refused as unsupported
    when the mission is read. Under ``dynamic-match:first`` the point
    isn't reached: the one derived container taken is included with
    its own size, as any container is.

    Under ``union-size:declared-size``, each match's extent is its own
    size, fixed or from a value, measured from the start of the
    included container, where its inherited entries are, as under
    ``dynamic-match:first``; a match without a size reaches as far as
    its entries do. The union ends at the furthest extent of those that
    match, and the entries after it follow. A size smaller than its
    container's entries is read as ``--resolve-open size-overrun`` says
    (`reading-incomplete-36`_), failing with ``BadSize`` under
    ``runtime-error``. A match's padding, the bits from the end of its
    entries to its size, is padding only where no other match's entries
    lie: encoding doesn't refuse it with ``BadOverlay`` where another
    match's fields are, and decoding treats as padding, governed by
    ``unused-bits``, only the bits after every match's entries.

    A ``SizeInBits`` on both a derived container and the abstract one,
    or on a container it derives from, and a derived container's
    ``ErrorDetectCorrect`` checks or transform algorithms, are still
    refused as unsupported under either reading (see `Not
    implemented`_).

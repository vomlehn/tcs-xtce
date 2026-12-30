36. .. _reading-incomplete-36:

    **Entries that run past a container's** ``SizeInBits``
    (`incomplete 36`_). Entries that take fewer bits than the size are
    padded up to it, under every reading (`reading-ambiguous-9`_), and
    ``unused-bits`` says whether decoding looks at the padding. Entries
    that may take more are read as ``--resolve-open size-overrun`` says
    (the user's decision Q-178-1, 2026-12-30). By default,
    ``size-overrun:reject``, a container is refused as unsupported when
    the mission is read wherever its entries may reach further than its
    size: further than a fixed size, or than the least size a
    ``DynamicValue`` can give, by the range of the value it uses.

    Under ``size-overrun:runtime-error``, which tcs-xtce 0 took, so
    that ``size-overrun:tcsxtce-0`` and ``all:tcsxtce-0`` give it,
    decoding and encoding fail with ``BadSize`` in a packet whose
    entries do run past the size. Under ``size-overrun:entries-win``,
    the size is only the least the container takes: one whose entries
    take more ends where they do, with no padding, and one whose entries
    take fewer is padded up to the size.

    Encoding follows decoding under each reading. A check, such as an
    ``ErrorDetectCorrect``, that is placed from the container's end
    follows that end, and each sized container a packet includes or
    repeats is judged by its own size and entries. Two cases are refused
    under more than one reading. Entries that take more than a fixed
    size in every packet are refused under ``reject`` and
    ``runtime-error``, as every packet would fail: only
    ``entries-win`` reads them. Under ``entries-win``, a container whose
    entries may take more than its size and that has an entry located
    from its end (``referenceLocation="containerEnd"``) is refused, as
    the entries would move the end that locates it: ``runtime-error``
    reads it, the end then being the size.

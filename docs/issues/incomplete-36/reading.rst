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
    entries do run past the size.

    Encoding follows decoding under each reading. A check, such as an
    ``ErrorDetectCorrect``, that is placed from the container's end
    follows that end, and each sized container a packet includes or
    repeats is judged by its own size and entries. Entries that take
    more than a fixed size in every packet are refused under both
    readings, as every packet would fail: no reading reads them.

    Why there is no reading in which the size is only the least the
    container takes, the container ending where longer entries end (the
    user's decision Q-dp-1, 2026-12-31, which took away the reading
    ``entries-win`` that Q-178-1 had offered): the XTCE 1.3 schema makes
    ``SizeInBits`` the "Number of bits this container occupies on the
    stream" (``ContainerBinaryDataEncodingType``, line 3904; in 1.2,
    ``BinaryDataEncodingType``'s ``SizeInBits``, line 3704, "Number of
    bits this value occupies"), there to fix the container's length. A
    container that took more bits than that would contradict it. The
    schema's remark that in most cases "the entry list would define the
    size" speaks of containers without a ``SizeInBits``.

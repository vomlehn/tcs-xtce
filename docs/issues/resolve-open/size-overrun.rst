* - ``size-overrun``
  - ``reject``
  - A container whose entries may take more bits than its
    ``BinaryEncoding``/``SizeInBits``, or than the least a
    ``DynamicValue`` size can give, is refused as unsupported, as XTCE
    says only that the two should match (`incomplete 36`_). Entries
    that take fewer bits are padded under every reading.
* -
  - ``runtime-error``
  - Decoding and encoding fail with ``BadSize`` in a packet whose
    entries run past the size; entries that run past a fixed size in
    every packet are refused. It was the default before 1.0;
    ``tcsxtce-0`` takes it.
* -
  - ``entries-win``
  - The size is the least the container takes: entries that run past
    it end the container where they end. A container that has an entry
    located from its end and whose entries may run past its size is
    refused.

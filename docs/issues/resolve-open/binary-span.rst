* - ``binary-span``
  - ``reject``
  - Binary data of a fixed size that isn't whole bytes is refused as
    unsupported where anything but criteria follows it in its packet,
    the packet's last entry is placed from its end, it is in
    transformed data, or a container's ``SizeInBits`` covers it, as
    XTCE doesn't say whether it occupies the rest of its last byte
    (`incomplete 6`_). Data that ends its packet is taken.
* -
  - ``exact-bits``
  - It occupies its ``SizeInBits`` exactly, and the next entry follows
    at once. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the schema's ``SizeInBits``, "Number of bits this value
    occupies on the stream" (XTCE 1.3 schema, line 3839), and
    ``LocationInContainerInBitsType``.
* -
  - ``whole-bytes``
  - It occupies its ``SizeInBits`` rounded up to whole bytes, its own
    bits first, then padding: zeros when encoding, unused bits when
    decoding, which ``unused-bits`` governs. Source: tcs-xtce's own.

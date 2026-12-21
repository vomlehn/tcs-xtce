* - ``bit-order-scope``
  - ``reject``
  - A ``leastSignificantBitFirst`` value of more than a byte that is
    whole bytes, whose bytes aren't least significant first, a
    string's size tag of that kind included, is refused as
    unsupported (`ambiguous 2`_).
* -
  - ``per-byte``
  - Its bits are reversed within each byte, the bytes in the order
    ``byteOrder`` gives, as the Element Description's example shows.
    It was the default before 1.0; ``tcsxtce-0`` takes it. Source: the
    Element Description, 4.3.2.2.5.4, p. 4-26, "Within each byte in
    this construction, the bits are ordered from low-bit first to
    high-bit".
* -
  - ``whole-value``
  - The whole value's bits are reversed: its least significant bit is
    sent first, as one string, whatever ``byteOrder`` says, as
    ``partial-bit-order:whole-value`` does for a value that isn't whole
    bytes. Source: the Element Description, 4.3.2.2.5.4, p. 4-26, "The
    bit ordering applies to the entire construction".

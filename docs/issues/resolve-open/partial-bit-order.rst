* - ``partial-bit-order``
  - ``reject``
  - A ``leastSignificantBitFirst`` value of more than a byte that isn't
    whole bytes, or a string's size tag of that kind, is refused as
    unsupported, as XTCE doesn't say how it is laid out (`undefined
    3`_).
* -
  - ``whole-value``
  - The value's bits are sent least significant first, as one string,
    whatever ``byteOrder`` says.
* -
  - ``octet-groups``
  - The field is split into groups of 8 bits from its start, the last
    shorter, each sent least significant bit first; under
    ``mostSignificantByteFirst`` the first group is the most
    significant, and under ``leastSignificantByteFirst`` the least,
    which lays a value out as ``whole-value`` does.

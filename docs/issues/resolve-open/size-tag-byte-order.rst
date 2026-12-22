* - ``size-tag-byte-order``
  - ``reject``
  - A string with ``byteOrder`` ``leastSignificantByteFirst`` whose
    size tag is more than a byte is refused as unsupported
    (`undefined 4`_).
* -
  - ``most-significant-first``
  - The size tag is laid out most significant byte first, whatever
    ``byteOrder`` says. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: tcs-xtce's own.
* -
  - ``as-declared``
  - The size tag is laid out as ``byteOrder`` says, as an unsigned
    integer of the string encoding's ``bitOrder`` and ``byteOrder``;
    one not whole bytes, most significant bit first, is refused as
    unsupported. Source: the schema's ``DataEncodingType``, whose
    ``byteOrder`` "Describes the endianness of the encoded value".

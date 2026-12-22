* - ``checksum-sum``
  - ``reject``
  - A ``Checksum`` named ``sum8``, ``sum16``, ``sum24`` or ``sum32``
    is refused as unsupported, as XTCE doesn't say what it adds
    (`incomplete 24`_).
* -
  - ``octets``
  - The octets, keeping the sum's bits. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: Jacksum's Sum8 to Sum32.
* -
  - ``ones-complement``
  - ``sum16`` only: the complement of the ones' complement sum of
    16-bit words, an odd octet padded. Source: RFC 1071.

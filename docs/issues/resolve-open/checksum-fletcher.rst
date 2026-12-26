* - ``checksum-fletcher``
  - ``reject``
  - A ``Checksum`` named ``fletcher16`` or ``fletcher32`` is refused as
    unsupported, as XTCE doesn't say which form of Fletcher's checksum
    it is (`incomplete 25`_); ``fletcher4`` and ``fletcher8`` are
    refused under every resolution.
* -
  - ``a-first``
  - Ones' complement sums, A first, 16-bit words most significant
    octet first. Source: RFC 1146, Appendices I and II.
* -
  - ``b-first``
  - Sums modulo 255 or 65535, B first, 16-bit words most significant
    octet first. It was the default before 1.0; ``tcsxtce-0`` takes
    it. Source: the published Fletcher-16 values; the ``fletcher``
    crate; Jacksum.
* -
  - ``b-first-little-endian``
  - As ``b-first``, with 16-bit words least significant octet first.
    Source: the ``fletcher`` crate's Fletcher-32 values.

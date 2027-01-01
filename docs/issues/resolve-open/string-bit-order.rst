* - ``string-bit-order``
  - ``reject``
  - A string encoding with a size tag whose ``bitOrder`` is
    ``leastSignificantBitFirst`` is refused as unsupported, as XTCE
    doesn't say whether the string's ``bitOrder`` lays out its size tag
    (`undefined 4`_). The string's own bytes are each least significant
    bit first, with no option.
* -
  - ``per-byte``
  - The size tag is an integer in the string's bit order, its bytes
    laid out as ``size-tag-byte-order`` says, each byte's bits reversed,
    or, not whole bytes, as ``partial-bit-order`` says. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own,
    applying the Element Description's ``bitOrder`` (4.3.2.2.5.4, p.
    4-26, "present in every DataEncoding") to the tag as to the string.

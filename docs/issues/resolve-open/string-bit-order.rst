* - ``string-bit-order``
  - ``reject``
  - A string or binary encoding whose ``bitOrder`` is
    ``leastSignificantBitFirst`` is refused as unsupported, as XTCE
    describes ``bitOrder`` only for numbers (`undefined 4`_).
* -
  - ``per-byte``
  - Each byte is least significant bit first, and a string's size tag
    is an integer in that bit order, laid out as ``bit-order-scope`` or
    ``partial-bit-order`` says. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own, applying the
    Element Description's ``bitOrder`` (4.3.2.2.5.2, p. 4-24) to each
    byte as a number.

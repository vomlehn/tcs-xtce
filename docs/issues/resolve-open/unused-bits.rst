* - ``unused-bits``
  - ``reject``
  - A packet that may have bits no entry occupies is rejected: padding to a
    size, a gap a location may leave, space left after a string within
    the size another value gives it, and bits after the last entry in its
    byte. Where that depends on the data, it is assumed.
* -
  - ``unchecked``
  - Decoding doesn't look at bits that no entry occupies (`undefined 6`_),
    the bits that end a container on an octet boundary too (`undefined
    7`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``must-be-zero``
  - Decoding fails with ``Unused`` unless padding, gaps that locations
    leave, space left after a string within the size another value gives
    it and the bits after the last entry in its byte are zero, as
    CCSDS's spare bits are. Data a transform algorithm makes is not
    checked.

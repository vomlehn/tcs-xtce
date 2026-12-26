* - ``v12-crc-offset``
  - ``reject``
  - An XTCE 1.2 ``CRC`` with no ``bitsFromReference`` is refused as
    unsupported, as XTCE 1.2 gives it no default (`undefined 164`_).
* -
  - ``zero-offset``
  - It starts at its reference point itself: ``bitsFromReference`` 0, XTCE
    1.3's default.

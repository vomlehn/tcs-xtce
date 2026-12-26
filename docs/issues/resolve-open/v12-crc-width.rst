* - ``v12-crc-width``
  - ``reject``
  - An XTCE 1.2 ``CRC`` with no ``width`` is refused as unsupported, as
    XTCE 1.2 gives no rule for it (`undefined 164`_).
* -
  - ``from-polynomial``
  - Its width is 8 bits for each byte the ``Polynomial``'s hexadecimal
    digits fill. This is wrong for a CRC whose width isn't a multiple of 8,
    such as CRC-5 or CRC-15; give such a CRC its width instead.

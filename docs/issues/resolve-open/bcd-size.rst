* - ``bcd-size``
  - ``reject``
  - Every BCD and packed BCD encoding is refused as unsupported, whole
    bytes too, as no document lays out either (`undefined 11`_).
* -
  - ``nibbles``
  - A size of 4\ *n* bits: packed BCD holds *n* digits, two to a
    byte, and BCD a digit in the low 4 bits of each byte, after a digit
    in its first 4 bits, the most significant, where the size isn't
    whole bytes. A size that isn't a
    multiple of 4 is still refused (``bcd-bits``).

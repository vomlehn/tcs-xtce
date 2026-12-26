164. .. _reading-undefined-164:

     **An XTCE 1.2 CRC's start and width** (`undefined 164`_). By default
     tcs-xtce refuses as unsupported an XTCE 1.2 ``CRC`` with no
     ``bitsFromReference`` (``--resolve-open v12-crc-offset:reject``; see
     `Reading XTCE 1.2`_); ``v12-crc-offset:zero-offset`` starts it at its
     reference point itself, XTCE 1.3's default of 0. An XTCE 1.2 ``CRC``
     with no ``width`` is refused too (``v12-crc-width:reject``);
     ``v12-crc-width:from-polynomial`` gives it 8 bits for each byte its
     ``Polynomial``'s hexadecimal digits fill, which is wrong for a CRC
     whose width isn't a multiple of 8, such as CRC-5 or CRC-15.

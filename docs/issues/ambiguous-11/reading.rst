11. .. _reading-ambiguous-11:

    **What** ``reflectData`` **reflects** (`ambiguous 11`_). tcs-xtce
    takes it as the usual model of CRCs does, reflecting the bits of each
    byte.

    Why no option: reading ``reflectData`` as a byte order of the CRC's input
    would need a word size to order the bytes within, and XTCE never gives one,
    so reflecting the bits of each byte is the only reading that can be
    computed. ``reflectRemainder`` is a separate point, with its own option.

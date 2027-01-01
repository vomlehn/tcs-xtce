109. .. _reading-ambiguous-109:

     **What** ``reflectRemainder`` **does to a CRC's remainder**
     (`ambiguous 109`_). By default tcs-xtce refuses a CRC of 2 bits or
     more with ``reflectRemainder="true"`` as unsupported
     (``--resolve-open remainder-reflect:reject``); on a 1-bit CRC every
     reading leaves the remainder as it is. ``remainder-reflect:bit-reflect``
     reverses the remainder's bits before the final XOR, as the usual model
     of CRCs does and as tcs-xtce always has; ``tcsxtce-0`` and
     ``all:tcsxtce-0`` give it too. ``remainder-reflect:byte-swap`` puts
     the remainder's bytes in the other order before the final XOR, where
     ``bit-reflect`` reverses its bits, and leaves a one-byte remainder as
     it is; it refuses a CRC that isn't a whole number of bytes, such as a
     12-bit one, as unsupported, with no other reading, as such a remainder
     has no bytes to swap. The final XOR is applied to the swapped
     remainder. ``--resolve-open crc-direction`` (`undefined 51`_) says
     only how the data is taken in, and this only what is done to the
     remainder, so each of its readings goes with each of these.

     In a document written in XTCE 1.2, which tcs-xtce converts to XTCE
     1.3 to read (see `Reading XTCE 1.2`_), ``reflectRemainder="true"``
     reverses the remainder's bits, whatever ``--resolve-open
     remainder-reflect`` says. Why no option there: XTCE 1.2's
     ``reflectRemainder`` has no annotation of its own (XTCE 1.2 schema,
     line 3748), and the only text that gives it a meaning is
     ``CRCType``'s annotation, which reverses the bit order of "the
     result" (lines 3737 and 3738). The attribute's annotation that calls
     it an endianness is new in XTCE 1.3, and so the point stays open for
     1.3 documents alone.

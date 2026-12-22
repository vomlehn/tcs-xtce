115. .. _reading-ambiguous-115:

     **Which Unix** ``sum`` ``unix_sum`` **is** (`ambiguous 115`_). By
     default tcs-xtce refuses a ``Checksum`` named ``unix_sum`` as
     unsupported (``--resolve-open checksum-unix-sum:reject``), as the
     two readings give different values. ``checksum-unix-sum:bsd`` is BSD
     ``sum``'s: before each octet is added, the 16-bit checksum is
     rotated right by one bit, as tcs-xtce 0 read it, which
     ``checksum-unix-sum:tcsxtce-0`` and ``all:tcsxtce-0`` give.
     ``checksum-unix-sum:sysv`` is System V ``sum``'s: the octets are
     added in 32 bits, and the total folded to 16 bits twice, its upper
     half added to its lower. Over the ASCII digits ``123456789`` they
     give 53615 and 477, as GNU ``sum -r`` and ``sum -s`` print. Minix's
     ``sum`` computes BSD's value, and is no third reading.

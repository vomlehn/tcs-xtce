24. .. _reading-incomplete-24:

    **What** ``sum8`` **to** ``sum32`` **add** (`incomplete 24`_). By
    default tcs-xtce refuses a ``Checksum`` named ``sum8``, ``sum16``,
    ``sum24`` or ``sum32`` as unsupported (``--resolve-open
    checksum-sum:reject``), as the readings give different values.
    ``checksum-sum:octets`` adds the octets, keeping the sum's low bits,
    as Jacksum's Sum8 to Sum32 compute them, and as tcs-xtce 0 did,
    which ``checksum-sum:tcsxtce-0`` and ``all:tcsxtce-0`` give; over
    the ASCII digits ``123456789`` it gives ``dd`` as ``sum8``.
    ``checksum-sum:ones-complement`` reads ``sum16`` as RFC 1071's
    Internet checksum: the ones' complement of the ones' complement sum
    of 16-bit words, each most significant octet first, each carry out
    of the top bit added back at the bottom, an odd octet padded with a
    zero octet; RFC 1071's example's checksum is ``220d``. RFC 1071
    defines 16-bit words only, so under ``ones-complement`` ``sum8``,
    ``sum24`` and ``sum32`` are refused, naming ``octets``. Nothing
    tcs-xtce knows of defines a plain sum of words, which is not
    offered.

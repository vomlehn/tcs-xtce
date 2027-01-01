51. .. _reading-undefined-51:

    **The CRC's** ``direction`` (`undefined 51`_). tcs-xtce:
    ``direction="leastSignificantBitFirst"`` reflects the data too, so
    with ``reflectData`` the two together cancel (see Error detection
    under `Supported XTCE`_, and `ambiguous 11`_); ``--resolve-open
    crc-direction`` chooses otherwise. Under ``direction-wins`` only a
    ``direction`` written in the document decides; the schema's default,
    ``mostSignificantBitFirst``, doesn't count as given, so a CRC with
    ``reflectData="true"`` and no ``direction`` reflects its data, as it
    does under every reading, and ``reject`` takes it. Counting the
    default isn't offered: ``reflectData`` would then never matter under
    ``direction-wins``, and a reading under which an attribute the schema
    gives can never matter isn't a reasonable one.

    Under ``crc-direction:reflect-both``
    ``direction="leastSignificantBitFirst"`` is read as CRC practice reads
    a calculation's direction: the register shifts right, taking each
    byte least significant bit first, which gives the same CRC as
    reflecting the bits of each data byte and of the remainder in the
    usual, most significant bit first, calculation (Ross N. Williams, "A
    Painless Guide to CRC Error Detection Algorithms", version 3, 1993,
    sections 11 and 15, the parameters RefIn and RefOut;
    http://www.ross.net/crc/download/crc_v3.txt). So it reflects the
    data and the remainder, as a CRC with reflected input and output,
    such as the CRC-32 of Ethernet, does. The XTCE 1.3 schema says only
    "The direction to perform the CRC calculation" (``CRCType``'s
    ``direction``, line 3957), and its ``CRCType`` annotation (line
    3921) says ``reflectData`` and ``reflectRemainder`` "may also be
    specified", without saying how they go with a direction; so under
    ``reflect-both`` a ``leastSignificantBitFirst`` direction with
    ``reflectData`` or ``reflectRemainder`` true is refused as
    unsupported. Because this reading reflects the remainder, a
    ``leastSignificantBitFirst`` direction alone, on a CRC of 2 bits or
    more, is a place where the readings differ, and
    ``crc-direction:reject`` refuses it too.

    Under ``data-reflect:little-endian`` ``reflectData`` reflects no bits,
    and ``data-reflect-direction`` says how a ``direction`` goes with the
    data's byte order instead (see `reading-incomplete-23`_).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open crc-direction:reject``); the reading above is
    ``crc-direction:cancel``, which ``crc-direction:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

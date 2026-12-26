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

    Under ``data-reflect:little-endian`` ``reflectData`` reflects no bits,
    and ``data-reflect-direction`` says how a ``direction`` goes with the
    data's byte order instead (see `reading-incomplete-23`_).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open crc-direction:reject``); the reading above is
    ``crc-direction:cancel``, which ``crc-direction:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

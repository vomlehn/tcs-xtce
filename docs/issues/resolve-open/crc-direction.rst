* - ``crc-direction``
  - ``reject``
  - A CRC with both a ``direction`` and ``reflectData="true"`` is rejected,
    and so is one of 2 bits or more with
    ``direction="leastSignificantBitFirst"``, which ``reflect-both``
    reads as reflecting the remainder too; with ``reflectData`` alone, or
    ``mostSignificantBitFirst`` alone, the readings agree.
* -
  - ``cancel``
  - A CRC's ``direction="leastSignificantBitFirst"`` reflects the data too,
    so with ``reflectData`` the two cancel (`undefined 51`_). It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``reflect-once``
  - The two are two ways to say the same thing: either reflects the
    data, and both together reflect it once.
* -
  - ``direction-wins``
  - A ``direction`` written in the document decides alone whether the
    data is reflected, and ``reflectData`` is used only without one;
    the schema's default ``direction`` doesn't count as written.
* -
  - ``reflect-both``
  - ``direction="leastSignificantBitFirst"`` is the usual reflected CRC,
    computed least significant bit first: it reflects the bits of each
    byte of the data and the bits of the remainder, as a CRC with
    reflected input and output does in Williams' model (1993). With
    ``reflectData`` or ``reflectRemainder`` also true it is refused, as
    the reading doesn't say whether they reflect again. Source: the
    schema's words, "The direction to perform the CRC calculation"
    (XTCE 1.3 schema, ``CRCType/@direction``, line 3957), read as CRC
    practice uses direction.

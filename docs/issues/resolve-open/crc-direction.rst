* - ``crc-direction``
  - ``reject``
  - A CRC with both a ``direction`` and ``reflectData="true"`` is rejected;
    with only one of them, the readings agree.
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

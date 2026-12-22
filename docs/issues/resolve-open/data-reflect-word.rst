* - ``data-reflect-word``
  - ``reject``
  - Under ``data-reflect:little-endian``, a CRC with
    ``reflectData="true"`` is refused as unsupported, as XTCE never says
    the size of the words whose bytes are put in order (`incomplete
    23`_).
* -
  - ``crc-width``
  - Each word has the CRC's ``width``; a CRC whose width isn't whole
    bytes is refused, its words having no byte order.
* -
  - ``whole-data``
  - All the bits the CRC covers are one word, rounded up to whole
    bytes.

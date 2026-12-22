* - ``data-reflect-word``
  - ``reject``
  - Under ``data-reflect:little-endian``, a CRC with
    ``reflectData="true"`` is refused as unsupported, as XTCE never says
    the size of the words whose bytes are put in order (`incomplete
    23`_).
* -
  - ``crc-width``
  - Each word has the CRC's ``width``. A CRC whose width isn't whole
    bytes is refused as unsupported, with no reading of its own, as a
    word of such a width has no bytes to put in order; ``whole-data``
    still reads it.
* -
  - ``whole-data``
  - All the bits the CRC covers are one word, rounded up to whole
    bytes.

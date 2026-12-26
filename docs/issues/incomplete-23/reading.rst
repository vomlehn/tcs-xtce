23. .. _reading-incomplete-23:

    **The words of little-endian CRC data** (`incomplete 23`_). Under
    ``--resolve-open data-reflect:little-endian`` (see
    `reading-ambiguous-11`_), a CRC with ``reflectData="true"`` cuts the
    bits it covers into words from their start and gives the CRC each
    word's bytes last byte first; the bits of each byte stay in the
    order they come. Three settings, which apply only under that
    reading, say what XTCE leaves open; each refuses by default, and
    each refuses only a CRC its readings would compute differently:

    * ``data-reflect-word``, the size of the words: by default a CRC
      with ``reflectData="true"`` is refused as unsupported
      (``data-reflect-word:reject``). Under ``crc-width`` each word has
      the CRC's ``width``. A CRC whose width isn't whole bytes, such as
      a 12-bit one, is refused as unsupported under ``crc-width``, with
      no reading of its own: putting a word's bytes in order needs the
      word to be whole bytes, and a word of such a width has none to
      order. Such a CRC can still be read under ``whole-data``, which
      the refusal names, as ``remainder-reflect:byte-swap`` refuses a
      remainder that isn't whole bytes (`reading-ambiguous-109`_).
      Under ``whole-data`` all the bits covered are one word, rounded
      up to whole bytes.
    * ``data-reflect-tail``, bits at the end that don't fill a word, as
      when 3 bytes are cut into 16-bit words, when the data is shorter
      than a word, or when it isn't whole bytes under ``whole-data``: by
      default they are refused (``data-reflect-tail:reject``). Where the
      bits covered are the same in every packet, and always leave bits
      over, the CRC is refused when the document is read; where they
      may vary, or tcs-xtce can't tell that they don't (a check that
      leaves out its field under ``check-span:exclude-field``, a field
      split into segments, data that is transformed), a packet that
      leaves bits over is refused when it is decoded or encoded, with
      the error ``PartWord`` (``XTCE_PK_PART_WORD`` in C), which names
      the CRC's field, the bits covered and the bits in a word, before
      its CRC is compared. Under ``pad-front`` zero bits are put before the bits
      left over to fill a word, whose bytes are then put in order, as a
      binary value shorter than its bytes is right-aligned
      (`reading-undefined-5`_); under ``pad-back`` the zero bits are
      put after them; the padding is given to the CRC with the data.
      Under ``leave`` the bits left over are given to the CRC after the
      words, in the order they come.
    * ``data-reflect-direction``, a CRC that also has a ``direction``:
      by default it is refused (``data-reflect-direction:reject``).
      Under ``independent`` the bytes are put in order first, and the
      direction is then taken as written: under
      ``leastSignificantBitFirst`` the bits of each byte so ordered,
      the padding's too, are given to the CRC least significant first.
      ``crc-direction`` (`reading-undefined-51`_) combines two
      reflections of bits, and doesn't apply under
      ``data-reflect:little-endian``.

    The three are settings of their own, rather than readings of
    ``data-reflect`` such as ``little-endian-crc-width``, so that
    ``data-reflect`` keeps one reading for each meaning XTCE 1.3 gives
    ``reflectData``, and each point is refused only by a document that
    meets it: a CRC with no ``direction`` never needs
    ``data-reflect-direction``, nor one whose data is always whole words
    ``data-reflect-tail``. ``direction`` has a setting of its own rather
    than another reading of ``crc-direction`` so that none of
    ``crc-direction``'s readings, which a document may already be read
    with, is taken to say how a direction goes with a byte order.
    tcs-xtce 0 had no little-endian reading, so ``tcsxtce-0`` gives each
    setting's ``reject``. The readings are tcs-xtce's own, applied alike
    in the generated Rust, C and Python and in the run-time codec.

    .. _incomplete 23: xtce-issues.html#incomplete-23

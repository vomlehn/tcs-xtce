* - ``data-reflect-tail``
  - ``reject``
  - Under ``data-reflect:little-endian``, data that leaves bits that
    don't fill a word is refused (`incomplete 23`_): as unsupported when
    the document is read, where the bits covered are the same in every
    packet; otherwise a packet that leaves bits over fails to decode or
    encode with ``PartWord``.
* -
  - ``pad-front``
  - Zero bits are put before the bits left over to fill a word, whose
    bytes are then put in order, as a binary value is right-aligned.
* -
  - ``pad-back``
  - Zero bits are put after the bits left over to fill a word, whose
    bytes are then put in order.
* -
  - ``leave``
  - The bits left over are given to the CRC after the words, in the
    order they come.

* - ``utf-byte-order``
  - ``reject``
  - A ``UTF-16`` or ``UTF-32`` string with a ``leastSignificantByteFirst``
    ``byteOrder`` is rejected; big endian, both write it alike.
* -
  - ``follow-byte-order``
  - ``UTF-16`` and ``UTF-32`` are written in ``byteOrder``'s order, after a
    byte order mark that says so (`contradictory 1`_). It was the default
    before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``always-big-endian``
  - They are written big endian after the mark, whatever ``byteOrder``
    says, as Java, and so Yamcs, writes ``UTF-16``. Either way they are
    read in the order the mark gives.

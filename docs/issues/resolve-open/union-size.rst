* - ``union-size``
  - ``reject``
  - A derived container whose criteria hold, laid over the others
    (`contradictory 22`_), and that gives its own
    ``BinaryEncoding``/``SizeInBits`` is refused as unsupported, as XTCE sizes
    the containers laid over one another by their entries alone (`incomplete
    41`_).
* -
  - ``declared-size``
  - Each such container takes its own size, from the start of the
    container that includes the abstract one, and the containers laid
    over one another end at the furthest of their sizes and entries;
    padding lies only where no other's entries are.

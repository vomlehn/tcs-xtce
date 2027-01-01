* - ``union-size``
  - ``reject``
  - A derived container whose criteria hold, laid over the others
    (`contradictory 22`_), and whose own ``BinaryEncoding``/``SizeInBits``
    its entries may run past is refused as unsupported, as XTCE doesn't say
    how far the containers laid over one another reach when they do
    (`incomplete 41`_).
* -
  - ``declared-size``
  - Its size is its extent there too, counting its own entries from
    where they start after the abstract container's
    (`reading-ambiguous-9`_), as where the size always holds its
    entries; entries that run past it are read as ``size-overrun``
    says.

* - ``inherited-size``
  - ``reject``
  - A ``SizeInBits`` on a concrete container that others derive from
    is refused as unsupported, as it may size its own packet alone or
    its packet and theirs (`ambiguous 9`_).
* -
  - ``shared``
  - Its packet and theirs share the size: its own is padded to it when
    no derived container matches, and theirs are padded to it too.

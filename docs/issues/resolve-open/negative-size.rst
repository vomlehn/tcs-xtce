* - ``negative-size``
  - ``reject``
  - A binary ``SizeInBits`` of ``-1`` is refused as unsupported, so
    that ``--skip-unsupported`` skips the packets that use it
    (`undefined 52`_).
* -
  - ``rest-of-packet``
  - It is read as Yamcs reads it: binary data takes the rest of the
    packet and must be its last entry; transformed data is offered
    the rest, and its decoding algorithm says how much it takes.

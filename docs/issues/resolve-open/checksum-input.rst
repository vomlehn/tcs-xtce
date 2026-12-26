* - ``checksum-input``
  - ``reject``
  - A checksum's or transform's algorithm given a checksum field of the
    packet as an input is refused as unsupported, as XTCE doesn't say
    whether the input is the checksum received or the one about to be
    computed (`undefined 88`_).
* -
  - ``received``
  - The input is the checksum received when decoding; encoding the
    packet fails with ``Missing``, naming the field. Source: tcs-xtce's
    own.

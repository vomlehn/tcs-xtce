* - ``indirect-checksum``
  - ``reject``
  - An ``IndirectParameterRefEntry`` that chooses a checksum field is
    refused as unsupported (`undefined 76`_). It is the only resolution,
    as no reading is reasonable: the check would cover a packet whose
    layout only the selector gives.

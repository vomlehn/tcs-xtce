* - ``check-field``
  - ``reject``
  - A checksum field that isn't an uncalibrated unsigned binary integer,
    big or little endian in whole bytes, most significant bit first, is
    refused as unsupported, as XTCE doesn't say how a check is held in
    another (`undefined 75`_).
* -
  - ``raw-bits``
  - The check is the field's raw bits, an unsigned integer of its size
    in its byte order; its calibrator, signedness, BCD and kind are left
    aside, and the field's value is those bits.

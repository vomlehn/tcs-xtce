75. .. _reading-undefined-75:

    **A checksum field that isn't a plain unsigned integer**
    (`undefined 75`_). tcs-xtce refuses a checksum field that isn't an
    uncalibrated unsigned binary integer, big or little endian in whole
    bytes, most significant bit first, by default (``--resolve-open
    check-field:reject``), naming the issue. ``check-field:raw-bits`` holds the
    check in the field's raw bits: an unsigned integer of the field's size
    in its byte order, its calibrator, signedness, BCD and kind left aside,
    so the run-time codec gives the field's value as those bits. A field
    with no ``IntegerDataEncoding``, or with alarms, is still refused, and
    so is one sent least significant bit first, or little-endian in part of
    a byte (see `Limitations`_).

* - ``wide-calibration``
  - ``reject``
  - A calibrated integer type wider than 64 bits is refused as
    unsupported, as calibration is in 64-bit floating point, which
    can't hold all its values (`undefined 22`_).
* -
  - ``double``
  - It is calibrated in 64-bit floating point all the same, and the
    result rounded as ``calibrated-rounding`` says; decoding and encoding
    refuse a value outside the type's range with ``OutOfRange``.

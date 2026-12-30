* - ``float-type-size``
  - ``reject``
  - A float type whose ``sizeInBits`` is narrower than what it may
    have to hold -- than a float encoding, than an integer encoding
    without a calibrator whose values it can't all hold exactly, or
    below 64 with a calibrator or held as text -- is refused as
    unsupported (`ambiguous 25`_). A size left out is the default, 32,
    as though written; a type with no encoding is never refused.
* -
  - ``encoding-size``
  - The size is a hint, and the encoding or calibration decides. It
    was the default before 1.0; ``tcsxtce-0`` takes it. Source: the
    XTCE schema.
* -
  - ``type-size``
  - The size, written or left to its default of 32, is real: a
    32-bit type's value is rounded to a 32-bit float's precision, and
    one beyond its range is refused with ``OutOfRange`` when it is
    decoded or encoded. Source: the Element Description.

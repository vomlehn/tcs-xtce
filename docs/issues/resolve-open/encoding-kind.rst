* - ``encoding-kind``
  - ``reject``
  - A type with a data encoding of another kind, such as an integer type with
    a ``FloatDataEncoding`` and no calibrator, is refused as unsupported
    (`undefined 65`_); one with a calibrator is read as an integer type
    with an ``IntegerDataEncoding`` and a calibrator is. It
    is the only resolution, as no reasonable reading exists (see
    `reading-undefined-65`_).

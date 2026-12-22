* - ``valid-range``
  - ``reject``
  - A type whose encoding can hold a value outside its ``ValidRange`` is
    rejected: worked out for an integer, and for a float held as an integer
    without a calibrator; a float encoding, which holds NaN, and a calibrated
    float always are.
* -
  - ``runtime-error``
  - Decoding refuses a value outside its type's ``ValidRange`` (an argument's
    ``ValidRangeSet``) with ``OutOfRange`` (`contradictory 34`_). It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``accept``
  - Decoding takes it; encoding still refuses it.

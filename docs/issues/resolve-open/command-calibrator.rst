* - ``command-calibrator``
  - ``reject``
  - The calibrator of an argument type, or of a parameter type in a
    ``CommandMetaData``, is refused as unsupported
    (`contradictory 57`_), unless it is its own inverse on a value
    held as an integer: a polynomial ``x``, or ``a - x`` on an
    integer value.
* -
  - ``invert``
  - It maps the raw value to the engineering value, and encoding
    inverts it. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the schema's ``CalibratorType``.
* -
  - ``direct``
  - It maps the engineering value to the raw value: encoding evaluates
    it, and decoding inverts it. A time argument's is refused as
    unsupported. Source: the Element Description (4.4.2.1, p. 4-160).

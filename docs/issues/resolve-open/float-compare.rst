* - ``float-compare``
  - ``reject``
  - A float compared as its field holds it, with a value that field's float
    encoding doesn't hold exactly, is rejected.
* -
  - ``double``
  - A float is compared with the value written as doubles, so a 32-bit float
    never equals ``0.1`` (`undefined 49`_). It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``encoded``
  - The value written is first rounded to what the field's float
    encoding holds, as the schema's "truncated" to its size may mean,
    so a 32-bit float that holds ``0.1`` equals it. This is for a value
    compared as its field holds it: a raw value, or one without a
    calibrator. A value the encoding can't hold is refused.

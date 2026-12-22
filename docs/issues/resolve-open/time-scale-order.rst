* - ``time-scale-order``
  - ``reject``
  - A time held as bytes that transform algorithms make into seconds,
    with units, a ``scale`` or an ``offset``, is refused as
    unsupported, as XTCE doesn't say whether they apply to what the
    algorithm gives (`undefined 15`_).
* -
  - ``after-transform``
  - The algorithm's value is taken in the units, then multiplied by
    the ``scale`` and the ``offset`` added; a ``scale`` of 0 is
    refused.

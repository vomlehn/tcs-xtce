* - ``number-format-exponent``
  - ``reject``
  - An integer or float type whose ``NumberFormat`` has a
    ``scientific`` or ``engineering`` notation is refused as
    unsupported, as XTCE leaves its form to the locale (`undefined
    125`_).
* -
  - ``e-notation``
  - The digits, ``E`` and the power of ten, as ``1.23E4``, the
    digits before the point grouped and limited as in normal
    notation. Source: Java's ``DecimalFormat``.

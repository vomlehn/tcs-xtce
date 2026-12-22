* - ``nul-width``
  - ``reject``
  - A fixed-size UTF-16 or UTF-32 string that
    ``string-fixed-padding:strip-nul`` ends at its first NUL is refused
    as unsupported, as XTCE's NUL, ``00``, may there be a zero byte or
    a whole zero character (`ambiguous 108`_).
* -
  - ``whole-character``
  - The NUL is a whole zero code unit, two bytes in UTF-16 and four in
    UTF-32, aligned to the code units, both ways. ``tcsxtce-0`` takes
    it. Source: tcs-xtce's own.

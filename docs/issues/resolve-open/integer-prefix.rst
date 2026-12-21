* - ``integer-prefix``
  - ``reject``
  - An integer constant written with a ``0x``, ``0o`` or ``0b`` prefix
    is refused as unsupported, as XTCE 1.3 says an integer "is base 10
    form" and XTCE 1.1 and 1.2 allowed the prefixes
    (`contradictory 46`_).
* -
  - ``prefixed``
  - The prefix gives the integer's base: 16, 8 or 2. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: the XTCE 1.1
    and 1.2 schemas' ``ComparisonType``, and the Element Description,
    3.4.3.2.6.

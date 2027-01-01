* - ``integer-prefix-12``
  - ``reject``
  - An XTCE 1.2 comparison's ``value`` written with a ``0x``, ``0o`` or
    ``0b`` prefix and compared with an integer or a float is refused as
    the document is converted to XTCE 1.3: XTCE 1.2's
    ``ComparisonType`` allows the prefixes for a number, while its
    ``value`` is an ``xs:integer``, which has none
    (`contradictory 46`_).
* -
  - ``prefixed``
  - The value is read in the prefix's base, as the ``ComparisonType``
    annotation says, and the converted document writes it in base 10,
    as XTCE 1.3 requires. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: XTCE 1.2 schema, ``ComparisonType`` (line 4412).

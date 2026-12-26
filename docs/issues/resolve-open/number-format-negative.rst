* - ``number-format-negative``
  - ``reject``
  - An integer or float type whose ``NumberFormat`` has a
    ``numberBase`` other than ``Decimal``, and whose values can be
    negative, is refused as unsupported, as XTCE doesn't say how a
    negative value is shown in such a base (`incomplete 11`_).
* -
  - ``sign-magnitude``
  - The negative prefix and suffix around the digits of the value's
    magnitude. Source: the schema, which describes the prefix and
    suffix for every base.
* -
  - ``twos-complement``
  - The digits of the value's two's complement at the size of the
    type's integer encoding (see ``number-format-twos-affixes`` and
    ``number-format-twos-size``). Source: common practice.

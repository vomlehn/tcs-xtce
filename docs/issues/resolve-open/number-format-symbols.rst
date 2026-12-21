* - ``number-format-symbols``
  - ``reject``
  - An integer or float type whose text can show a fraction,
    grouped digits, or a ``numberBase`` other than ``Decimal`` is
    refused as unsupported, and a NaN or an infinity with
    ``Unformattable``, as XTCE leaves their characters to the locale
    or doesn't give them (`undefined 124`_).
* -
  - ``period-comma-lower``
  - A period before the fraction, a comma between groups of three,
    zeros added in front included, ``NaN``, ``INF`` and ``-INF``
    without prefix or suffix, ``a`` to ``f``, and no mark of the
    base. Source: tcs-xtce's own.

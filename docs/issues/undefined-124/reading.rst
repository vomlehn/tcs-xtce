124. .. _reading-undefined-124:

     **The characters of a value shown by its NumberFormat**
     (`undefined 124`_). By default tcs-xtce refuses as unsupported a
     type whose text can show a fraction, more than three integer digits
     with ``showThousandsGrouping``, or digits in a ``numberBase`` other
     than ``Decimal``, and refuses with ``Unformattable`` a NaN or an
     infinity where it is shown (``--resolve-open
     number-format-symbols:reject``). Under ``period-comma-lower`` a
     period separates the fraction, a comma each group of three integer
     digits in base 10, zeros padded to ``minimumIntegerDigits``
     included (42 with five digits is ``00,042``), NaN shows as ``NaN``
     and the infinities as ``INF`` and ``-INF``, with no prefix or
     suffix, as XML Schema's ``double`` writes them, hexadecimal digits
     from 10 to 15 are ``a`` to ``f``, and no mark of the base, such as
     ``0x``, shows beside the prefix. Grouping in another base isn't
     supported. The reading is tcs-xtce's own, applied alike in the
     generated Rust, C and Python and in the run-time codec.

78. .. _reading-undefined-78:

    **Ordering booleans, strings and binary data** (`undefined 78`_).
    tcs-xtce refuses ``<``, ``<=``, ``>`` and ``>=`` on them by default
    (``--resolve-open order-kinds:reject``), naming the issue.
    ``order-kinds:natural`` orders false before true, strings by Unicode
    code point, and binary data as unsigned bytes, the first that differ
    deciding and a shorter one first when it is the start of the other. A
    boolean's raw text is ordered as a string. Numbers held as text
    (``number-text:decimal-text``) are numbers, and are compared as numbers.

* - ``order-kinds``
  - ``reject``
  - ``<``, ``<=``, ``>`` and ``>=`` on a boolean, a string, binary data or
    a boolean's raw text are refused as unsupported, as XTCE gives them
    no order (`undefined 78`_).
* -
  - ``natural``
  - False before true; strings, and a boolean's raw text, by Unicode code
    point; binary data as unsigned bytes, a shorter one first when it
    is the start of the other.

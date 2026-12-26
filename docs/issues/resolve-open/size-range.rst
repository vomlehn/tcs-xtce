* - ``size-range``
  - ``reject``
  - A string type's ``SizeRangeInCharacters`` is rejected, as XTCE's
    documents read it as a length in characters, a length in bits or
    a range of character codes (`contradictory 8`_).
* -
  - ``characters``
  - It is the least and most characters (Unicode code points, not
    bytes) a value may have: decoding and encoding both refuse one
    with fewer or more with ``OutOfRange``, and an ``initialValue``
    outside it is refused.

* - ``repeat-count-12``
  - ``reject``
  - An XTCE 1.2 ``RepeatEntry`` is refused as unsupported, as the
    readings of its ``Count`` differ by one on every count
    (`contradictory 15`_).
* -
  - ``count-all``
  - Its ``Count`` is the number of entries, as XTCE 1.3 says.
* -
  - ``count-extra``
  - It is the number of repeats after the first, as the Element
    Description says, so 0 is one entry; one is added to it as the
    document is converted to XTCE 1.3.

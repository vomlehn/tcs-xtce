* - ``float-size``
  - ``reject``
  - A ``FloatDataEncoding`` of a size the 1.3 schema says is only valid
    for other formats -- a 16-bit ``IEEE754_1985`` or ``TI``, an 80-bit
    ``IEEE754``, a 128-bit ``IBM`` -- is refused as unsupported, as the
    Element Description lists every size for every format
    (`contradictory 6`_).
* -
  - ``any-listed-size``
  - Such a size is taken, as the Element Description lists it, and laid
    out as tcs-xtce lays out its format at that size.

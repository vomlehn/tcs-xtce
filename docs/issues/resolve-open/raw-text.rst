* - ``raw-text``
  - ``reject``
  - A comparison of the raw value of a number held as text is refused as
    unsupported (`undefined 19`_).
* -
  - ``number``
  - The raw value is the number the text spells, read as the calibrated
    value is, and the comparison's value is read as the calibrated
    value's is. Source: tcs-xtce's own, as no document says what the
    raw value of a number held as text is.
* -
  - ``text``
  - Not built yet: the raw value would be the text the number was read
    from, and the comparison's value compared with it as text. Giving
    it is an error that says so. Source: the Green Book, 3.4.3.2.6
    a)1), p. 3-8, which converts a raw comparison's value to the data
    type of the ``DataEncoding``, here a string.

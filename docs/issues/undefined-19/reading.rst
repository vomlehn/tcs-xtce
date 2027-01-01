19. .. _reading-undefined-19:

    **Numbers and times held as text** (`undefined 19`_). tcs-xtce
    refuses an integer or float type held as text by default
    (``--resolve-open number-text:reject``), keeps a time held as text as
    its text, unconverted, and refuses such a time with units, a scale or
    an offset. ``number-text:decimal-text`` reads an integer's text in the
    lexical form of XML Schema 1.0's ``xs:integer``, and a float's in that of
    ``xs:double``: decimal, ASCII, with no space around it, and an
    optional ``+`` or ``-``; a double also as ``INF``, ``-INF`` or
    ``NaN``, and with an optional decimal point and exponent
    (``1.5``, ``-.5E1``, ``1e3``, ``7.``). Anything else, ``+INF``,
    ``inf`` and ``0x10`` included, fails decoding with ``InvalidValue``;
    an integer outside its type's ``sizeInBits`` and ``signed``, or text
    too large for a double, fails with ``OutOfRange``. Encoding writes
    the canonical form of XML Schema 1.0: an integer in decimal, with
    ``-`` only for a negative one and no leading zeros (``-12``, ``7``,
    ``0``); a double as a mantissa of one digit, a point and at least one
    more digit, then ``E`` and the exponent (``1.5E0``, ``1.0E2``,
    ``1.0E-1``, ``0.0E0``, ``-0.0E0``), with the fewest digits that read
    back as the same double, or ``INF``, ``-INF`` or ``NaN``. The text is
    sized and ended as any string of its encoding is; the text written is
    never longer than 48 bytes, and the text read may be as long as the
    encoding allows (leading zeros included). An integer type held as
    text is 1 to 64 bits (see `Limitations`_); a float type held as text
    keeps a double, whatever its ``sizeInBits``. Nothing says whether the
    raw value of a number held as text is its text or its number, so a
    comparison of its raw value (``useCalibratedValue="false"``) is
    refused as unsupported (``--resolve-open raw-text:reject``).
    ``raw-text:number`` takes the raw value as the number the text
    spells, read as the calibrated value is, which no calibrator changes,
    as a string encoding has none; the comparison's value is then read as
    the calibrated value's is. It is tcs-xtce's own reading: no document
    says what that raw value is. ``raw-text:text``, which would take the
    raw value as the text the number was read from and compare the
    comparison's value with it as text, isn't built yet: the codecs keep
    the number, not its text. It is the Green Book's reading: a raw
    comparison's value is converted to the data type of the
    ``DataEncoding``, here a string (660.1-G-2, 3.4.3.2.6 a)1), p. 3-8).
    ``ChangePerSecondAlarmRanges`` on a time held as text is
    refused as unsupported too (``--resolve-open change-rate-text:reject``,
    its only resolution): a reading would cost too much, as it would take
    reading a text time format into seconds, and XTCE names none.

11. .. _reading-incomplete-11:

    **Showing a value as text by its NumberFormat** (`incomplete 11`_).
    Two points every implementation of ``NumberFormat`` reaches have a
    reading each (see `Showing values as text: NumberFormat`_):

    * ``--resolve-open number-format-rounding``: a value with more
      fraction digits than ``maximumFractionDigits`` allows. Under
      ``half-even`` the digits kept are rounded to the nearest, a tie to
      an even last digit, as Java's ``DecimalFormat`` does by default;
      under ``half-up`` to the nearest, a tie towards positive infinity,
      as ``half-up`` rounds in ``calibrated-rounding``, so that 2.5 is 3
      and -2.5 is -2; and under ``truncate`` the digits beyond are
      dropped, which rounds towards zero. By default
      (``number-format-rounding:reject``) tcs-xtce refuses as
      unsupported a type whose values can have more fraction digits than
      its ``maximumFractionDigits``: a float type, unless it is held in
      an integer encoding without a calibrator, or ``maximumFractionDigits``
      is 1074 or more, which cuts no digit of a double. A value shown
      with the format, such as one a program gives the runtime, that has
      more digits is refused with ``Unformattable``.
    * ``--resolve-open number-format-negative``: a negative value in a
      ``numberBase`` of ``Hexadecimal``, ``Octal`` or ``Binary``. Under
      ``sign-magnitude`` the negative prefix and suffix are shown around
      the digits of the value's magnitude, as in base 10, so that -9 in
      octal is ``-11``; under ``twos-complement`` the digits are those of
      the value's two's complement at the size of the type's integer
      encoding, so that -1 in an 8-bit integer is ``ff`` in hexadecimal,
      its prefixes and suffixes as `reading-incomplete-15`_ says, and its
      size for other types as `reading-incomplete-16`_ says. By default
      (``number-format-negative:reject``) tcs-xtce refuses as
      unsupported such a type whose values can be negative;
      an unsigned type is not refused. A negative value shown with the
      format is refused with ``Unformattable``.

    Padding to ``minimumIntegerDigits`` is with zeros under every
    reading. A fraction in a base other than 10 is refused as unsupported,
    as no reading of it has been asked for. Neither issue has a reading
    of tcs-xtce 0, which ignored ``ToString``.

    The other points of ``NumberFormat`` that XTCE leaves open have
    readings of their own (see `Showing values as text: NumberFormat`_):
    a number base other than 10 also needs
    ``number-format-symbols:period-comma-lower``
    (`reading-undefined-124`_), and a two's complement may need
    `reading-incomplete-15`_ and `reading-incomplete-16`_. The runtimes'
    formats, which a program can make itself, take every reading as the
    document's do.

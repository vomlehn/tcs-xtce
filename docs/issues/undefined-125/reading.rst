125. .. _reading-undefined-125:

     **How scientific and engineering notation are written**
     (`undefined 125`_). By default tcs-xtce refuses as unsupported a
     type whose ``NumberFormat`` has a ``scientific`` or ``engineering``
     notation (``--resolve-open number-format-exponent:reject``). Under
     ``e-notation`` it is written as Java's ``DecimalFormat`` writes it:
     the digits, then ``E``, then the power of ten, with a ``-`` before a
     negative power and nothing before a positive one, and no padding,
     so that 12300 is ``1.23E4``, 0.00123 is ``1.23E-3`` and zero is
     ``0E0``. In scientific notation there are ``minimumIntegerDigits``
     integer digits, as in Java, so that 0.00123 with 2 is ``12.3E-4``;
     in engineering notation the power is a multiple of three, with one
     to three integer digits, so that 12345 is ``12.345E3``. The digits
     after the first integer digits are the fraction, shown and rounded
     as ``minimumFractionDigits``, ``maximumFractionDigits`` and the
     other readings say; a carry may raise the power, so that 9.96 with
     one fraction digit is ``1E1``. ``showThousandsGrouping`` and
     ``maximumIntegerDigits`` apply to the integer digits before the
     ``E`` as they do in normal notation, so that 12345678 with four
     integer digits and grouping is ``1,234.5678E4``. Scientific notation with a
     ``minimumIntegerDigits`` of 0, engineering notation with a
     ``minimumIntegerDigits`` other than 1 or with a
     ``maximumFractionDigits``, and either in another base aren't
     supported (see `Not implemented`_). The reading follows Java's
     ``DecimalFormat``, applied alike in the generated Rust, C and
     Python and in the run-time codec.

13. .. _reading-incomplete-13:

    **More integer digits than maximumIntegerDigits** (`incomplete
    13`_). By default tcs-xtce refuses as unsupported a type whose
    values can have more integer digits than its ``NumberFormat``'s
    ``maximumIntegerDigits`` (``--resolve-open
    number-format-overflow:reject``). Under ``value-error`` the document
    is read, and such a value is refused with ``Unformattable`` where it
    is shown; under ``all-digits`` every integer digit is shown, so that
    123 with a ``maximumIntegerDigits`` of 2 is ``123``. No reading drops
    the digits beyond, as Java's ``DecimalFormat`` does, since that
    shows another value. In scientific and engineering notation the
    integer digits counted are those before the power of ten. Both
    readings are tcs-xtce's own, applied alike in the generated Rust, C
    and Python and in the run-time codec.

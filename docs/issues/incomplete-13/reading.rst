13. .. _reading-incomplete-13:

    **More integer digits than maximumIntegerDigits** (`incomplete
    13`_). By default tcs-xtce refuses as unsupported a type whose
    values can have more integer digits than its ``NumberFormat``'s
    ``maximumIntegerDigits`` (``--resolve-open
    number-format-overflow:reject``). Under ``value-error`` the document
    is read, and such a value is refused with ``Unformattable`` where it
    is shown. No reading drops the digits beyond, as Java's
    ``DecimalFormat`` does, since that shows another value. In scientific
    and engineering notation the integer digits counted are those before
    the power of ten. Both readings are tcs-xtce's own, applied alike in
    the generated Rust, C and Python and in the run-time codec.

    Showing every integer digit is no reading: the attribute's
    annotation makes ``maximumIntegerDigits`` the "upper bound" of the
    integer digits shown (XTCE 1.3 schema, line 5415; XTCE 1.2 schema,
    line 5060), and more digits than that would pass it. Earlier versions
    offered it as the reading ``all-digits``, which is gone, and giving it
    is an error; so is ``XTCE_PK_FORMAT_ALL_DIGITS`` in C and
    ``overflow="all-digits"`` in Python.

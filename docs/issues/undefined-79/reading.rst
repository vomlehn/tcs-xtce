79. .. _reading-undefined-79:

    **Comparing values of different kinds** (`undefined 79`_). The
    schema says the parameter on the right of a comparison "is assumed to
    be of the same type as the comparison Parameter" (XTCE 1.3 schema,
    ``ComparisonCheckType``, line 4646; for arguments, line 1423), which
    states an assumption, not a rule, and doesn't say whether "type"
    means the same parameter or argument type or only the same kind of
    value. By default tcs-xtce refuses, as unsupported, a comparison of
    values of different kinds, and one of two integers of different
    types (``--resolve-open compare-kinds:reject``), naming the issue.

    ``compare-kinds:numeric`` compares an integer with a float as their
    values compare, exactly: the integer isn't rounded to a double, so
    2\ :sup:`53` + 1 is above the float 2\ :sup:`53`; only ``!=`` holds
    against a NaN. It compares two integers of different types as their
    values compare, whatever their sizes and signs. It is tcs-xtce's own
    reading: no text contradicts comparing two numbers, and the
    Element Description says "Values or other parameters may be used on
    both sides of the comparison operator" (3.4.3.4.1, pp. 3-10 to
    3-12), without limiting their types. An integer of more than 64
    bits compared with a float is refused as unsupported (see
    `Limitations`_).

    ``compare-kinds:same-kind`` compares two integers of different
    types as ``numeric`` does, and refuses an integer with a float as
    ``reject`` does. It is what tcs-xtce did before 1.0, with no option,
    and what ``compare-kinds:tcsxtce-0`` gives.

    Other kinds, such as a string with a number, or a boolean's raw text
    with its value, have no reasonable reading, as XTCE gives no
    conversion between them: they are refused under either resolution.

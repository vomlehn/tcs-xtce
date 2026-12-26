43. .. _reading-undefined-43:

    **The level of a value outside every range of** ``AlarmMultiRanges``
    (`undefined 43`_). tcs-xtce: such a value is at watch, the lowest
    level that isn't normal, as the schema says it is "non-normal";
    ``--resolve-open multi-range-outside`` chooses another level. A range
    without a level is normal. The values between the bounds of a range of
    the outside form are another issue, `ambiguous 26`_: by default a
    document that leaves one in no range is refused naming
    ``multi-range-inside``, not ``multi-range-outside``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open multi-range-outside:reject``); the reading
    above is ``multi-range-outside:watch``, which
    ``multi-range-outside:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

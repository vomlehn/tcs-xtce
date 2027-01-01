43. .. _reading-undefined-43:

    **The level of a value outside every range of** ``AlarmMultiRanges``
    (`undefined 43`_). tcs-xtce: such a value is at watch, the lowest
    level that isn't normal, as the schema says it is "non-normal";
    ``--resolve-open multi-range-outside`` chooses another level. A range
    without a level is normal. The values between the bounds of a range of
    the outside form are another issue, `ambiguous 26`_: by default a
    document that leaves one in no range is refused naming
    ``multi-range-inside``, not ``multi-range-outside``.

    The schema is not of one mind here. Its words on ``AlarmMultiRanges``
    say values in no range are "non-normal" (XTCE 1.3 schema,
    ``AlarmMultiRangesType``, lines 5837 and 5844; XTCE 1.2 lines 5454
    and 5461), but its picture of the inside form on ``rangeForm``
    (XTCE 1.3 line 6162) ends each side of its bands in "-normal" and
    "+normal": the values beyond every inside range are normal there.
    ``--resolve-open multi-range-outside:normal`` follows the picture:
    a value in no range is normal, as one under an alarm of the inside
    form alone is. XTCE 1.2's picture (line 5744) has "-green" at the low
    end only.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open multi-range-outside:reject``); the reading
    above is ``multi-range-outside:watch``, which
    ``multi-range-outside:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

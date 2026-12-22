13. .. _reading-ambiguous-13:

    **Inclusive bounds of alarm ranges** (`ambiguous 13`_). tcs-xtce
    follows the Element Description: outside, an inclusive bound is in
    alarm and an exclusive one normal, so ``minInclusive="-5"`` and
    ``maxInclusive="5"`` give the normal range -5 < x < 5.
    ``--match-implementation alarm-bounds:yamcs`` takes a range as ``[min,
    max]`` instead, as Yamcs does, so a value at an inclusive bound is
    normal (`Matching other implementations: --match-implementation`_).

    Why no option: the specification and the schemas leave open which side
    of a bound each attribute puts it on, and the Element Description
    settles it, with ``minInclusive="-5"`` and ``maxInclusive="5"`` giving
    "the normal range is -5 < x < 5" (660.1-G-2, 4.3.2.3.7.2.1, p. 4-58), as
    `Where the Element Description settles a point`_ says tcs-xtce then
    does. Earlier versions had a ``--resolve-open`` option for the point,
    ``alarm-bounds``, which refused such a range by default; its reading
    ``bound-in-alarm``, tcs-xtce 0's, is what tcs-xtce now always does,
    and its reading ``bound-normal`` is now ``--match-implementation
    alarm-bounds:yamcs``.

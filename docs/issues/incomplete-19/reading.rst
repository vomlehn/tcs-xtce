19. .. _reading-incomplete-19:

    **A sample between those a change alarm judges** (`incomplete
    19`_). Under ``--resolve-open change-sample-span:decimate``, by
    default tcs-xtce refuses, as unsupported, every ``ChangeAlarmRanges``
    of a change per sample whose ``spanOfInterestInSamples`` is above 1,
    naming the alarm (``--resolve-open change-unjudged:reject``), as each
    meets samples between those it judges. Under the other readings of
    ``change-sample-span`` no sample falls between, and nothing is
    refused.
    ``change-unjudged:normal`` lets the change ranges raise nothing on
    such a sample, so that the value's level is normal unless another
    part of its alarm raises one. ``change-unjudged:no-level`` gives the
    value no level at all on such a sample, as ``change-too-few:no-level``
    does a sample with too few before it: the monitor reports it as it
    reports an absent value (``None``, ``XTCE_PK_ABSENT``), records the
    sample for the changes to come, and leaves the runs that
    ``minViolations`` and ``minConformance`` count as they were.
    ``change-unjudged:carry-previous`` gives the value the level the
    monitor last reported for it, as nothing new is known: the sample is
    recorded, and isn't counted. The samples before the first one judged
    have too few before them, and are ``change-too-few``'s
    (`reading-incomplete-18`_), not this issue's.

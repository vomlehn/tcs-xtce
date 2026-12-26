18. .. _reading-incomplete-18:

    **A change alarm before enough samples exist** (`incomplete 18`_).
    By default tcs-xtce refuses, as unsupported, every
    ``ChangeAlarmRanges`` and ``ChangePerSecondAlarmRanges``, naming the
    alarm (``--resolve-open change-too-few:reject``), as every one meets
    samples with too few before them: its first ones.
    ``--resolve-open change-too-few:normal`` lets the change ranges raise
    nothing on such a sample, so that the value's level is normal unless
    another part of its alarm raises one, as tcs-xtce always has;
    ``tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    ``change-too-few:no-level`` gives the value no level at all on such a
    sample, as it isn't judged, whatever the rest of its alarm says: the
    monitor reports it as it reports an absent value (``None``,
    ``XTCE_PK_ABSENT``), records the sample for the changes to come, and
    leaves the runs that ``minViolations`` and ``minConformance`` count
    as they were. A monitor's first sample, and each sample until
    ``spanOfInterestInSamples`` are kept, has too few. Under
    ``--resolve-open change-sample-span:decimate``, these are the
    samples before the first one judged; a sample between those judged
    after it is `reading-incomplete-19`_'s. Under ``--resolve-open
    change-seconds-span:per-second``, once it is built, a sample with no
    sample at least ``spanOfInterestInSeconds`` before it has too few
    too, as the schema's alarm waits for the span in seconds as well
    (`reading-incomplete-30`_).

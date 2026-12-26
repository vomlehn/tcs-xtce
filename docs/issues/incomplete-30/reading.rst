30. .. _reading-incomplete-30:

    **A change per second over** ``spanOfInterestInSeconds``
    (`incomplete 30`_). By default tcs-xtce refuses, as unsupported, a
    ``ChangeAlarmRanges`` of a change per second whose
    ``spanOfInterestInSeconds`` isn't 0 (``--resolve-open
    change-seconds-span:reject``): which earlier sample the change is
    taken from is open for every span, 1 too.
    ``change-seconds-span:per-second`` would take the change since the
    latest sample at least ``spanOfInterestInSeconds`` before, divided
    by the time between the two samples; a sample with no such sample
    before it would have too few before it, as `reading-incomplete-18`_
    says. It is refused as not implemented, and its cost is too high
    for now: it needs every sample of the last
    ``spanOfInterestInSeconds`` kept, and nothing in the document bounds
    how many there are, so the alarm monitor would allocate memory as it
    runs, which tcs-xtce's monitors never do. A
    ``spanOfInterestInSeconds`` of 0, the default, is read as before;
    ``spanOfInterestInSamples`` for a change per second is
    `reading-contradictory-71`_'s. A change per sample with a
    ``spanOfInterestInSeconds`` other than 0 is refused as unsupported
    (see `Not implemented`_).

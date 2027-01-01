71. .. _reading-contradictory-71:

    ``spanOfInterestInSamples`` **for a change per second** (`contradictory
    71`_). Under ``--resolve-open change-rate-span:samples``, tcs-xtce 0's
    reading, tcs-xtce follows the schema, whose ``ChangeAlarmRangesType``
    says "The alarm also requires the spanOfInterest in both samples and
    seconds to have passed before it is to trigger" (XTCE 1.3 schema, line
    5920): a change per second, ``changeType="changePerSecond"`` or by
    default, is the change since the sample before, and raises nothing
    until there is one. A ``spanOfInterestInSamples`` above 1 is refused
    as unsupported under every reading: the same annotation says "For
    time based rate of change alarms, the time specified in
    spanOfInterestInSeconds is used to calculate the change", and uses the
    span in samples to calculate only a sample based one, and the Element
    Description says the span in samples "should be ignored" for a change
    per second (660.1-G-2, 4.3.2.3.7.3.4, p. 4-61), so nothing takes a
    change per second over several samples. Earlier versions took it
    since the sample ``spanOfInterestInSamples`` before; give the span 1
    or less, or make the change a change per sample. A
    ``spanOfInterestInSeconds`` other than 0 is refused as
    `reading-incomplete-30`_ says; ``--skip-unsupported`` leaves out that
    field's alarm and lists it with what was skipped.

    The Element Description's reading, that ``spanOfInterestInSamples``
    "should be ignored if changeType is set to 'changePerSecond'" and
    that ``spanOfInterestInSeconds`` "must be set to a positive value"
    then (660.1-G-2, 4.3.2.3.7.3.4 and 4.3.2.3.7.3.5, p. 4-61), isn't
    offered: it needs spans in seconds, which are among what tcs-xtce
    doesn't implement, so its cost is too high.

    By default tcs-xtce refuses as unsupported every
    ``ChangeAlarmRanges`` of a change per second, which the readings
    differ on whatever its spans (``--resolve-open
    change-rate-span:reject``); a change per sample is taken. The reading
    of tcs-xtce 0 is ``change-rate-span:samples``, which
    ``change-rate-span:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

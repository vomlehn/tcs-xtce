88. .. _reading-contradictory-88:

    ``spanOfInterestInSamples`` **above 1** (`contradictory 88`_). By
    default tcs-xtce refuses, as unsupported, a ``ChangeAlarmRanges`` of
    a change per sample (``changeType="changePerSample"``) whose
    ``spanOfInterestInSamples`` is above 1, naming it (``--resolve-open
    change-sample-span:reject``); at 1 the readings agree. A change per
    second's span is `reading-contradictory-71`_'s. With a span of N:

    * ``--resolve-open change-sample-span:total`` follows the schema,
      "the change is calculated over the number of samples specified in
      spanOfInterestInSamples" (XTCE 1.3 schema, ``ChangeAlarmRangesType``,
      line 5920), as the whole change over the span: each sample is
      judged by its change since the one N before it, as tcs-xtce always
      has; ``tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    * ``change-sample-span:per-sample`` reads the same words as the
      change per sample over the span: each sample's change since the one
      N before it, divided by N, so that a rise of 6 over a span of 3 is
      2 a sample.
    * ``change-sample-span:decimate`` follows the Element Description,
      for which a span of two means "every other sample is used in the
      calculation" (660.1-G-2, 4.3.2.3.7.3.4, p. 4-61): only one sample in
      every N that a monitor records is judged, the first being sample N,
      counted from 0, each against the one N before it, which was judged
      before; the samples between are recorded but not judged; what level
      they have is ``--resolve-open change-unjudged``'s (see
      `reading-incomplete-19`_).

    Under each, the samples before the first one judged are
    ``change-too-few``'s (see `reading-incomplete-18`_). With
    ``changeBasis="percentageChange"``, the percentage is taken of the
    sample N before, and ``per-sample`` divides it by N.
    A sample whose ValidityCondition doesn't hold isn't recorded, and so
    isn't counted.

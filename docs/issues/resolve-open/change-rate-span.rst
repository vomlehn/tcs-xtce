* - ``change-rate-span``
  - ``reject``
  - A ``ChangeAlarmRanges`` of a change per second is refused as
    unsupported, as the schema waits for ``spanOfInterestInSamples``
    and the Element Description ignores it (`contradictory 71`_). The
    Element Description's reading isn't offered: it needs spans in
    seconds, which tcs-xtce doesn't implement, so it would cost too
    much (see `reading-contradictory-71`_).
* -
  - ``samples``
  - The change is taken since the sample before, waiting for
    ``spanOfInterestInSamples`` samples where it is 1 or less; a larger
    span is refused as unsupported, as nothing takes a change per second
    over several samples. It was the default before 1.0, then for every
    span; ``tcsxtce-0`` takes it. Source: the schema, where the span in
    samples is degenerate.

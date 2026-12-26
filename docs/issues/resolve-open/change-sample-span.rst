* - ``change-sample-span``
  - ``reject``
  - A ``ChangeAlarmRanges`` of a change per sample whose
    ``spanOfInterestInSamples`` is above 1 is refused as unsupported
    (`contradictory 88`_).
* -
  - ``total``
  - Each sample is judged by its change since the one
    ``spanOfInterestInSamples`` before it. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: the schema's
    ``ChangeAlarmRangesType``.
* -
  - ``per-sample``
  - Each sample is judged by its change since the one
    ``spanOfInterestInSamples`` before it, divided by
    ``spanOfInterestInSamples``. Source: the schema's
    ``ChangeAlarmRangesType``, read as a change per sample.
* -
  - ``decimate``
  - Only one sample in every ``spanOfInterestInSamples`` is judged,
    against the one that many before it; those between are given what
    ``change-unjudged`` gives. Source: the Element Description
    (4.3.2.3.7.3.4, p. 4-61).

* - ``change-too-few``
  - ``reject``
  - Every ``ChangeAlarmRanges`` and ``ChangePerSecondAlarmRanges`` is
    refused as unsupported, as each meets samples with too few before
    them (`incomplete 18`_).
* -
  - ``normal``
  - The change ranges raise nothing on a sample with too few before
    it. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the schema's ``ChangeAlarmRangesType``, which waits for
    the samples before it triggers.
* -
  - ``no-level``
  - A sample with too few before it has no level, as an absent value
    has none; it is recorded, but not counted. Source: tcs-xtce's own.

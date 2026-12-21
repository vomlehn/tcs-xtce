* - ``change-unjudged``
  - ``reject``
  - Under ``change-sample-span:decimate``, every
    ``ChangeAlarmRanges`` of a change per sample whose
    ``spanOfInterestInSamples`` is above 1 is refused as unsupported,
    as each meets samples between those it judges
    (`incomplete 19`_).
* -
  - ``normal``
  - The change ranges raise nothing on a sample between those judged.
    Source: tcs-xtce's own, as ``change-too-few:normal`` reads the
    schema's waiting.
* -
  - ``no-level``
  - A sample between those judged has no level, as an absent value
    has none; it is recorded, but not counted. Source: tcs-xtce's own.
* -
  - ``carry-previous``
  - A sample between those judged has the level last reported; it is
    recorded, but not counted. Source: tcs-xtce's own.

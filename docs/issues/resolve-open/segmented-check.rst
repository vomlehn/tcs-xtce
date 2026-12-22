* - ``segmented-check``
  - ``reject``
  - A check whose field is split into ``ParameterSegmentRefEntry``
    segments is refused as unsupported, as XTCE doesn't say which of
    the field's places the bits it covers run up to (`undefined 83`_).
* -
  - ``first-segment``
  - It covers the bits up to the field's first segment, and the value
    goes in the segments as any segmented value does (see
    `reading-undefined-83`_).

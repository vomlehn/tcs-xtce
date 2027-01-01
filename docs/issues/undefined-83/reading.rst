83. .. _reading-undefined-83:

    **A checksum field split into segments** (`undefined 83`_). By
    default, tcs-xtce refuses one (``--resolve-open
    segmented-check:reject``), naming the issue.
    ``segmented-check:first-segment`` takes the field's first segment in
    the packet as its place: a check with ``reference="start"`` covers
    the bits from the container's start to that segment, which leaves
    every segment out, as ``check-span:to-field`` reads where a check
    stops (`reading-undefined-25`_; bits after the first segment make
    ``check-span:reject`` refuse it, and ``exclude-field`` refuses it as
    unsupported), and the value is assembled from the segments as
    any segmented value is (`reading-contradictory-20`_). Encoding computes it
    once the packet is written and puts each part in its segment;
    decoding checks the value assembled. Other forms are refused as
    unsupported (see `Limitations`_).

    The reading above is ``segmented-check:first-segment``;
    ``segmented-check:tcsxtce-0`` and ``all:tcsxtce-0`` give the default,
    ``segmented-check:reject``.

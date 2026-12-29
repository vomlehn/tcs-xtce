* - ``container-segment-bits``
  - ``reject``
  - ``ContainerSegmentRefEntry`` segments of a container that add up to
    more than the container, though less than two copies of it, are
    refused as unsupported, as XTCE doesn't say which of them holds
    fewer bits than its ``sizeInBits`` (`ambiguous 20`_; see
    `reading-ambiguous-20`_).
* -
  - ``first-bits``
  - The segments are laid from the container's start, in the order
    of their ``order`` attributes or else the order they come, and the
    last is short. It takes only the bits of the container it holds,
    as the user decided, down to none: where the segments have exactly
    its bits too many it is cut to no bits, holding none of the
    container. More bits too many than it has are refused as
    unsupported. Source: 660.1-G-2 4.3.4.8.6, which cuts a
    segment's size back at the container's end.
* -
  - ``last-bits``
  - The segments are counted back from the container's end, and the
    first is short, taking only the bits of the container it holds,
    down to none, as under ``first-bits``. Source: 660.1-G-2 4.3.4.8.6, which cuts a segment's size back at
    the container's end.

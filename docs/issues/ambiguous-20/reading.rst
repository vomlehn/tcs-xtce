20. .. _reading-ambiguous-20:

    **Which bits of a container a segment holds** (`ambiguous 20`_).
    tcs-xtce puts a container back together from the
    ``ContainerSegmentRefEntry`` segments of one entry list when they add
    up to exactly its size (see Segments under `Supported XTCE`_). Then
    the two readings agree: laid from the container's start or counted
    back from its end, each segment holds the same bits, those after the
    segments before it in the order their ``order`` attributes give, or
    else in the order they come. They differ only when the segments add
    up to more than the container, so that one of them holds fewer bits
    than its ``sizeInBits``: the last, laid from the start, or the first,
    counted back from the end. tcs-xtce refuses such segments by default
    (``--resolve-open container-segment-bits:reject``), naming the issue.
    It refuses only segments that add up to more than their container,
    though less than two copies of it; those adding up to two copies or
    more are refused whatever the reading (see Segments under `Supported
    XTCE`_).
    ``container-segment-bits:first-bits`` lays the segments from the
    container's start, so that the last of them, in the order their
    ``order`` attributes give or else the order they come, is short;
    ``last-bits`` counts them back from its end, so that the first is.

    The user decided how many bits of the packet the short segment takes:
    only the bits of the container it holds, not its ``sizeInBits``, and
    the next entry follows right after them. 660.1-G-2 (4.3.4.8.6)
    describes a segment's size as cut back at the container's end, which
    leaves no bits over for the segment to hold. Where the segments have
    exactly as many bits more than the container as the short segment
    has, it is cut to no bits (the user's decision, 2026-12-28): it holds
    none of the container and takes no bits of the packet, and the
    other segments hold the whole container. This happens, for example,
    when a ``RepeatEntry``'s ``Count`` read as the number of repeats
    after the first (``--resolve-open repeat-count:count-extra``,
    `contradictory 15`_) gives one copy of a segment more than the
    container needs. A segment entry located from the container's end
    is measured by the bits its segments hold, so that one cut short, or
    to no bits, takes only those. Under ``--resolve-open
    repeat-back-location:first-copy``, which measures every copy of a
    repeated entry as the same size, a repeated segment entry one of
    whose copies is cut short is refused as unsupported. Where the
    segments have more bits over than the short segment has, so that
    another would be short too, tcs-xtce refuses them as unsupported
    under either reading. Segments that add
    up to less than their container hold only part of it, the rest being
    in other packets, and are fields of their own whichever reading is
    taken. A segment with more bits than its container is refused as an
    issue, whichever end it is counted from.

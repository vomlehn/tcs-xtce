18. .. _reading-contradictory-18:

    ``NextContainer`` (`contradictory 18`_). tcs-xtce can't see the next
    packet: decoding the base never picks such a container, so it must be
    decoded directly. A ``NextContainer`` in a ``CommandContainer``'s
    ``RestrictionCriteria`` orders the packets a commanding system sends,
    which isn't a codec's work: it is refused as unsupported
    (``--resolve-open command-next-container:reject``, its only
    resolution; see Not planned under `Not implemented`_). A reading would
    cost too much: it would take the codec knowing which packets were
    sent before, which is the commanding system's to know.

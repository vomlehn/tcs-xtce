18. .. _reading-contradictory-18:

    ``NextContainer`` (`contradictory 18`_). A ``NextContainer`` in a
    ``SequenceContainer``'s ``RestrictionCriteria`` is refused as
    unsupported by default (``--resolve-open next-container:reject``):
    XTCE leaves unsaid which packet must follow the container and what
    happens when another does. ``next-container:direct-only`` decodes
    such a container only when it is asked for by name: tcs-xtce can't
    see the next packet, so decoding the base never picks it, and a
    packet its criteria match, decoded through the base, is the base.
    That was the reading before 1.0, which ``tcsxtce-0`` gives. A
    ``NextContainer`` in a ``CommandContainer``'s ``RestrictionCriteria``
    orders the packets a commanding system sends, which isn't a codec's
    work: it is refused as unsupported
    (``--resolve-open command-next-container:reject``, its only
    resolution; see Not planned under `Not implemented`_). A reading would
    cost too much: it would take the codec knowing which packets were
    sent before, which is the commanding system's to know.

29. .. _reading-undefined-29:

    **What a stream's settings mean** (`undefined 29`_). Whether
    ``inverted`` and ``AutoInvert`` invert a stream's levels before they
    are decoded or its bits once decoded is open, and the two differ for
    ``NRZM``, ``NRZS``, ``BiPhaseM`` and ``BiPhaseS``, which decode a bit
    from a change of level or none: inverting every level changes no
    change, so it leaves every bit as it was but the first of an ``NRZM``
    or ``NRZS`` stream, which is decoded against the starting level. By
    default tcs-xtce refuses, as unsupported, a stream of one of those
    four line codes with ``inverted="true"`` or, for a fixed frame
    stream, an ``AutoInvert`` (``--resolve-open invert-target:reject``);
    for ``NRZL`` and ``BiPhaseL``, whose bit is a level, the readings
    agree. Under ``invert-target:levels``, both invert each level before
    it is decoded, and an ``InvertAlgorithm`` is given each level in
    place of its inversion; so for those four line codes ``AutoInvert``
    can't find a sync pattern that wasn't there before, unless the
    pattern takes in an ``NRZM`` or ``NRZS`` stream's first bit. Under
    ``decoded-bits``, both complement each bit once decoded, and an
    ``InvertAlgorithm`` is given each decoded bit. tcs-xtce 0 inverted
    the levels for ``inverted`` and the bits for ``AutoInvert``, a mix
    neither reading gives, so ``tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``reject``. The ``FrameSpec`` and ``FlagSpec`` of Rust, the
    ``xtce_pk_frame_spec`` and ``xtce_pk_flag_spec`` of C and the
    ``FrameSync`` and ``FlagSync`` of Python carry the reading as
    ``invert_bits``, true for ``decoded-bits``.

    Of the stream's other settings, tcs-xtce starts NRZ-M and NRZ-S at
    level 0, which, where the levels are inverted, is the line's level or
    the level after the inversion as ``--resolve-open start-level`` reads
    it (`undefined 184`_), takes a flag as
    ``flagSizeInBits`` ones with a zero on each side (HDLC's, for 6) and
    removes the bit stuffed after ``flagSizeInBits - 1`` ones, takes a 1
    in the mask as "compare", and counts a frame in bits. A flag of 1 bit
    is rejected (``--resolve-open short-flag:reject``, its only
    resolution): no reasonable reading exists, as a bit stuffed after no
    ones would follow every bit, and XTCE gives no other pattern for the
    flag.

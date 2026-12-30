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

    Of the stream's other settings, each has a ``--resolve-open``
    point of its own, refusing by default, as unsupported, a stream that
    relies on it, and each giving as a reading what tcs-xtce 0 did,
    which ``tcsxtce-0`` and ``all:tcsxtce-0`` give:

    * ``start-level-value``, the level an ``NRZM`` or ``NRZS`` stream's
      first bit is decoded against, which XTCE doesn't give: ``reject``
      refuses every such stream; ``zero`` takes 0, as tcs-xtce 0 did, and
      ``one`` takes 1. The two give the first bit differently. Where the
      levels are inverted, whether the starting level is inverted with
      them is ``--resolve-open start-level``'s (`undefined 184`_). The
      runtimes' stream specs carry the reading as ``start_one``, true for
      ``one``.
    * ``flag-pattern``, a ``VariableFrameStream``'s flag, of which XTCE
      says only that it is a series of ones or zeros kept out of the
      frames by bit insertion: ``reject`` refuses every variable stream;
      ``hdlc`` takes the flag as ``flagSizeInBits`` ones (or zeros) with
      a bit of the other kind on each side, as HDLC's is for 6, and
      removes the bit of the other kind stuffed after
      ``flagSizeInBits - 1`` in a row, as tcs-xtce 0 did. It is the only
      reading besides ``reject``, as no other has been found reasonable:
      XTCE names no other pattern, and the bit-insertion rule it speaks
      of is HDLC's.

    Two of the stream's other settings are not open, and have no point:
    a ``FixedFrameStream``'s ``frameLengthInBits`` counts the frame's data bits whatever its
    ``pcmType``, a Bi-phase stream's too, as every other length in XTCE
    counts data bits and the Element Description's stream example (4.3.6,
    p. 4-156) does; and a 1 in a ``SyncPattern``'s ``mask`` marks a bit
    of the stream that must match the pattern's bit there, a 0 one that
    is ignored, as a bit mask ANDed with the bits it masks does. The mask
    is as long as its ``maskLengthInBits``, or, without one, as its
    hexadecimal digits make it, four bits to a digit (``FFFF00FF`` is 32
    bits), and a mask whose length isn't the pattern's
    ``patternLengthInBits`` is refused as invalid. A mask that holds more
    than its ``maskLengthInBits`` is truncated from the left, as the
    schema says.

    A flag of 1 bit is rejected (``--resolve-open short-flag:reject``,
    its only resolution), before ``flag-pattern`` is read: no reasonable
    reading exists, as a bit stuffed after no ones would follow every
    bit, and XTCE gives no other pattern for the flag.

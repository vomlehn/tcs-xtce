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
    * ``sync-mask-ones``, what a 1 in a ``SyncPattern``'s ``mask``
      means: ``reject`` refuses a sync pattern with a mask; ``compare``
      compares the pattern's bit there, as tcs-xtce 0 did, and
      ``ignore`` leaves it out of the comparison. Under both, the mask
      is truncated from the left as the schema says, and bits of the
      pattern that a shorter ``maskLengthInBits`` doesn't reach are
      compared.
    * ``frame-length-units``, what a ``FixedFrameStream``'s
      ``frameLengthInBits`` counts when its ``pcmType`` is ``BiPhaseL``,
      ``BiPhaseM`` or ``BiPhaseS``, whose bits each take two levels of
      the line: ``reject`` refuses such a stream; ``bits`` counts the
      frame's data bits, as tcs-xtce 0 did, and ``half-bits`` its
      half-bit levels, two to a bit, refusing an odd length, which would
      end the frame in the middle of a bit. Every other length in the
      stream, of the sync pattern and its place, is in data bits under
      both.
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

    A flag of 1 bit is rejected (``--resolve-open short-flag:reject``,
    its only resolution), before ``flag-pattern`` is read: no reasonable
    reading exists, as a bit stuffed after no ones would follow every
    bit, and XTCE gives no other pattern for the flag.

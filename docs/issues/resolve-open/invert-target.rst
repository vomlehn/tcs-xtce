* - ``invert-target``
  - ``reject``
  - A stream whose ``pcmType`` is ``NRZM``, ``NRZS``, ``BiPhaseM`` or
    ``BiPhaseS``, with ``inverted="true"`` or, for a fixed frame
    stream, an ``AutoInvert``, is refused as unsupported, as XTCE
    doesn't say whether inverting a stream inverts its levels or its
    decoded bits, which differ for those line codes (`undefined 29`_).
    tcs-xtce 0 inverted the levels for ``inverted`` and the bits for
    ``AutoInvert``, a mix neither reading gives, so ``tcsxtce-0``
    takes ``reject``.
* -
  - ``levels``
  - ``inverted`` and ``AutoInvert`` invert each level of the line
    before it is decoded, and an ``InvertAlgorithm`` is given each
    level in place of its inversion. For ``NRZM``, ``NRZS``,
    ``BiPhaseM`` and ``BiPhaseS``, which decode a bit from a change of
    level or none, this changes no bit but the first of an ``NRZM`` or
    ``NRZS`` stream, so ``AutoInvert`` can't find a sync pattern that
    wasn't there before, unless the pattern takes in the stream's first
    bit. Source: ``inverted``'s place beside ``pcmType``, the line
    code, on ``PCMStreamType``.
* -
  - ``decoded-bits``
  - ``inverted`` and ``AutoInvert`` complement each bit once the levels
    are decoded, and an ``InvertAlgorithm`` is given each decoded bit
    in place of its complement. Source: ``AutoInvertType``'s note, which
    inverts "the incoming data" in order to "look for frame sync", which
    inverting the levels of those four codes can't help.

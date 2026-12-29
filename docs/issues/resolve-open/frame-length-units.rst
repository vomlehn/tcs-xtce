* - ``frame-length-units``
  - ``reject``
  - A ``FixedFrameStream`` whose ``pcmType`` is ``BiPhaseL``,
    ``BiPhaseM`` or ``BiPhaseS`` is refused as unsupported, as XTCE
    doesn't say whether its ``frameLengthInBits`` counts data bits or
    half-bit levels of the line (`undefined 29`_). tcs-xtce 0 counted
    data bits, so ``tcsxtce-0`` takes ``bits``.
* -
  - ``bits``
  - ``frameLengthInBits`` counts the frame's data bits. Source: tcs-xtce
    0, which read it so, and the other lengths of a stream, which count
    data bits.
* -
  - ``half-bits``
  - ``frameLengthInBits`` counts the frame's half-bit levels, two to
    each data bit; an odd length is refused, as the frame would end in
    the middle of a bit. Source: the bits on the line, which for a
    bi-phase code are its half bits.

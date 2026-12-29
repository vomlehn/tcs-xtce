* - ``flag-pattern``
  - ``reject``
  - A ``VariableFrameStream`` is refused as unsupported, as XTCE gives
    its flag only as a series of ones or zeros kept out of the frames by
    bit insertion, without the flag's whole pattern or which bits are
    inserted (`undefined 29`_). tcs-xtce 0 read it as ``hdlc`` does, so
    ``tcsxtce-0`` takes ``hdlc``.
* -
  - ``hdlc``
  - The flag is ``flagSizeInBits`` ones (or zeros) with a bit of the
    other kind on each side, and a bit of the other kind stuffed after
    ``flagSizeInBits - 1`` in a row in a frame is removed. It is the
    only reading besides ``reject``, as no other has been found
    reasonable (see `reading-undefined-29`_). Source: HDLC's flag and
    bit stuffing (ISO/IEC 13239, "High-level data link control (HDLC)
    procedures"), which XTCE's six-bit default and its "zero or one bit
    insertion" follow, and tcs-xtce 0, which read it so.

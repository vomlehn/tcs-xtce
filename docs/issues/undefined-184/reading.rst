184. .. _reading-undefined-184:

     **Whether inverting a stream inverts its starting level**
     (`undefined 184`_). tcs-xtce decodes an NRZ-M or NRZ-S stream's
     first bit against a starting level of 0 (`reading-undefined-29`_).
     Where the stream's levels are inverted, by its ``inverted`` or its
     ``AutoInvert`` under ``--resolve-open invert-target:levels``, by
     default tcs-xtce refuses the stream as unsupported
     (``--resolve-open start-level:reject``), as the readings give its
     first bit differently. Under ``start-level:before-inversion``, the
     starting level is 0 as the line gives it, inverted with the other
     levels, so inverting the levels changes no bit of the stream;
     ``AutoInvert``'s ``InvertAlgorithm`` is given the starting level too.
     Under ``after-inversion``, it is 0 once the levels are inverted, so
     inverting them changes the stream's first bit, and no other.
     tcs-xtce 0 read ``inverted`` so, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` give ``after-inversion``; but they also give
     ``invert-target:reject``, which refuses such a stream first. Under
     ``invert-target:decoded-bits`` no level is inverted, and the point
     doesn't arise. The ``FrameSpec`` and ``FlagSpec`` of Rust, the
     ``xtce_pk_frame_spec`` and ``xtce_pk_flag_spec`` of C and the
     ``FrameSync`` and ``FlagSync`` of Python carry the reading as
     ``invert_start``, true for ``before-inversion``.

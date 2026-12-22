114. .. _reading-ambiguous-114:

     **What** ``badFramesToAutoInvert`` **counts** (`ambiguous 114`_).
     The schema's note on ``AutoInvert`` speaks of searching "for some
     number of bits" (XTCE 1.3 schema, line 2934), while
     ``badFramesToAutoInvert``, 1024 by default, counts frames. By
     default tcs-xtce refuses a fixed frame stream with an
     ``AutoInvert`` as unsupported (``--resolve-open
     auto-invert-count:reject``). Under
     ``auto-invert-count:bits-searched``, tcs-xtce 0's reading, Search
     inverts the bits after ``badFramesToAutoInvert`` frames' worth of
     bits without finding the sync pattern; under ``failed-verify``,
     after that many failed attempts to verify a pattern Search found,
     counted since the stream last locked or was inverted.

     Nor does XTCE say whether losing the lock undoes the inversion, so
     the same stream is refused as well by default (``--resolve-open
     auto-invert-lock-loss:reject``). Under
     ``auto-invert-lock-loss:keep``, tcs-xtce 0's reading, the next
     search goes on with the bits inverted; under ``revert``, the bits
     are taken as they come again. ``tcsxtce-0`` and ``all:tcsxtce-0``
     give ``bits-searched`` and ``keep``. The readings are tcs-xtce's
     own, applied alike in the generated Rust, C and Python and in the
     run-time codec: the ``FrameSpec`` of Rust, ``xtce_pk_frame_spec`` of
     C and ``FrameSync`` of Python carry them as ``invert_after``,
     ``invert_fails`` and ``invert_revert``.

193. .. _reading-undefined-193:

     **A** ``checkToLockGoodFrames`` **of 0** (`undefined 193`_). By
     default tcs-xtce refuses, as unsupported, a fixed frame stream whose
     ``SyncStrategy`` gives ``checkToLockGoodFrames="0"``
     (``--resolve-open check-zero:reject``). Under
     ``check-zero:relock-at-once`` a missed marker takes a locked stream
     to Check, which goes back to Lock at once, at the time of the miss,
     so that the lock is never lost; under ``search-at-once`` Check goes
     on to Search at once, which looks again from the bit after the last
     marker found. The missed marker's frame isn't given under either.
     tcs-xtce 0 read 0 as 1, which no reading gives, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse it too. The readings are applied alike in
     the generated Rust, C and Python and in the run-time codec: the
     ``FrameSpec`` of Rust, ``xtce_pk_frame_spec`` of C and ``FrameSync``
     of Python carry them as ``check_relock``.

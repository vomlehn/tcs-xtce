10. .. _reading-ambiguous-10:

    **The Verify and Check states** (`ambiguous 10`_). The schema's
    ``SyncStrategyType`` has the state machine stay in Verify "until a
    specified number of successive good sync markers are found" (XTCE 1.3
    schema, line 3076), ``verifyToLockGoodFrames``, 4 by default, but
    doesn't say whether the marker Search found is one of them, or what a
    missed marker in Verify does. Every reading tcs-xtce offers counts
    only the good markers Verify finds after the one Search found (the
    user, 2026-12-30, Q-frames-1), so that a ``verifyToLockGoodFrames``
    of 1 locks on the second marker and one of 0 on the first, and sends
    a miss in Verify back to Search (2026-12-22, Q254), so that the
    readings differ only in Check. tcs-xtce 0 counted the marker Search
    found as the first of Verify's, so locked one frame sooner.

    The schema's ``SyncStrategyType`` has Check go back to Lock "if the
    next sync marker is where it's expected within a specified number of
    frames" (XTCE 1.3 schema, line 3076): one good marker within
    ``checkToLockGoodFrames`` frames, while the attribute's name reads as
    that many good frames. The two agree where ``checkToLockGoodFrames``
    is 1, its default. Under ``--resolve-open sync-check:consecutive``,
    tcs-xtce 0's reading, tcs-xtce's own, which follows the attribute's
    name, Check needs ``checkToLockGoodFrames`` good markers in a row, and
    a miss sends it back to Search. Verify, too, needs good markers in a
    row after the one Search found; and a miss in Verify sends it back to
    Search, which looks again from the bit after that marker. Under
    ``sync-check:within-frames``, the annotation's reading, Check goes
    back to Lock at the first good marker in the
    ``checkToLockGoodFrames`` frames after the miss that took the stream
    there, and on to Search once that many frames have passed without
    one, looking again from the bit after the last marker found; Verify
    is counted as under ``consecutive``. The readings are applied alike
    in the generated Rust, C and Python and in the run-time codec: the
    ``FrameSpec`` of Rust, ``xtce_pk_frame_spec`` of C and ``FrameSync``
    of Python carry them as ``check_within``.

    By default tcs-xtce refuses as unsupported a fixed frame stream's
    ``SyncStrategy`` with a ``checkToLockGoodFrames`` above 1, where the
    readings differ (``--resolve-open sync-check:reject``; the user,
    2026-12-23, Q282); the reading of tcs-xtce 0 is
    ``sync-check:consecutive``, which ``sync-check:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

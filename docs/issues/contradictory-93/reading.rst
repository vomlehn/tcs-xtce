93. .. _reading-contradictory-93:

    ``verificationProgressPercentage`` **with** ``queued``
    (`contradictory 93`_). tcs-xtce refuses, as unsupported, a
    meta-command whose ``Interlock``, its own or inherited, has a
    ``verificationProgressPercentage`` with ``verificationToWaitFor``
    ``queued`` (``--resolve-open interlock-progress-queued:reject``, its
    only resolution), naming the meta-command: no reasonable reading
    exists (the user, 2026-12-22), as a command in the queue has no
    progress for the percentage to be measured against. tcs-xtce 0 took
    it as given, which no reading gives, so ``tcsxtce-0`` and
    ``all:tcsxtce-0`` refuse it too. With ``--skip-unsupported`` the
    meta-command is left out.

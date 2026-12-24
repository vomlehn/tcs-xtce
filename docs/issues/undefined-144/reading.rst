144. .. _reading-undefined-144:

     **A** ``CheckWindow`` **without** ``timeToStartChecking``
     (`undefined 144`_). By default tcs-xtce refuses, as unsupported, a
     meta-command with a verifier, its own or a base's, whose
     ``CheckWindow`` has no ``timeToStartChecking`` (``--resolve-open
     check-window-start:reject``). ``check-window-start:window-origin``
     starts checking at the window's origin, the time its
     ``timeWindowIsRelativeTo`` names: ``Mission::verifiers`` gives the
     window's start as ``PT0S``, as though it were written, so that an
     application needs no reading of its own, and the C and Python
     bridges give the same. Yamcs reads it so: its verifier starts
     checking at once where a window has no start (Yamcs's
     ``CommandVerificationHandler.scheduleVerifier``).

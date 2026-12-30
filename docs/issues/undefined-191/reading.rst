191. .. _reading-undefined-191:

     **A periodic trigger's rate that isn't a finite number above 0**
     (`undefined 191`_). tcs-xtce refuses, as unsupported, an algorithm
     whose ``OnPeriodicRateTrigger`` has a ``fireRateInSeconds`` of 0, a
     negative one, ``NaN`` or ``INF`` (``--resolve-open
     periodic-rate-value:reject``, its only resolution), naming the
     algorithm and the rate: no reasonable reading exists (the user,
     2026-12-22), as a period of 0 would run the algorithm without end at
     one instant, a negative period or ``NaN`` names no time at which to
     run it, and ``INF``, read as never running, would only restate an
     algorithm without the trigger. The refusal holds though tcs-xtce
     never runs an algorithm on a timer, a processor's work, as the
     document says nothing a processor could follow. tcs-xtce 0 ignored
     periodic triggers, which no reading gives, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse it too. With ``--skip-unsupported`` the
     algorithm is left out.

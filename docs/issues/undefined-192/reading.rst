192. .. _reading-undefined-192:

     **A container's rate whose** ``minimumValue`` **is above its**
     ``maximumValue`` (`undefined 192`_). tcs-xtce refuses, as
     unsupported, a container, telemetry or command, whose
     ``DefaultRateInStream`` or any ``RateInStream`` has a
     ``minimumValue`` above its ``maximumValue`` (``--resolve-open
     rate-bounds-order:reject``, its only resolution), naming the
     container: no reasonable reading exists (the user, 2026-12-22), as
     every rate would be both too low and too high, and which bound is
     wrong can't be told. tcs-xtce reads the rates for nothing else (see
     Ignored, without a warning, under `Not planned`_). tcs-xtce 0
     ignored them, which no reading gives, so ``tcsxtce-0`` and
     ``all:tcsxtce-0`` refuse it too. With ``--skip-unsupported`` the
     container is left out.

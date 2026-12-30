.. _undefined 121:

Undefined 121: How a window closing or a FailedVerifier ends verification
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A command's verifiers watch telemetry after it is sent, each through a
``CheckWindow`` that says when checking starts and stops. Two endings are left
unsaid. First, a window may close without its verifier passing: nothing says
whether that fails the command, times out only that stage while later stages
are still watched, or drops the stages after it. Second, a ``FailedVerifier``
may pass, saying the command failed: nothing says whether the other verifiers
then stop or go on.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CommandVerifierType`` (line 1890), whose annotation says
  only that the window is the time in which verification "must test true to
  pass"; ``CheckWindowType`` (line 2146); ``FailedVerifierType`` (line 2216),
  whose annotation says only that it "indicates that the command failed".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 1831, 2082 and 2152.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``CommandVerifierType`` (line 1308) and the
  ``FailedVerifier`` element (line 1171).
* 660.1-G-2: 4.4.5.3.6.9, "CheckWindow Element", p. 4-177, which describes the
  window's attributes and not what its closing does.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, are
``--resolve-open end-on-timeout`` and ``--resolve-open failed-verifier-end``.
See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-121>`__.

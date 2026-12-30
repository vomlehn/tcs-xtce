.. _undefined 190:

Undefined 190: A verifier's custom algorithm that can't answer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A command's verifier may test the telemetry with a ``CustomAlgorithm``, a
function the program supplies. A stage is reached when its test comes out true
within its window. The function may be unable to answer for the inputs it is
given, such as an input outside the range it was written for. Nothing says what
becomes of the stage then: whether it fails, waits for a later answer, or ends
with no outcome, nor whether a ``FailedVerifier`` that can't answer fails the
command.

Locations:

* XTCE 1.3 specification: 6.1.3.2.8, which defines a verifier as a check that
  gives positive indication of a stage, and says nothing of a check that gives
  no answer.
* XTCE 1.3 schema: ``CommandVerifierType`` (line 1890), whose annotation says
  the verification "must test true to pass"; its ``CustomAlgorithm`` (line
  1915); ``FailedVerifierType`` (line 2216).
* XTCE 1.2 schema: the same, ``CommandVerifierType`` (line 1831) and
  ``FailedVerifierType`` (line 2152).
* 660.1-G-2: 4.4.5.3.6.6, p. 4-176, which names ``CustomAlgorithm`` as a
  verifier, and 3.4.3.5, which describes custom algorithms; neither covers one
  that gives no answer.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open verifier-no-answer``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-190>`__.

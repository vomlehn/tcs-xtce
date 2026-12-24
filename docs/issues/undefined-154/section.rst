.. _undefined 154:

Undefined 154: When a parameter to set at the failed stage is set
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterToSet`` is set once the command reaches the stage of
verification its ``setOnVerification`` names, and ``failed`` is one of the
stages that attribute may name. Nothing in XTCE says when the failed
stage is reached. A ``FailedVerifier`` tells when its condition shows
that the command has failed, but a command's verification may also end
in failure in other ways, such as a verifier whose ``CheckWindow``
closes before its condition holds, and XTCE doesn't say whether that
fails the command either. The failed stage can be read as reached only
when the ``FailedVerifier`` passes, or whenever the command's
verification ends in failure, for whatever cause. The schema's
annotation of ``ParameterToSetType`` adds to the doubt: it says the
parameter is set after the command has been verified, all its
verifications having passed, which can never be so of a command that
failed.

Every ``ParameterToSet`` at ``failed`` reaches this point. One on a
command with no ``FailedVerifier`` reaches `undefined 155`_ as well.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.9,
  "ParameterToSetList", p. 15, says a parameter is set once the command
  reaches a state its verifiers determine.
* XTCE 1.3 schema: ``ParameterToSetType`` (line 2253), its annotation
  and its ``setOnVerification`` (line 2272); ``VerifierEnumerationType``
  (line 2404), with ``failed``; ``FailedVerifier`` (line 2460).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.9, p. 15.
* XTCE 1.2 schema: the same; ``setOnVerification`` (line 2208), the
  ``VerifierSet`` from line 2342.
* XTCE 1.1 specification: not addressed; 7.1.3.2.6 to 7.1.3.2.8,
  pp. 16-17.
* XTCE 1.1 schema: the same; ``setOnVerification`` (line 1206), the
  ``VerifierSet`` from line 1087.
* 660.1-G-2: 4.4.5.3.7, "ParameterToSetList Element", p. 4-178, which
  says a parameter is set once the ``setOnVerification`` level is
  reached, and nothing of what reaches ``failed``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 154 in the manual
<tcs-xtce.html#reading-undefined-154>`__.

A reading to come: ``any-failure``, the parameter set whenever the
command's verification ends in failure, a stage that timed out and
failed it included. It rests on a reading of when a stage that times out
fails the command, a point tcs-xtce doesn't list yet, and comes with it.

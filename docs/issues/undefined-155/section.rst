.. _undefined 155:

Undefined 155: A parameter to set at failed with no ``FailedVerifier``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterToSet`` whose ``setOnVerification`` is ``failed`` may be
given on a meta-command that has no ``FailedVerifier``, its own or a
base's, as every verifier is optional. Where a command lacks the
verifier of the stage a parameter is set at, the Element Description
(4.4.5.3.7, p. 4-178) takes that stage to have been reached, the command
to have completed successfully, and says the same holds for any other
``setOnVerification`` value. Read for ``failed``, that sets the
parameter on every such command, as though it had failed, while the same
command is taken to complete: the Element Description contradicts itself
here, and the specification and the schemas say nothing of the case. So
the parameter may be read as never set for want of the verifier, or as
set, as the Element Description's text reads, at the command's release,
the earliest stage, and then only once: not again if the command then
fails.

`Incomplete 12`_, where the Element Description settles when a stage
that no verifier checks is reached, doesn't cover the failed stage,
which isn't a step in the order the other stages follow. A parameter to
set at ``failed`` reaches `undefined 154`_ first, whatever its
command's verifiers.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.8 and 6.1.3.2.9,
  p. 15, describe the verifiers and the parameters to set.
* XTCE 1.3 schema: ``VerifierSetType``, whose ``FailedVerifier`` is
  optional (line 2460); ``ParameterToSetType``'s ``setOnVerification``
  (line 2272).
* XTCE 1.2 specification: not addressed; as XTCE 1.3, p. 15.
* XTCE 1.2 schema: the same, the ``VerifierSet`` from line 2342 and
  line 2208.
* XTCE 1.1 specification: not addressed; 7.1.3.2.6 to 7.1.3.2.8,
  pp. 16-17.
* XTCE 1.1 schema: the same, the ``VerifierSet`` from line 1087 and
  line 1206.
* 660.1-G-2: 4.4.5.3.7, "ParameterToSetList Element", p. 4-178, which
  takes the stage of a missing verifier to be reached, for every
  ``setOnVerification`` value.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 155 in the manual
<tcs-xtce.html#reading-undefined-155>`__.

Why an option, though the Element Description addresses the point: read
for ``failed``, its text contradicts its own assumption that the same
command completes, so it doesn't settle the point (`where the Element
Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). A
proposal that the Element Description's assumption leave out the failed
stage is to go to the XTCE committee.

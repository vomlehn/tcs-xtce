.. _undefined 157:

Undefined 157: A wait for a stage whose every verifier leaves out the values sent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``Interlock`` holds back the next command until this one reaches the
stage its ``verificationToWaitFor`` names, and an alarm suspension
starts when the command reaches the stage its ``verifierToTriggerOn``
names, and a ``ParameterToSet`` is made when the command reaches the
stage its ``setOnVerification`` names. In XTCE 1.3 a command verifier
may have an ``ArgumentRestrictionList``, the argument values for which
its check is made. Where a verifier with such a list is counted as present whatever
the values a command is sent with -- one reading of `undefined 156`_ --
a command sent with values that every verifier of the stage leaves out
has verifiers of that stage, none of which checks anything. Nothing
says what the wait then does, or whether the parameter is set: whether
the stage is never reached, the wait ending, as a failure, only when
the verifier's check window closes, and the parameter never set; or
whether the stage is taken as reached when that window closes, the wait
released and the parameter set then.

This is a point of how a commanding system processes the command, not
of how the document's structure is read; a tool that reads the
document can still refuse a document where the point can arise, or
report for each wait which reading applies.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.8, "Verifiers", p. 15,
  describes the verifiers without their ``ArgumentRestrictionList``.
* XTCE 1.3 schema: ``CommandVerifierType`` (line 1890), its
  ``ArgumentRestrictionList`` (line 1941) and that element's annotation,
  which says only that without the list the check applies to every
  instance of the command; ``CheckWindowType`` (line 2146), its
  ``timeToStopChecking`` (line 2151); ``InterlockType`` (line 2228) and
  its ``verificationToWaitFor``; ``ParameterToSuspendAlarmsOnType`` (line
  2288) and its ``verifierToTriggerOn``; ``ParameterToSetType`` (line
  2253) and its ``setOnVerification`` (line 2272); ``VerifierSetType``
  (line 2420). None says what a wait for a stage does, or whether a
  parameter to set at it is set, when no verifier of it checks the
  values sent.
* XTCE 1.2 specification and schema: no ``ArgumentRestrictionList`` on a
  verifier, so the point doesn't arise.
* XTCE 1.1 specification and schema: the same.
* 660.1-G-2: not addressed; 4.4.5.3.6, "VerifierSet Element",
  pp. 4-174 to 4-177, describes the verifiers of the XTCE 1.2 schema,
  which have no ``ArgumentRestrictionList``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema, where the point
  doesn't arise.

tcs-xtce's reading: `undefined 157 in the manual
<tcs-xtce.html#reading-undefined-157>`__, ``--resolve-open
restricted-stage-empty``, with the resolutions ``reject``, the default,
``never-reached`` and ``released-at-timeout`` (the user, 2026-12-25;
extended to a ``ParameterToSet`` 2026-12-31, Q-asv-2).
``never-reached`` and ``released-at-timeout`` are refused as not
implemented until tcs-xtce's report of a meta-command's ``Interlock``,
alarm suspensions and parameters to set has a field, carried through the
C, C++ and Python bridges, saying how such a wait ends, or whether the
parameter is set; that field is not designed yet. Until then such a
document is refused under every option, ``all:tcsxtce-0`` included.

Text to add, for a committee proposal: the annotations of
``InterlockType``'s ``verificationToWaitFor`` and
``ParameterToSuspendAlarmsOnType``'s ``verifierToTriggerOn`` should say
what the wait does, and that of ``ParameterToSetType``'s
``setOnVerification`` whether the parameter is set, when the command is
sent with argument values that every verifier of the stage leaves out
by its ``ArgumentRestrictionList``: the stage never reached, the wait
ending as a failure when the verifier's check window closes and the
parameter not set, or the stage taken as reached then. Settling `undefined
156`_ so that such a verifier is absent for those values would settle this
point too, the rules for a stage with no verifier then applying.

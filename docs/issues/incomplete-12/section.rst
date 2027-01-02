.. _incomplete 12:

Incomplete 12: When a stage that no verifier checks is reached
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Three things of a meta-command wait for a stage in the verification of
the command: a ``ParameterToSet`` is set at its ``setOnVerification``
(``complete`` by default), its ``Interlock`` holds back the next command
until its ``verificationToWaitFor`` (``complete`` by default), and an
alarm suspension starts at its ``verifierToTriggerOn`` (``release`` by
default). Each names one of ``VerifierEnumerationType``'s values. Every
stage but ``release`` has a verifier in the ``VerifierSet`` that tells
when it is reached, but each of those verifiers is optional, as is the
``VerifierSet`` itself. The specification and the schemas say what each
verifier checks, and nothing of when, or whether, a stage is reached
that no verifier checks.

The Element Description speaks of the point for a parameter to set:
where no ``CompleteVerifier`` is given, the command is taken to have
completed successfully, and "The same would be true for any other
specified setOnVerification value". It doesn't say when such a stage is
reached; ``assumed`` takes it to be reached when the stage before it
is, as nothing else marks it. For an alarm suspension it says only that a
command with no verifiers at all is taken to have been released, which
is the default stage and one no verifier checks. For an ``Interlock`` it
says nothing of a stage no verifier checks, even for a command with no
verifiers at all; it says only that the ``Interlock`` "is tied to a
verifier" (4.4.5.3.5.5). tcs-xtce follows the Element Description, with
no option, where it settles the point: for a parameter to set of a
command with no verifiers at all, which it takes to have completed, and
so to have reached every stage from release, and for an alarm
suspension of one, which it takes to have been released.

For a parameter to set at ``complete`` of a command with some
verifiers but no ``CompleteVerifier``, the XTCE 1.3 schema says when:
``ParameterToSetType``'s annotation (line 2255) has the parameter set
"after the command has been verified (all verifications have
passed)", and ``setOnVerification``'s (line 2274) says that by default
it is set when the command's verifications are all complete. With the
Element Description's 4.4.5.3.7, which takes the stage as completed
whether the command has other verifiers or none, that settles the case:
the parameter is set once all the command's verifiers have passed.
tcs-xtce follows it with no option (the user, 2026-12-31, Q-dp-3).
The annotation's "all verifications have passed" doesn't fit a stage
before ``complete``, which may come before later verifications pass.

For an ``Interlock``, of a command with verifiers or without, and for
an alarm suspension, or a parameter to set at a stage other than
``complete``, of a command with some verifiers, where no document says
when a stage with no verifier is reached, ``--resolve-open
stage-without-verifier`` chooses (the user, 2026-12-27, for a parameter
to set). So it does for a parameter to set, an ``Interlock`` or an
alarm suspension waiting for ``complete`` of a command whose only
verifiers are ``FailedVerifier`` elements, which no verifier marks a
stage in the order for, where one more reading takes the stage as
reached once every ``FailedVerifier``'s check window has closed without
firing (the user, 2027-01-01, Q-dp-15 and Q-dp-24).

A ``failed`` stage where no ``FailedVerifier`` is given isn't covered
here: ``failed`` isn't a step in the order the other stages follow, and
a command reaches it in place of the stages after it. For a parameter to
set at ``failed``, `undefined 154`_ and `undefined 155`_ cover it.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.7, 6.1.3.2.8 and
  6.1.3.2.9, p. 15, describe the Interlock, the verifiers and the
  parameters to set.
* XTCE 1.3 schema: ``VerifierSetType``, whose verifiers are each
  optional (line 2420 on); ``InterlockType``'s ``verificationToWaitFor``
  (line 2237); ``ParameterToSetType``'s ``setOnVerification`` (line
  2272), and its annotation (line 2274), which says that by default the
  parameter is set once the command's verifications are all complete;
  ``ParameterToSetType``'s annotation (line 2255), which sets it "after
  the command has been verified (all verifications have passed)";
  ``ParameterToSuspendAlarmsOn``'s ``verifierToTriggerOn`` (line
  2295).
* XTCE 1.2 specification: not addressed; as XTCE 1.3, p. 15.
* XTCE 1.2 schema: the same, lines 2342 on, 2173, 2208 and 2231.
* XTCE 1.1 specification: not addressed; 7.1.3.2.6 to 7.1.3.2.8,
  pp. 16-17.
* XTCE 1.1 schema: the same, lines 1087 on, 1074, 1206 and 1228.
* 660.1-G-2: 4.4.5.3.7, "ParameterToSetList Element", p. 4-178, as
  quoted, settles whether the stage of a parameter to set is reached,
  for a command with other verifiers or none; 4.4.5.3.8,
  "ParametersToSuspendAlarmsOnSet Element", p. 4-179, for a suspension
  at ``release`` only; 4.4.5.3.5.3, "verificationToWaitFor Attribute",
  p. 4-174, not addressed; 4.4.5.3.5.5, "suspendable Attribute",
  p. 4-174, says the ``Interlock`` "is tied to a verifier", and its
  example gives one of the stage it waits for.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 12 in the manual
<tcs-xtce.html#reading-incomplete-12>`__.

Why no option for a parameter to set or a suspension of a command with
no verifiers: the specification and the schemas leave the point open,
and the Element Description settles it, so tcs-xtce follows it
(`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). Why
no option for a parameter to set at ``complete`` of a command with
some verifiers: the schema's two annotations say when, and the Element
Description that the stage is reached, as above. Why
an option for an ``Interlock`` of a command with no verifiers, though
the Element Description takes such a command to have been released: it
says so of an alarm suspension, not of an ``Interlock``, which it ties
to a verifier, and so leaves the point open; the default refuses it,
and ``assumed`` reads it by analogy with 4.4.5.3.7 and 4.4.5.3.8, the
``Interlock`` released when the command is (the user, 2026-12-25). For
an ``Interlock``, an alarm suspension or a parameter to set at a stage
other than ``complete`` of a command with some verifiers,
``--resolve-open stage-without-verifier`` chooses too: for such a
parameter to set the Element Description takes the stage as completed
but doesn't say when, and the XTCE 1.3 schema's annotation of
``ParameterToSetType`` (line 2255), which has the parameter set once
"all verifications have passed", conflicts with taking it when the
stage before it is reached, as later verifications may not have passed
by then.

Text to add, for a committee proposal: the annotation of
``InterlockType``'s ``verificationToWaitFor`` should say when an
``Interlock`` is released whose stage no verifier of the command
checks, and in particular for a command with no verifiers at all; that
of ``ParameterToSetType``'s ``setOnVerification``, when a parameter is
set whose stage, other than ``complete``, no verifier of a command with
other verifiers checks, and that for ``complete`` it is once every
other verifier has passed.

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
suspension of one, which it takes to have been released. For
an ``Interlock``, of a command with verifiers or without, and for an
alarm suspension or a parameter to set of a command with some
verifiers, where the Element Description doesn't say when a stage with
no verifier is reached, ``--resolve-open stage-without-verifier``
chooses (the user, 2026-12-27, for a parameter to set).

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
  2272); ``ParameterToSuspendAlarmsOn``'s ``verifierToTriggerOn`` (line
  2295).
* XTCE 1.2 specification: not addressed; as XTCE 1.3, p. 15.
* XTCE 1.2 schema: the same, lines 2342 on, 2173, 2208 and 2231.
* XTCE 1.1 specification: not addressed; 7.1.3.2.6 to 7.1.3.2.8,
  pp. 16-17.
* XTCE 1.1 schema: the same, lines 1087 on, 1074, 1206 and 1228.
* 660.1-G-2: 4.4.5.3.7, "ParameterToSetList Element", p. 4-178, as
  quoted, settles it for a parameter to set; 4.4.5.3.8,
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
an option for an ``Interlock`` of a command with no verifiers, though
the Element Description takes such a command to have been released: it
says so of an alarm suspension, not of an ``Interlock``, which it ties
to a verifier, and so leaves the point open; the default refuses it,
and ``assumed`` reads it by analogy with 4.4.5.3.7 and 4.4.5.3.8, the
``Interlock`` released when the command is (the user, 2026-12-25). For
an ``Interlock``, an alarm suspension or a parameter to set of a
command with some verifiers, ``--resolve-open stage-without-verifier``
chooses too: for a parameter to set the Element Description takes the
stage as completed but doesn't say when, and the XTCE 1.3 schema's
annotation of ``ParameterToSetType`` (line 2255), which has the
parameter set "after the command has been verified", doesn't say
either.

Text to add, for a committee proposal: the annotation of
``InterlockType``'s ``verificationToWaitFor`` should say when an
``Interlock`` is released whose stage no verifier of the command
checks, and in particular for a command with no verifiers at all; that
of ``ParameterToSetType``'s ``setOnVerification``, when a parameter is
set whose stage no verifier of a command with other verifiers checks.

.. _undefined 156:

Undefined 156: Whether a command has a verifier its argument values leave out
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.3 a command verifier may have an ``ArgumentRestrictionList``,
the argument values for which its check is made; the schema's annotation
says that without one the check "applies to all instances of the
command". Nothing says whether a command sent with argument values the
list leaves out has that verifier at all. Two other points turn on
whether a command has a verifier, and so turn on this one too:

* `Incomplete 12`_: whether an ``Interlock`` or an alarm suspension
  waits for, or a ``ParameterToSet`` is made at, a stage that has a
  verifier, or one that no verifier checks, which is taken as reached
  when the stage before it is.
* `Undefined 154`_ and `undefined 155`_: whether a parameter to set at
  ``failed`` is on a command that has a ``FailedVerifier``, or on one
  that has none.

So a verifier whose list leaves out the values a command is sent with
may be read as present, the stage it checks then never reached as it
says, as it makes no check; or as absent for those values, the rules for
a missing verifier then applying to them.

What happens under the first reading to an ``Interlock`` or an alarm
suspension waiting for, or a parameter to set at, a stage whose only
verifier makes no check for the values sent is a further point, about how a
commanding system processes the command rather than how the document is
read: `undefined 157`_.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.8, "Verifiers", p. 15,
  describes the verifiers without their ``ArgumentRestrictionList``.
* XTCE 1.3 schema: ``CommandVerifierType`` (line 1890), its
  ``ArgumentRestrictionList`` (line 1941) and that element's annotation;
  ``VerifierSetType`` (line 2420); ``InterlockType`` (line 2228);
  ``ParameterToSuspendAlarmsOnType`` (line 2288); ``ParameterToSetType``
  (line 2253).
* XTCE 1.2 specification and schema: no ``ArgumentRestrictionList`` on a
  verifier, so the point doesn't arise.
* XTCE 1.1 specification and schema: the same.
* 660.1-G-2: not addressed; 4.4.5.3.6, "VerifierSet Element",
  pp. 4-174 to 4-177, describes the verifiers of the XTCE 1.2 schema,
  which have no ``ArgumentRestrictionList``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema, where the point
  doesn't arise.

tcs-xtce's reading: `undefined 156 in the manual
<tcs-xtce.html#reading-undefined-156>`__.

A reading to come: ``per-values``, the verifier counted as absent for
the argument values its list leaves out, the rules of incomplete 12 and
undefined 155 then applying to those values: an ``Interlock`` waiting
for a stage that the values sent leave with no verifier is refused
under ``stage-without-verifier:reject``, and under ``assumed`` is
released when the stage before it is reached. It waits for a way to
report a result that depends on the values a command is sent with,
which tcs-xtce's reports, made when the document is read, can't give
yet: a ``failed_when`` that says when a parameter to set at ``failed``
is made both for the values the list takes and for those it leaves out
(a further value of ``failed_when``, or a second field), and a flag on
each verifier saying whether it counts as absent for the values its
list leaves out, both carried through the C, C++ and Python bridges.

Text to add, for a committee proposal: the schema's annotation of a
command verifier's ``ArgumentRestrictionList`` should say whether a
command sent with argument values the list leaves out has the verifier,
its stage then reached as the verifier says, or doesn't, the stage then
reached as for a command with no verifier of it. tcs-xtce refuses a
document where the answer matters by default, and counts the verifier
as present on request, until the committee settles it.

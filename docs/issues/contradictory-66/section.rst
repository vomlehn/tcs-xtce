.. _contradictory 66:

Contradictory 66: Inheriting constraints, verifiers and parameters to set
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Table 4-20 says a derived meta-command's
``TransmissionConstraintList``, ``ParameterToSetList`` and
``VerifierSet`` are "prefixed to parent's content", that "Same verifiers
are overridden by the child" and that only "CommandCompletes are
accrued". The schema says the child's constraints and parameters to set
are "Appended" (and that constraints "are checked in order", so the
order matters), and, in XTCE 1.2 and 1.3, that "the "complete" and
"execution" verifier sets are appended". The specification's text adds
only "complete" verifiers and lets the others override, agreeing with
the Element Description on execution verifiers but not on order.

Locations:

* XTCE 1.3 specification: 6.1.3.2.8, "Verifiers", p. 15: "'Complete'
  verifiers are added to the Base MetaCommand 'Complete' verifier list.
  All others will override"; 6.1.3.2.9, "ParameterToSetList", p. 15:
  "appended to the Base Command list".
* XTCE 1.3 schema: ``TransmissionConstraintListType`` (lines 2392 and
  2394): "Appended to the TramsmissionConstraint List of the base
  command. Constraints are checked in order."; ``ParameterToSetListType``
  (lines 2280 and 2282); ``VerifierSetType`` (lines 2420 and 2422).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.8 and 6.1.3.2.9, p. 15.
* XTCE 1.2 schema: the same, lines 2318 and 2320, 2216 and 2218, and
  2342 and 2344.
* XTCE 1.1 specification: 7.1.3.2.7, p. 16, and 7.1.3.2.8, p. 17, the
  same.
* XTCE 1.1 schema: lines 1011 and 1013, 1179 and 1181, and 1087 and 1089
  ("complete" verifiers only); its ``ExecutionVerifier`` (line 1143) is
  single, so there only the order conflicts.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  pp. 4-164 and 4-165.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 66 in the manual
<tcs-xtce.html#reading-contradictory-66>`__.

Why no option: every normative text appends a derived command's verifiers;
on Execution verifiers, where the specification and the schema disagree,
the Element Description sides with the specification.

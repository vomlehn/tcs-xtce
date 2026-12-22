.. _undefined 57:

Undefined 57: Inheriting constraints, an Interlock and alarm suspensions
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schemas say what a derived meta-command does
with a base's arguments, verifiers and parameters to set, but not with
its ``Interlock`` or ``ParametersToSuspendAlarmsOnSet``, and the
specification says nothing of its ``TransmissionConstraintList``. The
schemas' ``TransmissionConstraintListType`` says the derived command's
constraints are "Appended to the TramsmissionConstraint List of the base
command", checked in order; the Element Description says they are
"prefixed to" the base's, the opposite order. Only the Element
Description says the rest: its Interlock "will override" the base's,
which it otherwise inherits; and its alarm suspensions are prefixed to
the base's, one for the same parameter overriding the base's.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.4, 6.1.3.2.6 and
  6.1.3.2.7, p. 15, describe each without inheritance.
* XTCE 1.3 schema: ``TransmissionConstraintListType``'s annotation (line
  2394): "Appended to the TramsmissionConstraint List of the base command.
  Constraints are checked in order."; otherwise not addressed:
  ``MetaCommandType``'s ``TransmissionConstraintList`` (line 2064),
  ``Interlock`` (line 2079) and ``ParametersToSuspendAlarmsOnSet`` (line
  2094).
* XTCE 1.2 specification: not addressed; the same sections, p. 15.
* XTCE 1.2 schema: the same annotation of
  ``TransmissionConstraintListType`` (line 2320); otherwise not
  addressed: lines 2000, 2015 and 2030.
* XTCE 1.1 specification: not addressed; 7.1.3.2.4 to 7.1.3.2.6, p. 17.
* XTCE 1.1 schema: the same annotation, of ``MetaCommandType``'s
  ``TransmissionConstraintList`` (line 1013); otherwise not addressed:
  lines 1064 and 1214.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  pp. 4-164 and 4-165: ``TransmissionConstraintList``, "Child's content
  prefixed to parent's content if present"; ``Interlock``, "Child's
  content will override parent's content if present; otherwise, child
  gets parent's content if specified"; ``ParameterToSuspendAlarmsOnSet``,
  "Child's content prefixed to parent's content if present. If the
  @parameterRef is the same, the child's overrides the parent's."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 57 in the manual
<tcs-xtce.html#reading-undefined-57>`__.

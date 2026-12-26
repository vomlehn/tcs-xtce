.. _undefined 57:

Undefined 57: Inheriting constraints, an Interlock and alarm suspensions
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schemas say what a derived meta-command does
with a base's arguments, verifiers and parameters to set, but not with
its ``Interlock`` or ``ParametersToSuspendAlarmsOnSet``, and the
specification says nothing of its ``TransmissionConstraintList``. Only the
Element Description says how the first two are inherited: its Interlock
"will override" the base's, which it otherwise inherits; and its alarm
suspensions are prefixed to the base's, one for the same parameter
overriding the base's. That settles them. The order of the constraints,
on which the schemas and the Element Description disagree, is now
`contradictory 90`_.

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

Why no option: the specification and the schemas leave how an ``Interlock``
and ``ParametersToSuspendAlarmsOnSet`` are inherited open, and the Element
Description's Table 4-20 settles both (pp. 4-164 and 4-165), so tcs-xtce
follows it (`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__).

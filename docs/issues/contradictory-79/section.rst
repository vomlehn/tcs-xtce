.. _contradictory 79:

Contradictory 79: A condition on a value that comes later
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IncludeCondition`` or a criterion may name a value that comes after it
in the packet. The Element Description says an ``IncludeCondition``
"cannot refer 'forward'" past its entry, yet its own example there
compares a value that comes later; its ``RestrictionCriteria`` refer
"first ... to the entries in that container", which come after its base's,
and its example compares one. Nothing says how a decoder knows such a
value before reading it, or whether it uses an earlier value instead.
Instance 0 is "the current value" or "the first value in a container" in
the schema, and "the last decommutated value" in the Element Description.
A ``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` naming a
value that comes later is not a condition but an input with no value yet
when the calibrator runs: see `undefined 85`_.

A command argument's entry has an ``IncludeCondition`` too, of
``ArgumentMatchCriteriaType``, which may compare an argument whose entry
comes after it in the ``CommandContainer``: a ``Payload`` sent only when a
later ``Mode`` is 2, say. The schema doesn't forbid it, and the Element
Description's rule against referring forward speaks of parameter
instances, with a telemetry container as its example, and says nothing
of arguments. A program building the command gives every argument's value
before encoding starts, so it could test the condition against the value
given; a ground system decoding a received command, to show or check what
was sent, hasn't read the later argument where the condition is, and
nothing says how it would.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (lines 1033 and 1035): "a 0
  value for count means use the current value of the parameter or the first
  value in a container"; ``SequenceEntryType``'s ``IncludeCondition`` (line
  687); ``ArgumentSequenceEntryType``'s ``IncludeCondition`` (line 724), of
  ``ArgumentMatchCriteriaType`` (line 1639), whose comparisons may name an
  argument through ``ArgumentInstanceRefType`` (line 1547).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (lines 996 and
  998) and ``IncludeCondition`` (line 650).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 33, the same
  annotation of ``ParameterInstanceRefType``.
* XTCE 1.1 schema: the same, ``ParameterInstanceRefType`` (lines 674 and
  676) and ``IncludeCondition`` (line 390).
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", p. 3-18: "An instance
  of zero means the last decommutated value of the named Parameter";
  4.3.4.9.3, "RestrictionCriteria Element", p. 4-151: an example whose
  criteria compare ``ID``, an entry of the derived container itself; 5.3.5,
  "In Combination", p. 5-8: "IncludeCondition should be processed first".
  5.8.3, "In RestrictionCriteria", p. 5-29: "ParameterInstanceRefs that
  are unqualified in a container's RestrictionCriteria and have an instance
  of zero first refer to the entries in that container"; and 5.8.4, "In
  IncludeCondition", p. 5-29: "The instance cannot refer 'forward' in the
  container past the point in the EntryList in which the IncludeCondition
  has been defined", though its own example compares ``P2``, which comes
  later.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 79 in the manual
<tcs-xtce.html#reading-contradictory-79>`__.

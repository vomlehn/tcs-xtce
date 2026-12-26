.. _undefined 161:

Undefined 161: A condition on a parameter its packet doesn't carry
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A condition -- an entry's ``IncludeCondition``, a container's
``RestrictionCriteria``, an alarm's ``AlarmConditions`` or
``ContextMatch``, or a parameter's ``ValidityCondition`` -- may compare a
parameter that the packet being decoded doesn't carry: no entry of the
packet, of a container it includes or of a base container holds it. It
may be a parameter of another packet, or one whose type has no encoding,
which no packet can hold. The schema allows such a reference, and the
specification and the schema don't say what the comparison then gives.

For an ``IncludeCondition`` and a ``RestrictionCriteria`` the Green Book
says: an unqualified ``ParameterInstanceRef`` of instance zero in a
``RestrictionCriteria`` refers first to the container's entries, and,
where none matches, to "a conceptual received telemetry table" -- the
parameter's last value received, in any packet -- and may also name a
session variable; the scope of an ``IncludeCondition`` is "similar". It
says nothing of the other conditions.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.3.1, "BaseContainer",
  p. 9, says only that ``RestrictionCriteria`` identify a container's
  subtype, and 6.2.1, "MatchCriteria", p. 16, what the criteria may
  hold.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line
  687), whose annotation says the entry is included only when the
  condition is true; ``BaseContainer``'s ``RestrictionCriteria`` (line
  447); ``ParameterInstanceRefType`` (line 1033), whose annotation says
  an instance of zero is "the current value of the parameter or the
  first value in a container"; the ``ValidityCondition`` (line 1054),
  ``AlarmConditions`` (line 5806) and ``ContextMatch`` (line 5892).
  None says what a reference to a parameter the packet doesn't carry
  gives.
* XTCE 1.2 specification and schema: the same elements, with the same
  annotations (``IncludeCondition``, line 650; ``RestrictionCriteria``,
  line 410; ``ParameterInstanceRefType``, line 996).
* XTCE 1.1 specification and schema: the same (``IncludeCondition``,
  line 390, whose annotation says an entry not included is "treated as
  if it did not exist in the sequence at all"; ``ParameterInstanceRefType``,
  line 674).
* 660.1-G-2: 5.8.3, "In RestrictionCriteria", and 5.8.4, "In
  IncludeCondition", p. 5-29, give the reading above for those two;
  4.3.4.8.10.4, "IncludeCondition Element", p. 4-149, and Figure 5-2,
  "Using IncludeConditions", in 5.5, p. 5-17, say only that the entry is
  included when the condition holds.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 161 in the manual
<tcs-xtce.html#reading-undefined-161>`__.

The ``IncludeCondition`` and the ``RestrictionCriteria`` are settled:
the specification and the schemas leave them open, and the Green Book
defines them, so tcs-xtce follows it (`where the Element Description
settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). It
doesn't support that reading yet, as it keeps no values from one packet
to the next, and refuses such a condition as not supported. An alarm's
``AlarmConditions`` or ``ContextMatch`` and a ``ValidityCondition`` stay
open: ``--resolve-open condition-outside-packet``, with the one
resolution ``reject`` (the user, 2026-12-25), as no known implementation
reads them otherwise. Not covered by this point: a command container's
``IncludeCondition``, which still gets the refusal of a value not
decoded before it, as does a context calibrator's ``ContextMatch`` and a
lookup's criteria; a ``TransmissionConstraint``, a
``ContextSignificance`` and an algorithm's or a custom alarm's inputs
are evaluated against current values by design.

Text to add, for a committee proposal: the annotations of
``IncludeCondition`` and ``RestrictionCriteria`` should say, as the
Green Book's 5.8.3 and 5.8.4 do, that a reference no entry of the
container answers is the parameter's last received value, or a session
variable; and those of ``AlarmConditions``, ``ContextMatch`` and
``ValidityCondition`` should say whether such a reference is allowed,
and what it gives.

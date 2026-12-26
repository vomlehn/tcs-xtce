.. _undefined 168:

Undefined 168: A condition on a parameter its packet doesn't carry
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A condition read as a packet is decoded may compare a parameter that the
packet doesn't carry before the condition: no entry of the packet, of a
container it includes or of a base container holds it. Such a condition
may be an entry's ``IncludeCondition`` (in a telemetry or a command
container), a container's ``RestrictionCriteria``, an alarm's
``AlarmConditions`` or ``ContextMatch``, a parameter's
``ValidityCondition``, a context calibrator's ``ContextMatch``, or a
``DiscreteLookup``'s criteria. The parameter may be one of another
packet, or one whose type has no encoding, which no packet can hold. The
schema allows such a reference, and the specification and the schema
don't say what the comparison then gives.

The Green Book says, for every ``ParameterInstanceRef``, that the value
"may be defined in a conceptual value table or in a container", the
container taking precedence where it holds the parameter, and that an
instance of zero, the default, is the parameter's last recorded value.
Its description of ``AlarmConditions`` reads its example the same way,
and its sections on the scope of names in ``RestrictionCriteria`` and
``IncludeCondition`` say that a reference no entry of the container
answers refers to "a conceptual received telemetry table", or may be a
session variable.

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
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", pp. 3-17 and 3-18,
  for every ``ParameterInstanceRef``: the conceptual value table, the
  container's precedence, and instance zero as the last recorded value;
  4.3.2.3.6, "AlarmConditions", p. 4-56, whose example compares
  "parameter instance zero (last recorded value)"; 5.8.3, "In
  RestrictionCriteria", and 5.8.4, "In IncludeCondition", p. 5-29.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 168 in the manual
<tcs-xtce.html#reading-undefined-168>`__.

The point is settled: the specification and the schemas leave it open,
and the Green Book defines it for every condition, so tcs-xtce follows
it (`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__), with
no ``--resolve-open`` option. Such a document is valid. tcs-xtce doesn't
support the reading yet, as it keeps no values from one packet to the
next, and refuses such a condition as not supported. Not covered by this
point: a ``TransmissionConstraint``, a ``ContextSignificance`` and an
algorithm's or a custom alarm's inputs.

Text to add, for a committee proposal: the annotations of
``ParameterInstanceRefType``, ``IncludeCondition``,
``RestrictionCriteria``, ``AlarmConditions``, ``ContextMatch`` and
``ValidityCondition`` should say, as the Green Book's 3.4.4, 5.8.3 and
5.8.4 do, that a reference no entry of the container answers is the
parameter's last recorded value, from a table of values kept across
packets, or a session variable.

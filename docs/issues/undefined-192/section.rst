.. _undefined 192:

Undefined 192: A ``ValidityCondition`` on a parameter no container holds
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter's ``ValidityCondition``, in its ``ParameterProperties``,
is a condition that must hold for the parameter to be valid. Any
parameter may have one, among them a parameter that no container
holds: one whose values come only from a command's
``ParameterToSet``, from a set made by the system using the
document, or from its ``initialValue``. The Element Description
speaks of the condition as one for the telemetry to be valid, and
its example is of telemetry, a subsystem's status deciding whether
another value means anything. Nothing says whether such a condition
is judged for a value no packet brings, and if it is, when: at each
set of the value, at each set and for the ``initialValue`` too, once
the system starts, or never, the values being neither valid nor
invalid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterPropertiesType`` (line 1044), its
  ``ValidityCondition`` (line 1054), whose annotation says only that
  the condition must be true for the parameter to be valid;
  ``ParameterType``'s ``initialValue`` (line 1104);
  ``ParameterToSetType`` (line 2253).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 1007, 1017, 1067 and 2189.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ParameterPropertiesType`` (line 594), its
  ``ValidityCondition`` (line 604); ``ParameterToSetType`` (line 1381).
* 660.1-G-2: 4.3.3.10, "ValidityCondition Element", p. 4-128, which
  speaks of the conditions for telemetry to be valid, and says nothing
  of a value that comes from no packet.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `undefined 119`_, what a condition that doesn't hold does;
`undefined 129`_, a condition that reads a parameter with no value
yet.

tcs-xtce's reading: `undefined 192 in the manual
<tcs-xtce.html#reading-undefined-192>`__, ``--resolve-open
validity-without-packet``, with the resolutions ``reject``, the
default, ``on-set``, ``on-set-and-initial`` and ``never`` (the user,
2026-12-25). ``on-set`` and ``on-set-and-initial`` are refused as not
implemented: judging a value as it is set is the work of the processor
that sets it.

Text to add, for a committee proposal: the annotation of
``ParameterPropertiesType``'s ``ValidityCondition`` should say whether
the condition is judged for a value that comes from no packet, a value
set by a command or the parameter's ``initialValue``, and if so when.

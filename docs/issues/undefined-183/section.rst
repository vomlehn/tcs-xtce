.. _undefined 183:

Undefined 183: An XTCE 1.2 ParameterToSet's Derivation
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An XTCE 1.2 ``ParameterToSet`` sets its parameter to a ``NewValue`` or
to the value of a ``Derivation``, an expression in postfix form. The
``Derivation`` is of ``MathOperationType``, which is abstract, so a
document must name, with ``xsi:type``, a concrete type derived from it,
and the XTCE 1.2 schema has one: ``TriggeredMathOperationType``, which
requires a ``TriggerSet``, saying when the expression is evaluated, and
an ``outputParameterRef``, naming the parameter its value goes to. A
``ParameterToSet`` already says both, as the stage of the command's
verification its ``setOnVerification`` names and as its own
``parameterRef``, and nothing says what the two required parts mean
there: whether the trigger evaluates the expression again, or the output
is set as well. The Element Description's example gives a
``Derivation`` without ``xsi:type``, which the XTCE 1.2 schema refuses.
XTCE 1.3 gives the ``Derivation`` the concrete
``ArgumentMathOperationType``, without either part, which settles the
point for XTCE 1.3 documents only.

Locations:

* XTCE 1.3 specification: 6.1.3.2.9, "ParameterToSetList", p. 15, says
  only when the parameters are set.
* XTCE 1.3 schema: ``ParameterToSetType`` (line 2253), its ``Derivation``
  (line 2261) of ``ArgumentMathOperationType`` (line 5277), which has no
  trigger or output.
* XTCE 1.2 specification: 6.1.3.2.9, "ParameterToSetList", p. 15, as XTCE
  1.3.
* XTCE 1.2 schema: ``ParameterToSetType`` (line 2189), its ``Derivation``
  (line 2197) of ``MathOperationType`` (line 4981), abstract;
  ``TriggeredMathOperationType`` (lines 2604 to 2612), derived from it,
  its ``TriggerSet`` (line 2608) and its ``outputParameterRef`` (line
  2610) both required; no other type is derived from
  ``MathOperationType``.
* 660.1-G-2: 4.4.5.3.7, "ParameterToSetList Element", p. 4-178: the
  parameter is set once the stage is reached, from a ``NewValue`` or a
  ``Derivation``; its example's ``Derivation`` has no ``xsi:type``, no
  ``TriggerSet`` and no ``outputParameterRef``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 183 in the manual
<tcs-xtce.html#reading-undefined-183>`__.

Why no option: XTCE 1.2's ``ParameterToSet`` is a parameter set once the
command reaches a state (specification 6.1.3.2.9, p. 15), and its
``Derivation`` sets "the Parameter value" after the command is verified
(schema, lines 2191 and 2199), so the trigger and another output have
no part in it.

Differences between XTCE versions that bear on it: `1213-098
<xtce-version-differences.html#v1213-098>`__ and `1213-105
<xtce-version-differences.html#v1213-105>`__.

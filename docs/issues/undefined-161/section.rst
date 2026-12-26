.. _undefined 161:

Undefined 161: What a ``ParameterValueChange`` compares, and in which direction
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A verifier may be a ``ParameterValueChange``, which compares a parameter's value
with an earlier one and passes when the difference is "greater than or equal to"
its ``Change`` (660.1-G-2, 4.4.5.3.6.5). Two things are left open. The earlier
value is "the last recorded value" of the parameter, and nothing says when that
was: the previous sample, the value when the command was released, or the value
when the check window opened. And a ``Change`` may be negative, with no word on
whether the difference is signed, so that a negative ``Change`` asks for a fall,
or an absolute value. The change alarm of a parameter has the same open question
(`contradictory 27`_), under its own rules.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterValueChangeType`` (line 2307), whose annotation
  says only "A parameter change in value or specified delta change in value",
  and its ``Change``, ``ChangeValueType`` (line 2839).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2243 and 2696.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, the ``ParameterValueChange`` element (line 1331).
* 660.1-G-2: 4.4.5.3.6.5, "ParameterValueChange Element", p. 4-177, as quoted
  above.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open value-change-direction``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-161>`__.

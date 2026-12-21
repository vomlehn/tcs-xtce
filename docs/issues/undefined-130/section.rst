.. _undefined 130:

Undefined 130: Algorithms whose outputs trigger each other in a loop
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm's output is a parameter, and an
``OnParameterUpdateTrigger`` on that parameter starts another
algorithm, whose output may start a third, and so on, back to the
first. Nothing forbids such a loop, and nothing says how often its
algorithms run: without a bound they never stop. Each may run at most
once for each update from outside the loop, or the loop may be taken as
wrong.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers fire on "a new parameter or container instance"; not
  addressed otherwise.
* XTCE 1.3 schema: ``OnParameterUpdateTriggerType`` (lines 2705 and
  2707); ``InputOutputTriggerAlgorithmType`` (line 2615) and its
  outputs; not addressed.
* XTCE 1.2 specification and schema: the same, not addressed.
* XTCE 1.1 specification and schema: the same, not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 130 in the manual
<tcs-xtce.html#reading-undefined-130>`__.

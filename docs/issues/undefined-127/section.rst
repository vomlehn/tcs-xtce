.. _undefined 127:

Undefined 127: A ``CustomAlgorithm`` without a ``TriggerSet``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomAlgorithm``'s ``TriggerSet`` is optional, while a
``MathAlgorithm``'s ``MathOperation`` must have one. Triggers are what
start an algorithm, and nothing says when one without any runs: never,
unless something outside the document asks for it, or on each update of
one of its inputs, as though every input were a trigger. The two differ
wherever a packet holds an input of such an algorithm.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers are used to "fire" the algorithm, periodically or on
  a new parameter or container instance; nothing on an algorithm with
  none.
* XTCE 1.3 schema: ``InputOutputTriggerAlgorithmType`` (line 2615),
  whose ``TriggerSet`` is optional (line 2622);
  ``TriggeredMathOperationType`` (line 2747), whose ``TriggerSet`` is
  required (line 2751).
* XTCE 1.2 specification: 6.1.2.6.5, p. 11, the same.
* XTCE 1.2 schema: the same, lines 2480 and 2487, and 2604 and 2608.
* XTCE 1.1 specification: 7.1.2.6.5, p. 13, the same.
* XTCE 1.1 schema: ``InputOutputTriggerAlgorithmType`` (line 1552), its
  optional ``TriggerSet`` (line 1559); a ``MathAlgorithm``'s required
  one (line 1621).
* 660.1-G-2: 4.3.7.2, "CustomAlgorithm Element", p. 4-157, refers to
  3.4.3.5 only; the one example with a trigger, 5.11, "Defining
  Pseudo-Parameters", p. 5-31, gives a ``MathOperation`` an
  ``OnParameterUpdateTrigger``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 127 in the manual
<tcs-xtce.html#reading-undefined-127>`__.

.. _ambiguous 104:

Ambiguous 104: What counts as an update for an ``OnParameterUpdateTrigger``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``OnParameterUpdateTrigger`` runs its algorithm when its parameter
is updated "with a new value". That can be read as every value
received, a sample equal to the last one included, or as only a value
that differs from the last, which XTCE 1.1's wording, a parameter that
"upon change" starts the algorithm, favours. Nor is it said whether an
update made by an algorithm's output, or by a command's
``ParameterToSet``, counts as one.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers fire on "new parameter or container instance".
* XTCE 1.3 schema: ``OnParameterUpdateTriggerType`` (lines 2705 and
  2707), a trigger for when the parameter "is updated (processed) with
  a new value"; ``TriggerSetType``'s ``OnParameterUpdateTrigger``
  (line 2764), "when a Parameter update is received".
* XTCE 1.2 specification: 6.1.2.6.5, p. 11, the same.
* XTCE 1.2 schema: the same, lines 2562 and 2564.
* XTCE 1.1 specification: 7.1.2.6.5, p. 13, the same.
* XTCE 1.1 schema: ``TriggerSetType``'s ``OnParameterUpdateTrigger``
  (line 1639): a parameter that "upon change" starts the algorithm,
  "when it changes".
* 660.1-G-2: not addressed beyond the example in 5.11, p. 5-31.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 104 in the manual
<tcs-xtce.html#reading-ambiguous-104>`__.

Why no option: a trigger fires on a "new parameter or container
instance" (specification, 6.1.2.6.5, p. 11) and "when a Parameter update
is received" (``TriggerSetType``, line 2764), so every value received
counts, changed or not. Whether an algorithm's output or a command's
``ParameterToSet`` counts stays open, and is not reached in tcs-xtce.

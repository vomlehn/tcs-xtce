.. _ambiguous 106:

Ambiguous 106: An algorithm's ``triggerContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CustomAlgorithm``'s ``triggerContainer`` names the "First telemetry
container from which the output parameter should be calculated", and
nothing more is said. It may be another trigger, a container the
algorithm's inputs must come from, or the first container to wait for
before the algorithm runs at all; each gives different outputs, and
none is plainly meant.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``InputOutputTriggerAlgorithmType``'s
  ``triggerContainer`` (lines 2624 and 2626).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2489 and 2491.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 1561 and 1563.
* 660.1-G-2: not addressed.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 106 in the manual
<tcs-xtce.html#reading-ambiguous-106>`__.

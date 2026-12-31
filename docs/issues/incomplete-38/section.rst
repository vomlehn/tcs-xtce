.. _incomplete 38:

Incomplete 38: A periodic trigger's rate that isn't a finite number above 0
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``OnPeriodicRateTrigger`` runs its algorithm every
``fireRateInSeconds`` seconds. In XTCE 1.2 and 1.3 the attribute is an
``xs:double``, so that 0, a negative number, ``NaN`` and ``INF`` are all
valid; in XTCE 1.1 it is an ``xs:decimal``, which allows 0 and negative
numbers. Nothing gives any of them a meaning: a period of 0 would run
the algorithm without end at one instant; a negative period, or
``NaN``, names no time at which to run it; and ``INF``, read as never
running, would only restate an algorithm without the trigger.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers "may be either periodic, or event based", with
  nothing on the period's value.
* XTCE 1.3 schema: ``OnPeriodicRateTriggerType`` (line 2691), its
  ``fireRateInSeconds`` (line 2697), a ``double``, annotated "The
  periodic rate in time in which this algorithm is triggered to
  evaluate"; ``TriggerSetType`` (line 2757).
* XTCE 1.2 specification: the same, 6.1.2.6.5, p. 11.
* XTCE 1.2 schema: the same, ``OnPeriodicRateTriggerType`` (line 2548,
  ``fireRateInSeconds`` line 2554), ``TriggerSetType`` (line 2614).
* XTCE 1.1 specification: the same, 7.1.2.6.5,
  "InputOutputTriggerAlgorithm", p. 13.
* XTCE 1.1 schema: ``OnPeriodicRateTrigger`` (line 1650), its
  ``fireRateInSeconds`` (line 1652), a ``decimal``.
* 660.1-G-2: not addressed; its only ``TriggerSet``, in 5.11, "Defining
  Pseudo-Parameters", p. 5-31, has an ``OnParameterUpdateTrigger``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 38 in the manual
<tcs-xtce.html#reading-incomplete-38>`__.

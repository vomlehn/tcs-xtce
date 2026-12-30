.. _undefined 146:

Undefined 146: A suspension whose stage the command never reaches
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterToSuspendAlarmsOn`` suspends a parameter's alarms for its
``suspenseTime``, starting at the stage ``verifierToTriggerOn`` names,
``release`` by default. Nothing says what happens when the command never reaches
that stage, as when it fails first. No suspension may happen, or the suspension
may start at the command's end. Nor does it say what ends a suspension that the
program's own clock can't time, such as one in a processor that judges alarms
only as samples arrive: at once at the end of the time, or when the next sample
is judged.

Locations:

* XTCE 1.3 specification: 6.1.3.2.6, p. 15, says the suspension starts after the
  given verifier occurs, and not what follows if it never does.
* XTCE 1.3 schema: ``ParameterToSuspendAlarmsOnType`` (line 2290), its
  ``suspenseTime`` and ``verifierToTriggerOn`` (lines 2294 and 2295).
* XTCE 1.2 specification: the same, 6.1.3.2.6.
* XTCE 1.2 schema: the same, lines 2230 and 2231.
* XTCE 1.1 specification: the same, 7.1.3.2.5.
* XTCE 1.1 schema: the same, lines 1227 and 1228.
* 660.1-G-2: 4.4.5.3.8, "ParametersToSuspendAlarmsOnSet Element", which says
  nothing of a stage never reached.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open suspension-trigger``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-146>`__.

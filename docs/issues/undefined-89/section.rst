.. _undefined 89:

Undefined 89: A context's run of alarm samples while another context applies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Under one reading of `contradictory 83`_, each alarm definition, the
``DefaultAlarm`` and each ``ContextAlarm``, counts only the samples it
judges, against its own ``minViolations`` and ``minConformance``. A
definition judges a sample only while its context applies: a
``ContextAlarm`` while its ``ContextMatch`` selects it, the
``DefaultAlarm`` while no ``ContextAlarm`` is selected. Nothing says
what becomes of a definition's run of successive samples while another
definition judges them: whether it pauses, keeping its count and going
on from it when its context applies again, or starts again from zero
each time its context applies again. The two differ only where an alarm
has more than one definition and one of them has ``minViolations`` or
``minConformance`` above 1; where a definition's counts are all 1, its
run is never longer than one sample.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), ``minViolations`` (line
  5817), annotation (line 5819): "The number of successive instances
  that meet the alarm conditions for the alarm to trigger. The default
  is 1."; ``minConformance`` (line 5822), annotation (line 5824): "the
  number of successive instances that do not meet the alarm conditions
  to leave the alarm state"; ``NumericContextAlarmListType`` (line
  1021), annotation (line 1023): "Process the contexts in list order.";
  ``NumericContextAlarmType`` (line 6199), annotation (line 6201): "that
  when evaluates to true, enables the use of this alarm definition";
  nothing on a run while another context applies.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419),
  ``minViolations`` (line 5439), ``minConformance`` (line 5444),
  ``NumericContextAlarmListType`` (line 984),
  ``NumericContextAlarmType`` (line 5781).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``AlarmType`` (line 3010), ``minViolations`` (line
  3026): "Number of successive instances that meet the alarm conditions
  for the Alarm to trigger."; no ``minConformance``;
  ``NumericContextAlarmType`` (line 3089), annotation (line 3091):
  "Context alarms are applied when the ContextMatch is true."
* 660.1-G-2: not addressed; 4.3.2.3.3.1, "minViolations", p. 4-49: "The
  minViolations attribute is simply the number of successive violations
  that must occur before the Parameter is in the alarm state.";
  4.3.2.3.4, "ContextAlarmList", p. 4-53: "Finally if none of them are
  active or in the alarm state, the default alarm should be considered
  next.", nothing on a run while another context applies.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 89 in the manual
<tcs-xtce.html#reading-undefined-89>`__, ``--resolve-open context-run``,
with the resolutions ``reject``, the default, ``pause`` and ``reset``;
``pause`` and ``reset`` are refused as not implemented until the reading
``alarm-context-count:count-per-context`` of `contradictory 83`_, under
which the issue arises, is built.

.. _contradictory 83:

Contradictory 83: Whether a run of alarm samples crosses a change of context
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``minViolations`` and ``minConformance`` are attributes of each alarm
definition, the ``DefaultAlarm`` and each ``ContextAlarm``: each counts
"successive instances" that meet its alarm conditions, or don't. Nothing
says whether a run of successive samples carries across a change of
context, when one sample is judged by one definition and the next by
another. The Green Book says two things:

* One count per parameter: "the number of successive violations that
  must occur before the Parameter is in the alarm state", the state
  being the parameter's, whichever definition judges each sample.
* A state per context: "if none of them are active or in the alarm
  state", each context alarm being in the alarm state or not of its
  own, so that each counts only the samples it judges.

They differ where an alarm has more than one definition (two or more
``ContextAlarm`` elements, or a ``ContextAlarm`` and a ``DefaultAlarm``)
and one of them has ``minViolations`` or ``minConformance`` above 1.
Under a state per context, what becomes of a context's run while another
context applies is `undefined 89`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), ``minViolations`` (line
  5817), annotation (line 5819): "The number of successive instances
  that meet the alarm conditions for the alarm to trigger. The default
  is 1."; ``minConformance`` (line 5822), annotation (line 5824): "the
  number of successive instances that do not meet the alarm conditions
  to leave the alarm state".
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419),
  ``minViolations`` (line 5439) and ``minConformance`` (line 5444).
* XTCE 1.2 and 1.1 specifications: not addressed.
* XTCE 1.1 schema: ``AlarmType`` (line 3010), ``minViolations`` (line
  3026): "Number of successive instances that meet the alarm conditions
  for the Alarm to trigger."; no ``minConformance``.
* 660.1-G-2: one count: 4.3.2.3.3.1, minViolations, p. 4-49: "The
  minViolations attribute is simply the number of successive violations
  that must occur before the Parameter is in the alarm state."; a state
  per context: 4.3.2.3.4, ContextAlarmList, p. 4-53: "Finally if none of
  them are active or in the alarm state, the default alarm should be
  considered next."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 83 in the manual
<tcs-xtce.html#reading-contradictory-83>`__.

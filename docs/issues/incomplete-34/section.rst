.. _incomplete 34:

Incomplete 34: A sample in limits while a context that raised the alarm waits to clear it
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Under the fall-through reading of `contradictory 82`_, a context whose
criteria hold and that raises no level passes the sample to the next
context whose criteria hold, and then to the ``DefaultAlarm``. A
definition's ``minConformance`` is the number of samples in a row that
must not meet its alarm conditions before the alarm it raised leaves the
alarm state. The Green Book's description of the context list, which the
fall-through reading follows, goes on to the default only when none of
the contexts is "active or in the alarm state". It doesn't say what
happens when a context whose criteria hold has raised the alarm and
waits for its ``minConformance`` samples in limits, and the next sample
is in its limits: whether that context, its alarm still raised, judges
the sample, so that the alarm stays raised until its ``minConformance``
is met; or the sample, raising nothing in that context, passes to the
definitions after it, as any sample that raises nothing there does. The
two differ only where a ``ContextAlarm`` with a ``minConformance`` above
1 is followed by another ``ContextAlarm`` or by a ``DefaultAlarm``, and
only for a parameter monitored over its successive samples; and they are
reached only where the run of samples a definition counts carries across
a change of context or is kept for each context apart (`contradictory
83`_).

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType`` (line 5799), ``minViolations`` (line
  5817) and ``minConformance`` (line 5822), whose annotations count
  successive instances that meet and that don't meet the alarm
  conditions; ``NumericContextAlarmListType`` (line 1021), annotation
  (line 1023): "Process the contexts in list order."; nothing on a
  context that is in the alarm state.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``AlarmType`` (line 5419),
  ``minViolations`` (line 5439), ``minConformance`` (line 5444),
  ``NumericContextAlarmListType`` (line 984).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no ``minConformance``, so the point can't arise.
* 660.1-G-2: 4.3.2.3.4, "ContextAlarmList", p. 4-53: "Finally if none of
  them are active or in the alarm state, the default alarm should be
  considered next.", which names the alarm state as a reason to stop
  short of the default but says nothing of the contexts after the one
  in it, or of a sample in that context's limits.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Yamcs has no fall-through and no
``minConformance`` (its ``ParameterAlarmChecker`` takes the first
context whose criteria hold, then the default), so the point doesn't
arise there.

tcs-xtce's reading: `incomplete 34 in the manual
<tcs-xtce.html#reading-incomplete-34>`__: not reached, as the first
context whose ``ContextMatch`` holds always judges the sample
(`contradictory 82`_), so none passes a sample on while holding the
alarm.

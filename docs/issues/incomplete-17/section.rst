.. _incomplete 17:

Incomplete 17: When an alarm that reads another parameter is evaluated again
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An alarm's ``AlarmConditions``, and a ``ContextAlarm``'s
``ContextMatch``, may compare other parameters than the one the alarm is
of. XTCE says when a ``CustomAlarm`` is evaluated, on changes to its own
parameter, but not when these are. Such an alarm may be evaluated when
its own parameter is updated, with the latest value of each other one;
also whenever one of the others is updated; or only with values that
come in one packet with its own. The readings differ where another
parameter it reads comes in a packet without the alarm's own.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``AlarmType``'s ``CustomAlarm`` (lines 5811 and
  5813): it "Will trigger on changes to the containing Parameter";
  its ``AlarmConditions`` (lines 5806 and 5808), and
  ``ContextMatchType`` (line 4712), without a word on when.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5432 and 5434, 5427, and 4438.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the ``CustomAlarm`` (line 3022), the same;
  ``AlarmConditions`` (line 3015).
* 660.1-G-2: 4.3.2.3.3.3, "AlarmConditions", p. 4-49, and 4.3.2.3.4,
  "ContextAlarmList", p. 4-53: the conditions and contexts are
  expressions evaluated to find the level or the active definition;
  nothing on when; 3.4.4, "ParameterInstanceReferences", pp. 3-17 and
  3-18: the value comes from a conceptual value table or a container,
  the container taking precedence only where it holds the parameter.
* XTCE 1.3 schema, ``ParameterInstanceRefType`` (line 1035; 1.2, line
  998): instance 0 is "the current value of the parameter or the first
  value in a container", which for a parameter the packet doesn't hold
  rules out giving it no value; what stays open is when the alarm is
  evaluated again.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 17 in the manual
<tcs-xtce.html#reading-incomplete-17>`__.

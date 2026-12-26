.. _contradictory 82:

Contradictory 82: Which of an alarm's contexts gives its level
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter type's alarm may have several ``ContextAlarm`` elements and a
``DefaultAlarm``. The Green Book says three things of which gives the
level:

* The first context whose ``ContextMatch`` holds: "The first context to
  evaluate to 'true' is used to indicate which alarm to process", and
  the schema has the contexts processed "in list order".
* All contexts whose ``ContextMatch`` holds: "they all must be evaluated
  to determine if they are active", which says nothing of how their
  levels combine.
* A context whose ``ContextMatch`` holds but that finds nothing wrong
  passes on to the next and the default: "if none of them are active or
  in the alarm state, the default alarm should be considered next".

They differ where two contexts' ``ContextMatch`` hold at once, and, for
the third, where a context's holds and its own alarm raises no level
while a later context's or the default's would.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: in list order: ``NumericContextAlarmListType`` (line
  1021), annotation (line 1023): "Process the contexts in list order.";
  the same of ``EnumerationContextAlarmListType`` (annotation, line 964),
  ``BinaryContextAlarmListType`` (line 5878),
  ``BooleanContextAlarmListType`` (line 5908),
  ``StringContextAlarmListType`` (line 6257) and
  ``TimeContextAlarmListType`` (line 6301).
* XTCE 1.3 schema, an empty context: ``ContextMatchType``'s annotation
  (line 4714) says a match may have an "empty context change", which replaces
  the default with nothing. Every ``ContextAlarm`` has a ``ContextMatch`` of
  that type, and an alarm's content is all optional (``AlarmType``'s choice,
  line 5805; ``NumericAlarmType``'s ranges, lines 6180 to 6190), so a
  ``ContextAlarm`` with only its ``ContextMatch`` is valid, and when it holds
  the default isn't used: this bears on ``context-alarms:fall-through``, which
  goes on to the default when a context raises no level.
* XTCE 1.2 schema: the same of ``EnumerationContextAlarmListType``
  (annotation, line 927), ``NumericContextAlarmListType`` (line 986),
  ``BinaryContextAlarmListType`` (line 5495) and
  ``StringContextAlarmListType`` (line 5839); its
  ``BooleanContextAlarmListType`` (line 5519) and
  ``TimeContextAlarmListType`` (line 5873) say nothing of it.
* XTCE 1.2 and 1.1 specifications: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: first: 4.3.2.3.2, DefaultAlarm and ContextAlarmList, p.
  4-46: "ContextAlarms are defined for certain contexts and take
  precedence over the DefaultAlarm. The first context to evaluate to
  'true' is used to indicate which alarm to process."; all: 4.3.2.3.4,
  ContextAlarmList, p. 4-53: "There can be any number of these since it
  is a list, and they all must be evaluated to determine if they are
  active."; passing on: the same, p. 4-53: "Finally if none of them are
  active or in the alarm state, the default alarm should be considered
  next.", and p. 4-54: "it is something like a chain of if-then-else
  statements".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 82 in the manual
<tcs-xtce.html#reading-contradictory-82>`__.

Differences between XTCE versions that bear on it: `1112-618
<xtce-version-differences.html#v1112-618>`__, `1112-655
<xtce-version-differences.html#v1112-655>`__, `1112-675
<xtce-version-differences.html#v1112-675>`__, `1112-717
<xtce-version-differences.html#v1112-717>`__, `1213-141
<xtce-version-differences.html#v1213-141>`__, `1213-148
<xtce-version-differences.html#v1213-148>`__, `1213-157
<xtce-version-differences.html#v1213-157>`__.

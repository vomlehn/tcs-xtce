.. _incomplete 42:

Incomplete 42: Context alarms, no ``DefaultAlarm``, and no context in effect
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter type's alarm may have a ``ContextAlarmList`` and no
``DefaultAlarm``, as both are optional. Where none of its contexts'
``ContextMatch`` holds, the schema and the Green Book say only that the
``DefaultAlarm`` then applies; with none, they say nothing of the value's
alarm level. Two readings are reasonable: the value is in limits, its
level normal, as no definition finds anything wrong; or it has no level
at all, as no definition judges it, so that it neither raises an alarm
nor counts towards clearing one. They differ wherever a sample meets no
context, and, for a value monitored over its samples, in whether such a
sample counts towards a definition's ``minConformance``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IntegerParameterType``'s ``DefaultAlarm`` (line
  1002) and ``ContextAlarmList`` (line 1007), both ``minOccurs="0"``,
  whose annotation (line 1009) has the ``DefaultAlarm``'s definitions
  "remain in effect" where no context is; the same of
  ``FloatParameterType`` (lines 981, 986 and 988),
  ``StringParameterType`` (lines 1226, 1231 and 1233) and
  ``RelativeTimeParameterType`` (lines 1247, 1252 and 1254). The
  annotations of ``BinaryParameterType``'s (line 913),
  ``BooleanParameterType``'s (line 934) and
  ``EnumeratedParameterType``'s (line 955) ``ContextAlarmList`` say
  when a context applies and nothing of when none does.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IntegerParameterType`` (lines 965, 970
  and 972), ``FloatParameterType`` (lines 944, 949 and 951),
  ``StringParameterType`` (lines 1189, 1194 and 1196) and
  ``RelativeTimeParameterType`` (lines 1210, 1215 and 1217); the
  annotations of ``BooleanParameterType``'s (line 897) and
  ``EnumeratedParameterType``'s (line 918) ``ContextAlarmList`` as in
  1.3.
* XTCE 1.1 specification: not addressed; Annex A reprints the schema.
* XTCE 1.1 schema: ``IntegerParameterType``'s ``DefaultAlarm`` (line
  767) and ``ContextAlarmList`` (line 768), both optional, without an
  annotation; the other types' the same.
* 660.1-G-2: 4.3.2.3.2, "DefaultAlarm and ContextAlarmList", p. 4-46,
  has contexts take precedence over the ``DefaultAlarm``; 4.3.2.3.4,
  "ContextAlarmList", p. 4-53, has the default "considered next" when
  no context is active. Neither says what applies where there is no
  default.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Yamcs 5.14.2 gives such a value no monitoring
result (``ParameterAlarmChecker``, which looks for a default only when
no context matched and checks ranges only where it found a definition),
and its alarm server then takes a value without a monitoring result as
in limits (``AlarmServer.isOkNoAlarm``), so it counts towards clearing
an alarm already raised.

Related: `undefined 94`_, the same question for context calibrators with
no ``DefaultCalibrator``; `contradictory 82`_, which of several
contexts gives the level.

tcs-xtce's reading: `incomplete 42 in the manual
<tcs-xtce.html#reading-incomplete-42>`__, ``--resolve-open
context-none-active``, with the resolutions ``reject``, the default,
``normal`` and ``no-level``.

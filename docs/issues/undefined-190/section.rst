.. _undefined 190:

Undefined 190: A negative ``timeOut`` or ``suspenseTime``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``TransmissionConstraint``'s ``timeOut`` says how long the constraint
holds a command back before it fails, and a
``ParameterToSuspendAlarmsOn``'s ``suspenseTime`` how long a parameter's
alarms are suspended. Both are ``RelativeTimeType``, a restriction of
``xs:duration``, which allows a sign: ``-PT5S`` is valid, and the type's
own annotation gives ``-P120D`` as an example of a relative time. Nothing
says what a negative time out or suspension would be: how long a command
waits, or alarms stay suspended, for a length of time below zero.
Treating one as zero would hide a slip in typing.

Locations:

* XTCE 1.3 specification: 6.1.3.2.4, "TransmissionConstraintList", and
  6.1.3.2.6, "ParametersToSuspendAlarmsSet", p. 15, with nothing on a
  negative time.
* XTCE 1.3 schema: ``TransmissionConstraintType`` (line 2365), its
  ``timeOut`` (line 2378), annotated "Pause during timeOut, fail when the
  timeout passes"; ``ParameterToSuspendAlarmsOnType`` (line 2288), its
  ``suspenseTime`` (line 2294); ``RelativeTimeType`` (line 5543), a
  restriction of ``duration``, whose annotation gives "a duration of
  minus 120 days as: -P120D".
* XTCE 1.2 specification: the same, 6.1.3.2.4 and 6.1.3.2.6, p. 15.
* XTCE 1.2 schema: the same, ``TransmissionConstraintType`` (line 2298,
  ``timeOut`` line 2304), ``ParameterToSuspendAlarmsOnType`` (line 2224,
  ``suspenseTime`` line 2230), ``RelativeTimeType`` (line 5188).
* XTCE 1.1 specification: the same, 7.1.3.2.4, "TransmissionConstraintList",
  and 7.1.3.2.5, "ParametersToSuspendAlarmsSet", p. 16.
* XTCE 1.1 schema: the same, ``TransmissionConstraint`` (line 1017,
  ``timeOut`` line 1024), ``ParameterToSuspendAlarmsOn`` (line 1220,
  ``suspenseTime`` line 1227), ``RelativeTimeType`` (line 2907).
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p. 4-171:
  "The timeOut attribute specifies the relative time the constraint is
  valid"; 4.4.5.3.8, "ParametersToSuspendAlarmsOnSet Element", p. 4-178,
  whose example has ``suspenseTime="PT30S"``; neither says what a
  negative one is.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Related: `contradictory 65`_, what a constraint's ``timeOut`` means.

tcs-xtce's reading: `undefined 190 in the manual
<tcs-xtce.html#reading-undefined-190>`__.

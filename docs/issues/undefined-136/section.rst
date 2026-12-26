.. _undefined 136:

Undefined 136: The unit of a change per second's ranges
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ChangePerSecondAlarmRanges`` gives the ranges of a rate of change. Nothing
says in what unit its bounds are: units of the parameter per second, seconds per
unit of the parameter, or a pure number, whatever unit the parameter has and
whatever ``timeUnits`` the type gives the time.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangePerSecondAlarmRanges`` (line 6279), of
  ``TimeAlarmRangesType`` (line 6288).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5857 and 5866.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, the ``ChangePerSecondAlarmRanges`` element (line
  3192).
* 660.1-G-2: 4.3.2.3.7.5, "ChangeAlarmRanges--Rate of Change", p. 4-62, which
  describes a rate and gives no unit for its ranges.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open change-rate-units``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-136>`__.

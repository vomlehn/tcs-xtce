* - ``validity-effect``
  - ``reject``
  - A ``ValidityCondition`` on a parameter that feeds its own alarm,
    an algorithm, another parameter's alarm context or
    ``ValidityCondition``, or a context calibrator's match is refused
    as unsupported (`undefined 119`_).
* -
  - ``mark-only``
  - A value whose condition doesn't hold is reported invalid, and
    nothing else changes: its alarm is evaluated and counted. Source:
    the schema, which says only that the parameter isn't valid.
* -
  - ``no-alarm``
  - Such a value also has no alarm level, and the alarm monitor
    neither counts nor records it. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``withhold``
  - As ``no-alarm``, and the value is absent to the algorithms, alarm
    contexts and other ``ValidityCondition`` elements that read it.
    Source: tcs-xtce's own.
* -
  - ``withhold-calibration``
  - As ``withhold``, and absent to context calibrators' matches too.
    Source: tcs-xtce's own.

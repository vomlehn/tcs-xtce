* - ``alarm-level-change``
  - ``reject``
  - An alarm with ``minViolations`` or ``minConformance`` above 1 that
    can raise more than one level is refused as unsupported
    (`undefined 44`_).
* -
  - ``immediate``
  - Once the alarm is raised, each sample in alarm sets its level at
    once, higher or lower, without counting ``minViolations`` again;
    ``minConformance`` counts only on the way back to normal. It
    was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    tcs-xtce's own.

* - ``percent-change-baseline-zero``
  - ``reject``
  - Every ``ChangeAlarmRanges`` with
    ``changeBasis="percentageChange"`` is refused as unsupported, as
    each may meet an earlier sample of 0 (`incomplete 22`_).
* -
  - ``error``
  - A change from an earlier sample of 0 fails the alarm monitor with
    ``PercentOfZero``, naming the value. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as tcs-xtce 0 read
    it.
* -
  - ``no-alarm``
  - The change ranges raise nothing for a sample whose earlier sample
    is 0; it is recorded and counted. Source: tcs-xtce's own, as a
    change per second with no time between the samples raises nothing.
* -
  - ``infinite``
  - A change from an earlier sample of 0 is infinite, signed as the
    change is; one that is still 0 is 0%. Source: tcs-xtce's own, the
    limit of the percentage as the earlier sample nears 0.

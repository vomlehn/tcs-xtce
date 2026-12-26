* - ``percent-change-baseline-negative``
  - ``reject``
  - Every ``ChangeAlarmRanges`` with
    ``changeBasis="percentageChange"`` is refused as unsupported, as
    each may meet a negative earlier sample (`incomplete 22`_).
* -
  - ``absolute``
  - The change from a negative earlier sample Q is
    100 (R - Q) / \|Q\|. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: tcs-xtce's own, as tcs-xtce 0 read it.
* -
  - ``signed``
  - The change from a negative earlier sample Q is 100 (R - Q) / Q, so
    that a rise is negative. Source: the formula for a positive Q,
    applied as written.

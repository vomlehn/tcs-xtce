* - ``percent-change-baseline-negative``
  - ``reject``
  - Never reached: a ``ChangeAlarmRanges`` compares the absolute value
    of its change (`contradictory 27`_), and the readings differ only
    in its sign, so nothing is refused (`incomplete 22`_).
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

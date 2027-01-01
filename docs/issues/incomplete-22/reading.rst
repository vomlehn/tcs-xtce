22. .. _reading-incomplete-22:

    **A change alarm's percentage of an earlier sample of 0 or below**
    (`incomplete 22`_). By default tcs-xtce refuses, as unsupported,
    every ``ChangeAlarmRanges`` with ``changeBasis="percentageChange"``,
    naming the alarm and the setting that relaxes the refusal, as every
    one may meet an earlier sample of 0.

    ``--resolve-open percent-change-baseline-zero`` says what the change
    from an earlier sample Q of 0 is (``reject``, the default, refuses
    the alarm):

    * ``error`` (tcs-xtce 0's reading; ``tcsxtce-0`` and
      ``all:tcsxtce-0`` give it too): the sample can't be judged. The
      alarm monitor reports the error ``PercentOfZero``
      (``XTCE_PK_PERCENT_OF_ZERO`` in C), naming the value, or the first
      such value when there are more in the packet; the generated code's
      ``monitor``, ``Mission::monitor_alarms`` and their C and Python
      forms report it. That sample has no alarm level. It is recorded, so
      that later changes are taken from it and the 0 leaves the samples
      looked back at in time, but it is not counted toward
      ``minViolations`` or ``minConformance``. The packet's other values
      are still judged and their levels given: through the callback or
      the alarms buffer before the error returns in Rust and C, and in
      the attribute ``levels`` of the ``PacketError`` raised in Python.
    * ``no-alarm``: the change ranges raise nothing for the sample, as
      for a change per second with no time between the samples; the
      sample is recorded and counted, so that the value's level is
      normal unless another part of its alarm raises one.
    * ``infinite``: the change is infinite, positive for a rise from 0
      and negative for a fall, so that it lies in every range unbounded
      on its side and beyond every bound; a sample that is still 0 is a
      change of 0%, as nothing changed. It is divided per sample or per
      second as any other change, and stays infinite.

    The change from a negative earlier sample Q is 100 (R - Q) / \|Q\|,
    the change divided by Q's size, so that a rise is positive whatever
    Q's sign: a rise from -10 to -5 is 50%. A positive Q gives
    100 (R - Q) / Q.

    Why no option for a negative sample: a ``ChangeAlarmRanges`` compares
    the absolute value of the change with its ranges
    (`reading-contradictory-27`_), and dividing by Q or by \|Q\| changes
    only the change's sign, so every reading gives the same level. Earlier
    versions had a ``--resolve-open`` option for it,
    ``percent-change-baseline-negative``, whose readings were
    ``absolute``, tcs-xtce 0's, and ``signed``, dividing by Q itself; it
    is gone, and naming it is refused as naming no issue.

    The C and Python runtimes take the readings of
    ``percent-change-baseline-zero`` as flags of the change rule:
    ``XTCE_PK_CHANGE_ZERO_NO_ALARM`` and ``XTCE_PK_CHANGE_ZERO_INFINITE``
    in C, and ``CHANGE_ZERO_NO_ALARM`` and ``CHANGE_ZERO_INFINITE`` in
    Python; without them, the rule reads ``error``.

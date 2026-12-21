* - ``calibrated-rounding``
  - ``reject``
  - A type that may have to make a value that isn't whole into an
    integer is rejected, as the readings round it apart (2.5 is 3, 3, 2
    and 2 under ``half-up``, ``half-away``, ``half-even`` and
    ``toward-zero``, though 2 under ``half-up`` without a calibrator):
    an integer type with a calibrator, and a float or time type held in
    an integer encoding, with a calibrator or without one. So
    are an algorithm's integer and enumerated outputs under
    ``--resolve-open algorithm-output:typed``.
* -
  - ``half-up``
  - A value through a calibrator is rounded half up, and a float without
    one truncated, as Yamcs does (`undefined 14`_; see "Rounding to an
    integer" under `Supported XTCE`_), except that a value that rounds
    below 0 for an unsigned integer, decoded or encoded, is refused with
    ``OutOfRange``, as under the other readings: there tcs-xtce departs
    from Yamcs. tcs-xtce 0.8.1 and earlier made it 0. It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``half-away``
  - Every one is rounded half away from zero, as tcs-xtce did before.
* -
  - ``half-even``
  - Every one is rounded half to even, IEEE 754's default rounding
    (roundTiesToEven, IEEE 754-2019, 4.3.3). Source: IEEE 754.
* -
  - ``toward-zero``
  - Every one is truncated towards zero, as C converts a float to an
    integer (ISO C, 6.3.1.4). Source: ISO C.

100. .. _reading-undefined-100:

     **An algorithm's output as a raw or an engineering value**
     (`undefined 100`_). An algorithm computes a double, and XTCE doesn't
     say whether it is the raw or the engineering value of its output
     parameter, though an input says which it takes
     (``useCalibratedValue``). The readings differ where the two differ:
     an output parameter of an integer or float type with a calibrator,
     a ``DefaultCalibrator`` or a ``ContextCalibratorList``, and, under
     ``--resolve-open algorithm-output:typed`` (`reading-undefined-48`_),
     one of an enumerated type, whose raw value is an integer and whose
     engineering value is a label. By default tcs-xtce refuses such an
     output as unsupported (``--resolve-open
     algorithm-output-value:reject``), a calibrated float's among them,
     which tcs-xtce took as the engineering value before this issue was
     listed.

     Under ``algorithm-output-value:engineering`` the double is the
     engineering value: the output is as ``algorithm-output`` makes it of
     the double, and its raw value, which tcs-xtce doesn't report, is what
     the calibrator's inverse would give. An enumerated output is refused
     as unsupported under ``typed``, as no number is a label. It is
     tcs-xtce 0's reading, which ``algorithm-output-value:tcsxtce-0`` and
     ``all:tcsxtce-0`` give too.

     Under ``algorithm-output-value:raw`` the double is the raw value, and
     the output parameter type's calibrator gives the engineering value,
     as decoding a value of the type does: a context calibrator chooses by
     the packet's values, as ``context-no-match``, ``calibrator-this``,
     ``calibration-precision`` and the spline issues say, and the
     calibrator may read any value the packet holds and doesn't compute.
     The double is calibrated as it is, unrounded, whatever the type's
     encoding. Under ``algorithm-output:double`` the output is then the
     calibrated double, unrounded, for an integer type as for a float.
     Under ``typed`` the calibrated double is made a value of the type as
     an uncalibrated one is: an integer's rounded into its own
     ``sizeInBits`` and ``signed``, failing with ``OutOfRange`` outside
     them or its ``ValidRange``, and an enumeration's named by the label
     that lists the double rounded, as `reading-undefined-48`_ says. A
     calibrator that gives no value, such as a spline the double is
     outside of that doesn't extrapolate, or context calibrators none of
     whose criteria hold under ``context-no-match:runtime-error``, makes
     the output fail with ``Calibration``, and it has no value: in Rust a
     ``pk::Derived::Failed`` of ``OutputError::Calibration``, in C an
     ``error`` of ``XTCE_PK_CALIBRATION``, and in Python the
     ``PacketError`` ``Calibration``, returned, not raised. The type is
     compiled as decoding compiles it, so that ``calibrated-rounding``
     must say how a calibrated integer type rounds, even under
     ``algorithm-output:double``.

     A boolean's output is true for any value but 0 under either reading,
     and a value held as text is the same number under both, so neither
     is refused.

5. .. _reading-ambiguous-5:

   ``ThisParameterOperand`` **in a calibrator** (`ambiguous 5`_). tcs-xtce:
   the raw value, the calibrator's input, a reading of tcs-xtce's own. It
   is the only reasonable one: the calibrated value would be circular, as
   the calibrator computes it, though the schema calls the operand "the
   calibrator's value only" and says the raw value needs a
   ``ParameterInstanceRefOperand`` (XTCE 1.3 schema,
   ``MathOperationCalibratorType``, line 2866).

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open calibrator-this:reject``); the reading
   above is ``calibrator-this:raw``, which ``calibrator-this:tcsxtce-0``
   and ``all:tcsxtce-0`` give too.

   ``calibrator-this:calibrated`` reads the operand as the calibrated
   value (the user, 2026-12-28). In a ``MathOperationCalibrator`` that is
   the value the calibrator computes, which would depend on itself, so
   a calibrator that uses the operand is refused as a loop, as
   ``calibrated-self:circular`` refuses an operand naming the calibrated
   value of the parameter calibrated (`reading-ambiguous-23`_); the
   value the calibrator computed for the packet before, which might be
   meant, isn't offered, as it would need the calibrated value kept from
   one packet to the next. The reading has a meaning outside a
   calibrator: in an XTCE 1.2 ``ParameterToSet``'s ``Derivation``, where
   1.2 calls the operand the calibrator's value, it keeps the operand,
   which XTCE 1.3 reads there as the target parameter's calibrated
   value (`reading-undefined-183`_).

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

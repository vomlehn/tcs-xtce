5. .. _reading-ambiguous-5:

   ``ThisParameterOperand`` **in a calibrator** (`ambiguous 5`_).
   tcs-xtce: never the raw value being calibrated. The schema calls the
   operand "the calibrator's value only" and says the raw value needs a
   ``ParameterInstanceRefOperand`` (XTCE 1.3 schema,
   ``MathOperationCalibratorType``, line 2866; XTCE 1.2 schema, line
   2723), so the operand is a calibrated value: in a
   ``MathOperationCalibrator``, either the value the calibrator is
   computing, which would depend on itself, or the one it computed for the
   parameter's previous instance. That is the point
   ``--resolve-open calibrated-self`` decides for a
   ``ParameterInstanceRefOperand`` naming the calibrated value of the
   parameter calibrated (`reading-ambiguous-23`_), and it decides the
   operand too: refused by default (``calibrated-self:reject``), with a
   message that shows the operand naming the raw value,
   ``<ParameterInstanceRefOperand parameterRef="NAME"
   useCalibratedValue="false"/>``, for a document that meant it; and
   refused as a loop under ``calibrated-self:circular``.

   Why no option of its own: the schema settles that the operand isn't
   the raw value (line 2866), and what is left open, which calibrated
   value, is ambiguous 23's question. The raw reading, which
   ``all:tcsxtce-0`` once gave, contradicted line 2866, and is gone.

   Outside a calibrator the operand is settled, with no option: in an
   XTCE 1.3 ``ParameterToSet``'s ``Derivation`` it is "the
   calibrated/engineering value only" (``ArgumentMathOperationType``,
   line 5292), and an XTCE 1.2 ``Derivation``'s operand, which 1.2 calls
   the calibrator's value, is kept as it is, as 1.3 reads it there
   (`reading-undefined-183`_).

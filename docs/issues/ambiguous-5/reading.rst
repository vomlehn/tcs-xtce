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
   useCalibratedValue="false"/>``, for a document that meant it, and,
   for a type that operand can't serve (an argument's type, a type
   several parameters share, a member's or an element's) or instead,
   ``--match-implementation calibrator-this:yamcs``, below; and refused
   as a loop under ``calibrated-self:circular``, with the same advice.

   Why no option of its own: the schema settles that the operand isn't
   the raw value (line 2866), and what is left open, which calibrated
   value, is ambiguous 23's question. The raw reading, which
   ``all:tcsxtce-0`` once gave, contradicted line 2866, and is gone as a
   reading.

   Yamcs 5.14.2 reads the operand as the raw value being calibrated: its
   ``MathOperationCalibratorFactory`` pushes the calibrator's input for
   it (``yamcs-core``, around line 98), and its ``XtceStaxReader``
   refuses a ``ParameterInstanceRefOperand`` in a calibrator
   (``yamcs-xtce``, around line 1545). ``--match-implementation
   calibrator-this:yamcs`` copies that, as a departure from the schema,
   never by default: in every calibrator, a ``DefaultCalibrator`` or
   ``ContextCalibrator`` of a parameter or argument type, whether the
   type is a parameter's, an aggregate member's or an array element's,
   the operand is the raw value being calibrated, in the run-time codec
   and in the generated Rust, C and Python alike. ``calibrated-self``
   then no longer reads the operand, but still reads a
   ``ParameterInstanceRefOperand`` naming the calibrated value of the
   parameter calibrated. (the user, 2027-01-01, Q-dp-21)

   Outside a calibrator the operand is settled, with no option: in an
   XTCE 1.3 ``ParameterToSet``'s ``Derivation`` it is "the
   calibrated/engineering value only" (``ArgumentMathOperationType``,
   line 5292), and an XTCE 1.2 ``Derivation``'s operand, which 1.2 calls
   the calibrator's value, is kept as it is, as 1.3 reads it there
   (`reading-undefined-183`_).

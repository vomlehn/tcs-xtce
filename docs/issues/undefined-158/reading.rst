158. .. _reading-undefined-158:

     **Whether encoding inverts a telemetry type's calibrator**
     (`undefined 158`_). By default (``--resolve-open
     calibrator-inverse:reject``) tcs-xtce doesn't take a telemetry
     value back through a calibrator the document gives its type:
     packing such a value from its engineering value fails at run time
     with ``NotInvertible``, naming the value, and its raw value, which
     packing writes as it is, must be set instead. Packing fails only
     where an inversion is needed: a value of a type without a
     calibrator, a value set as its raw value, and a value of a type
     with a ``ContextCalibratorList`` and no ``DefaultCalibrator`` for
     which none of its contexts holds are packed as before. A document
     is refused in one case: where ``--resolve-open
     constant-changed:runtime-error`` compares a constant's float or
     integer ``initialValue`` of a calibrated telemetry type with each
     packet's
     value, which needs the value a packet holds for it, found by
     inverting the calibrator (`reading-undefined-176`_; the user,
     2026-12-28). The message names the two readings that read it,
     ``calibrator-inverse:invert`` and ``constant-changed:update``, which
     compares nothing.
     ``calibrator-inverse:invert`` inverts the calibrator, as tcs-xtce
     did before the option, in packing and in comparing a constant's
     ``initialValue``: a ``PolynomialCalibrator`` of degree 1, a
     ``SplineCalibrator`` of order 1 whose calibrated values steadily
     rise or fall, and never a ``MathOperationCalibrator``
     (`reading-undefined-151`_). Both readings hold alike in the run-time
     codec and in the code generated for Rust, C and Python. A time's
     scale and offset, which aren't a calibrator, are inverted under
     both. A command's type, an argument type or a parameter type in a
     ``CommandMetaData``, is always taken back through its calibrator
     instead (`reading-contradictory-57`_). tcs-xtce 0 inverted the calibrator,
     which ``calibrator-inverse:tcsxtce-0`` and ``all:tcsxtce-0`` give
     too.

158. .. _reading-undefined-158:

     **Whether encoding inverts a telemetry type's calibrator**
     (`undefined 158`_). By default (``--resolve-open
     calibrator-inverse:reject``) tcs-xtce doesn't take a telemetry
     value back through a calibrator the document gives its type:
     packing such a value from its engineering value fails at run time
     with ``NotInvertible``, naming the value, and its raw value, which
     packing writes as it is, must be set instead. No document is
     refused, as only packing meets the point, and packing fails only
     where an inversion is needed: a value of a type without a
     calibrator, a value set as its raw value, and a value of a type
     with a ``ContextCalibratorList`` and no ``DefaultCalibrator`` for
     which none of its contexts holds are packed as before.
     ``calibrator-inverse:invert`` inverts the calibrator, as tcs-xtce
     did before the option: a ``PolynomialCalibrator`` of degree 1, a
     ``SplineCalibrator`` of order 1 whose calibrated values steadily
     rise or fall, and never a ``MathOperationCalibrator``
     (`reading-undefined-151`_). Both readings hold alike in the run-time
     codec and in the code generated for Rust, C and Python. A time's
     scale and offset, which aren't a calibrator, are inverted under
     both. A command's type, an argument type or a parameter type in a
     ``CommandMetaData``, is read by ``command-calibrator`` instead
     (`reading-contradictory-57`_). tcs-xtce 0 inverted the calibrator,
     which ``calibrator-inverse:tcsxtce-0`` and ``all:tcsxtce-0`` give
     too.

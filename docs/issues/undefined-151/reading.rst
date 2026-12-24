151. .. _reading-undefined-151:

     **Taking a value back through a** ``MathOperationCalibrator``
     (`undefined 151`_). tcs-xtce never takes a value back through a
     ``MathOperationCalibrator`` (``--resolve-open
     math-calibrator-inverse:reject``, its only resolution so far). No
     document is refused, as only a run-time operation meets the point:
     packing a value from its engineering value through such a
     calibrator, in a telemetry packet or, under ``--resolve-open
     command-calibrator:invert``, a command, fails with
     ``NotInvertible``, naming the value, and so does decoding a
     command's value through one under ``command-calibrator:direct``.
     The message names this resolution, and says to set the raw value
     instead, which packing writes as it is, in the run-time codec and
     in the code generated for Rust, C and Python alike. tcs-xtce 0
     refused it in the same way, which ``math-calibrator-inverse:tcsxtce-0``
     and ``all:tcsxtce-0`` give too.

     A reading that solves the expression numerically for the raw value
     is a possible later addition, not built: it would need to say which
     raw value it gives where several give the engineering value, and
     what it does where none does.

183. .. _reading-undefined-183:

     **An XTCE 1.2 ParameterToSet's Derivation** (`undefined 183`_). By
     default tcs-xtce refuses as unsupported an XTCE 1.2 ``ParameterToSet``
     with a ``Derivation`` (``--resolve-open set-derivation-12:reject``;
     see `Reading XTCE 1.2`_). ``set-derivation-12:ignore-trigger`` takes
     the ``Derivation``'s ``TriggerSet`` and ``outputParameterRef`` as
     meaning nothing there and leaves them out: the expression is
     evaluated when the ``ParameterToSet`` is made, and its value set into
     its own ``parameterRef`` alone, as XTCE 1.3 has it. A
     ``ThisParameterOperand`` in it, which XTCE 1.2 calls the calibrator's
     value, takes the reading of ``calibrator-this`` (`ambiguous 5`_):
     refused by default, the parameter's raw value under
     ``calibrator-this:raw``, and its calibrated value, as XTCE 1.3
     reads the operand there, under ``calibrator-this:calibrated``. An
     XTCE 1.3 ``Derivation`` has neither part.

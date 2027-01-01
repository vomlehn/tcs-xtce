183. .. _reading-undefined-183:

     **An XTCE 1.2 ParameterToSet's Derivation** (`undefined 183`_). An
     XTCE 1.2 ``ParameterToSet`` with a ``Derivation`` is read with the
     ``Derivation``'s ``TriggerSet`` and ``outputParameterRef`` left out
     (see `Reading XTCE 1.2`_): the expression is evaluated when the
     ``ParameterToSet`` is made, and its value set into its own
     ``parameterRef`` alone, as XTCE 1.3 has it. Each part left out is
     listed by ``--list-dropped``. A ``ThisParameterOperand`` in it,
     which XTCE 1.2 calls the calibrator's value, is kept, as XTCE 1.3
     reads it there as the target parameter's calibrated value: "the
     calibrator's value" can't be the raw value, which the same
     annotation sends to a ``ParameterInstanceRefOperand`` (XTCE 1.2
     schema, line 2723; `ambiguous 5`_).

     Why no option: XTCE 1.2 settles it. Its specification makes a
     ``ParameterToSet`` a parameter whose value is set once the command
     reaches a state (6.1.3.2.9, p. 15), and its schema has the
     ``Derivation`` set "the Parameter value" after the command is
     verified (XTCE 1.2 schema, lines 2191 and 2199), so neither a
     trigger nor another output has a part in it; the Green Book's
     example has neither (660.1-G-2, 4.4.5.3.7, p. 4-178). Earlier
     versions had a ``--resolve-open`` option, ``set-derivation-12``,
     which refused such a ``ParameterToSet`` by default; its reading
     ``ignore-trigger`` is what tcs-xtce now always does.

* - ``set-derivation-12``
  - ``reject``
  - An XTCE 1.2 ``ParameterToSet`` with a ``Derivation`` is refused as
    unsupported, as XTCE 1.2 gives one only as a
    ``TriggeredMathOperationType``, whose required ``TriggerSet`` and
    ``outputParameterRef`` mean nothing there (`undefined 183`_).
* -
  - ``ignore-trigger``
  - The ``TriggerSet`` and ``outputParameterRef`` are left out: the
    expression is evaluated when the ``ParameterToSet`` is made, and its
    value set into the ``ParameterToSet``'s own parameter alone, as XTCE
    1.3 has it. A ``ThisParameterOperand`` in it takes
    ``calibrator-this``'s reading.

* - ``alarm-disabled``
  - ``reject``
  - A disabled context alarm followed by another context alarm, or in a type
    with a ``DefaultAlarm``, is rejected.
* -
  - ``chosen``
  - A disabled context alarm disables the parameter's alarm when its match is
    the one that holds, as an empty definition (`ambiguous 14`_). It was the
    default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``reached``
  - It disables it whenever no earlier context's match holds, whether
    or not its own does: no later context, nor the default, applies.

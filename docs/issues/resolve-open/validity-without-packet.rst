* - ``validity-without-packet``
  - ``reject``
  - A parameter that no container holds, whose values come only from a
    command's ``ParameterToSet``, the program's sets or its
    ``initialValue``, and that has a ``ValidityCondition``, is refused
    as unsupported (`undefined 192`_), with or without
    ``--skip-unsupported``. A parameter that an
    ``IndirectParameterRefEntry`` can name is one a container holds.
    Under every reading, such a condition never reaches
    ``alarm-reevaluation``, as the parameter never comes in a packet.
* -
  - ``on-set``
  - The condition is judged at each set of the value. Source: the
    user's reading (2026-12-25). Not implemented: it is the work of the
    processor that sets the value.
* -
  - ``on-set-and-initial``
  - The condition is judged at each set of the value, and for its
    ``initialValue`` once, at processor start. Source: the user's
    reading (2026-12-25, Q480). Not implemented, as ``on-set``.
* -
  - ``never``
  - The condition is judged for none of the parameter's values, which
    are neither valid nor invalid, and so ``no-value-yet-validity`` isn't
    reached for it, whatever the condition reads. Source: tcs-xtce 0's
    reading, which ``tcsxtce-0`` takes.

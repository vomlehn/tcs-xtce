192. .. _reading-undefined-192:

     **A ValidityCondition on a parameter no container holds**
     (`undefined 192`_). A parameter that no ``SequenceContainer``'s
     entries name, whose values come only from a command's
     ``ParameterToSet``, the program's sets or its ``initialValue``, and
     that has a ``ValidityCondition``, is refused as unsupported by
     default (``--resolve-open validity-without-packet:reject``), naming
     the parameter, with or without ``--skip-unsupported``, as XTCE
     doesn't say whether or when the condition is judged for such a
     value. A container holds each parameter that an
     ``IndirectParameterRefEntry`` of it can name, as
     `reading-undefined-129`_ says. ``validity-without-packet:never``
     reads the document, the condition judged for none of the
     parameter's values, which the current value table records with no
     validity; tcs-xtce 0 read it so, and ``tcsxtce-0`` takes it. As the
     condition is never judged, whether a parameter it reads has a value
     yet doesn't arise: ``no-value-yet-validity`` refuses nothing of it,
     whatever its reading (the user, 2026-12-30, suite #202; see
     `reading-undefined-129`_). Under every reading,
     ``alarm-reevaluation`` refuses nothing of it either, whatever it
     reads: being evaluated again concerns a sample of the judged
     parameter arriving in its packet, and this parameter never comes in
     one (the user, 2026-12-27, Q-174-A, kept on 2026-12-31, Q-vwp-3; see
     `reading-incomplete-17`_).
     Two further readings, ``on-set``, the condition judged at each set
     of the value, and ``on-set-and-initial``, at each set and for the
     ``initialValue`` once, at processor start (the user, 2026-12-25,
     Q480), are refused as not implemented (see `Not implemented`_): the
     run-time codec judges only what a packet gives, and judging a value
     as it is set is the work of the processor that sets it. Each is
     the user's reading, as XTCE says nothing of it.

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
     validity; tcs-xtce 0 read it so, and ``tcsxtce-0`` takes it. A
     condition that reads a parameter that may have no value yet is
     refused under it all the same, as `reading-undefined-129`_ says,
     and so is one that reads a parameter that a packet holds, as
     `reading-incomplete-17`_ says.
     Two further readings, ``on-set``, the condition judged at each set
     of the value, and ``on-set-and-initial``, at each set and for the
     ``initialValue`` once, at processor start (the user, 2026-12-25,
     Q480), are refused as not implemented (see `Not implemented`_): the
     run-time codec judges only what a packet gives, and judging a value
     as it is set is the work of the processor that sets it. Each is
     the user's reading, as XTCE says nothing of it.

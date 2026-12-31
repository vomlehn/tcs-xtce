129. .. _reading-undefined-129:

     **A parameter read before any value of it has come**
     (`undefined 129`_). Each context that may read one has a
     ``--resolve-open`` name of its own, as ``number-format-rounding``
     and ``number-format-negative`` split `incomplete 11`_:
     ``no-value-yet-alarm``, another parameter's ``AlarmConditions`` or
     ``CustomAlarm``; ``no-value-yet-criterion``, a custom criterion;
     ``no-value-yet-input``, an algorithm's input, a periodic trigger's
     too; ``no-value-yet-constraint``, a ``TransmissionConstraint``'s
     condition; ``no-value-yet-significance``, a
     ``ContextSignificance``'s condition; and ``no-value-yet-time``, a
     ``TimeAssociation``'s time. Three more name the contexts in which
     a condition reads a parameter from the current value table
     (`reading-undefined-168`_), which has no value of one with no
     ``initialValue`` until a packet holds it or the program sets it:
     ``no-value-yet-decode``, a condition read as a packet is decoded
     or encoded (an entry's ``IncludeCondition``, a
     ``RestrictionCriteria``, a context calibrator's ``ContextMatch`` or
     a ``DiscreteLookup``'s criteria); ``no-value-yet-context``, an
     alarm's ``ContextMatch``; and ``no-value-yet-validity``, a
     ``ValidityCondition``. ``reject``, their default, refuses such a
     condition when the document is read; their other readings are
     built, and a ``wait`` doesn't fit them, as decoding can't wait for
     a later packet: ``no-value-yet-decode`` has ``false``, as Yamcs
     reads an ``IncludeCondition``, ``true`` and ``packet-error``, the
     packet failing with ``NoValueYet``; the other two have
     ``not-evaluated``, ``false`` and ``true``. The current value
     table's design gives the readings (`Current Value Table design
     <cvt-design.html>`__, O2). Under ``alarm-reevaluation:same-packet``
     the last two decide too what a parameter gives that the packet
     holding the value judged doesn't hold, which has no value there
     whatever the table holds (`reading-incomplete-17`_).
     ``no-value-yet-validity``'s ``reject`` refuses as well the
     ``ValidityCondition`` of a parameter no container holds, whose
     value is one set or its ``initialValue``, which a processor may
     judge at its start, as the user ruled on 2026-12-25, where it
     reads a parameter with no ``initialValue``, or an earlier value of
     one; but not under ``validity-without-packet:never``, which never
     judges that condition, so the point doesn't arise (the user,
     2026-12-30; see `reading-undefined-192`_). Under
     ``validity-without-packet:reject``, the default, the parameter is
     refused first, and its other readings, ``on-set`` and
     ``on-set-and-initial``, aren't built yet; so for now
     ``no-value-yet-validity`` refuses no such condition. A container
     holds each parameter that an
     ``IndirectParameterRefEntry`` of it can name: by an enumeration's
     labels or a boolean's strings, by aliases in its
     ``aliasNameSpace``, or by the names an integer or a string can
     hold, as the entry is compiled. The other six have the readings the issue
     offers: ``reject``, refusing what can read a parameter without an
     ``initialValue`` before it has come; ``not-evaluated``, the
     algorithm or condition not evaluated until a value exists;
     ``false`` and ``true``, the
     condition's value; and ``wait``, what reads it waiting for a value,
     a constraint holding the command until one comes or its
     ``timeOut`` ends. A value withheld under ``--resolve-open
     validity-effect:withhold`` or ``withhold-calibration``
     (`reading-undefined-119`_) is a value that isn't there: ``reject``,
     the default, refuses an alarm or a custom criterion given one, and
     the other readings of ``no-value-yet-alarm`` and
     ``no-value-yet-criterion`` aren't built yet, so they are refused as
     not implemented. tcs-xtce evaluates none of the other contexts: it runs
     an algorithm only on the inputs the packet that triggers it holds,
     and never on a periodic trigger; it gives constraints and
     significances to the application as data; and it ignores a
     ``TimeAssociation``. So there ``reject`` refuses nothing, and the
     other readings, which need a processor of the data, are
     refused as not implemented, naming the context, as
     ``no-value-yet-input:not-evaluated`` is.

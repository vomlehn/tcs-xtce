* - ``derivation-order``
  - ``reject``
  - An alarm (its ``AlarmConditions`` or ``ContextMatch``) or a
    ``ValidityCondition`` that reads, from the current value table, a
    parameter an algorithm computes is refused as unsupported
    (`undefined 185`_): XTCE doesn't say whether it reads the output
    computed from the packet being judged or the one before.
* -
  - ``after-derivation``
  - The algorithms a packet triggers run first, their outputs placed
    over the table with the packet's values, and the alarms and
    ``ValidityCondition``\ s are judged after. Source: tcs-xtce's own.
    Not implemented: it needs a processor that runs algorithms, which
    the run-time codec doesn't.
* -
  - ``before-derivation``
  - The alarms and ``ValidityCondition``\ s are judged first, with the
    outputs the table holds from earlier packets, and the algorithms
    run after the packet's values are recorded, as Yamcs orders them
    (``ParameterProcessorManager``, Yamcs 5.14.2). Not implemented, as
    ``after-derivation``.

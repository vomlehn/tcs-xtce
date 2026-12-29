185. .. _reading-undefined-185:

     **A packet's alarms and validity, and outputs derived from it**
     (`undefined 185`_). An alarm (its ``AlarmConditions`` or
     ``ContextMatch``) or a ``ValidityCondition`` that reads, from the
     run-time codec's current value table, a parameter an algorithm
     computes is refused as unsupported when the mission is read
     (``--resolve-open derivation-order:reject``), naming the
     parameter. ``derivation-order:tcsxtce-0`` and ``all:tcsxtce-0``
     give ``reject`` too.

     The other readings wait for a processor that runs a mission's
     algorithms, which the run-time codec doesn't: giving either is an
     error. Under ``derivation-order:after-derivation`` the algorithms a
     packet triggers would run first, their outputs placed over the
     table with the packet's values, and the alarms and validity would
     be judged after. Under ``derivation-order:before-derivation`` the
     alarms and validity would be judged first, with the outputs the
     table holds from earlier packets, and the algorithms would run
     after the packet is recorded, as Yamcs orders them.

     A condition read as a packet is decoded or encoded (an
     ``IncludeCondition``, a ``RestrictionCriteria``, a context
     calibrator's match) can't read an algorithm's output from the
     table either: the run-time codec records no outputs, and refuses
     such a condition, saying so.

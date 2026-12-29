168. .. _reading-undefined-168:

     **A condition on a parameter its packet doesn't carry**
     (`undefined 168`_). A parameter a packet carries before a condition
     is one that an entry before the condition, a container the packet
     includes or a base container's entries hold; one an entry after a
     telemetry entry's ``IncludeCondition`` or a container's
     ``RestrictionCriteria`` holds is `contradictory 79`_'s,
     ``--resolve-open forward-condition``. The Green Book settles a
     condition on any other parameter (660.1-G-2, 3.4.4, pp. 3-17 and
     3-18; 4.3.2.3.6, p. 4-56; 5.8.3 and 5.8.4, p. 5-29): the reference
     is the parameter's last recorded value, from "a conceptual value
     table", a value the container holds taking precedence, and tcs-xtce
     follows it, as `Where the Element Description settles a point`_
     says. Such a document is valid, and there is no ``--resolve-open``
     option for it. The conditions it covers are:

     * a telemetry entry's ``IncludeCondition``, and a container's
       ``RestrictionCriteria``;
     * a command container entry's ``IncludeCondition`` on a parameter
       (one on an argument no entry places is `undefined 171`_'s);
     * a context calibrator's ``ContextMatch``, and a ``DiscreteLookup``'s
       criteria;
     * an alarm's ``AlarmConditions`` or ``ContextMatch``, and a
       ``ValidityCondition``.

     The run-time codec reads such a parameter from the current value
     table (see `The current value table (CVT)`_): ``Mission::unpack_with``,
     ``classify_with``, ``measure_with`` and ``pack_with`` copy the
     table's value of each such parameter in as the packet is decoded or
     encoded, and every condition of the packet, those of its alarms and
     ``ValidityCondition``\ s too, reads that one state of the table.
     ``unpack``, ``classify``, ``measure`` and ``pack``, which take no
     table, refuse such a packet, naming the functions that take one.
     What the table can't give yet is refused when the document is read,
     as not yet supported, each to be decided by a point the `Current
     Value Table design <cvt-design.html>`__ lists:

     * a parameter with no ``initialValue``, which may have no value yet
       (`undefined 129`_), by default: ``--resolve-open``
       ``no-value-yet-decode``, ``no-value-yet-context`` and
       ``no-value-yet-validity`` give readings that read one, as
       `reading-undefined-129`_ says, and ``no-value-yet-alarm``, whose
       other readings tcs-xtce doesn't implement yet, refuses one an
       ``AlarmConditions`` reads;
     * a positive instance, a value yet to come;
     * a parameter an algorithm gives values to, which the codec, running
       no algorithms, never records; for an alarm or a
       ``ValidityCondition`` this is ``--resolve-open
       derivation-order``'s point (`reading-undefined-185`_);
     * a whole array or aggregate, as against one member or element.

     Two more conditions are refused by default, each read as its own
     point says: the raw value (``useCalibratedValue`` false) of a
     parameter whose raw value is kept apart from its value, which a
     value no packet gave doesn't have (``--resolve-open
     raw-of-unencoded``, `reading-incomplete-35`_); and a parameter with
     a ``ValidityCondition`` under ``--resolve-open
     validity-effect:withhold`` or ``withhold-calibration``, where what a
     reader in another packet finds is ``--resolve-open
     withheld-across-packets``'s point (`reading-undefined-119`_).

     Which copy the table records of such a parameter that a packet
     holds more than once is `contradictory 28`_'s point,
     ``--resolve-open instance-zero``: ``Cvt::commit`` refuses such a
     packet with ``CvtError::HeldTwice`` under ``reject``, the default,
     records the first copy under ``first-in-packet``, and each copy,
     in order, under ``last``, the last being the entry's value. It
     refuses under every reading a packet that holds such a parameter in
     an entry with slots of its own, such as a repeated one, whose
     values the table can't yet record, and, under ``last``, one that
     holds it more than twice where a condition reads an earlier value
     of it.

     A negative instance reads an earlier value: -1 the value recorded
     before the latest, -2 the one before that, counting every value
     recorded, whatever recorded it, as the user ruled on 2026-12-22
     (3.4.4 settles it outside the container; `reading-undefined-90`_
     covers a reference inside it). The table keeps each such
     parameter's earlier values in a ring, as deep as the furthest
     reference reaches, made with the table. How far back a reference
     may reach is bounded when the document is read: 1024 values by
     default, ``Options::history_depth`` (``history_depth`` in C and
     Python) raising or lowering it; a document that reaches further is
     refused, naming the option. Until that many values have
     come there is no value, which the context's ``no-value-yet-``
     reading decides, whether or not the parameter has an
     ``initialValue`` (`undefined 129`_); whether its ``initialValue``
     is one of the earlier values is ``--resolve-open
     initial-in-history``'s point (`reading-undefined-37`_).
     ``CvtLook::earlier(slot, back)`` gives one to the program.

     The generated codecs keep no table, so they refuse each of
     these conditions as not supported, the refusal saying that the
     document is valid; ``--skip-unsupported`` drops such an alarm or
     condition alone, and keeps the packet.

     ``--match-implementation include-condition-outside-packet:yamcs``
     reads a telemetry entry's ``IncludeCondition`` as Yamcs does,
     departing from the Green Book, in the run-time codec and the
     generated codecs alike: a comparison on such a parameter is
     false, so a ``ComparisonList`` or ``ANDedConditions`` that holds one
     is false, ``ORedConditions`` are decided by their other terms, and
     an entry whose condition is then false is left out of the packet.
     Each such comparison gives a warning when the document is read,
     naming the container, the entry and the parameter, where Yamcs gives
     none; since the comparison is false whatever the packet holds, one
     warning at read time says all that decoding would. An entry left
     out carries nothing, so a later condition on one of its parameters
     is read the same way, as Yamcs finds it undefined too. A segment
     entry (``ParameterSegmentRefEntry``, ``ContainerSegmentRefEntry``,
     ``StreamSegmentEntry``) that would be left out is refused, as
     leaving out one part of a value laid out in segments is not built.
     A ``RestrictionCriteria`` and the other conditions above are read
     under it as without it.

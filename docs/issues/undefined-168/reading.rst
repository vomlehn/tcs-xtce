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
     says. Such a document is valid. tcs-xtce keeps no values from one
     packet to the next yet, which that needs, so the reading is listed
     under `Not implemented`_, beside ``forward-condition:history``, and
     each of these conditions on such a parameter is refused as not
     supported, the refusal saying that the document is valid:

     * a telemetry entry's ``IncludeCondition``, and a container's
       ``RestrictionCriteria``;
     * a command container entry's ``IncludeCondition`` on a parameter
       (one on an argument no entry places is `undefined 171`_'s);
     * a context calibrator's ``ContextMatch``, and a ``DiscreteLookup``'s
       criteria;
     * an alarm's ``AlarmConditions`` or ``ContextMatch``, and a
       ``ValidityCondition``. ``--skip-unsupported`` drops such an alarm
       or condition alone, and keeps the packet.

     There is no ``--resolve-open`` option for any of them.

     ``--match-implementation include-condition-outside-packet:yamcs``
     reads a telemetry entry's ``IncludeCondition`` as Yamcs does,
     departing from the Green Book: a comparison on such a parameter is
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
     A ``RestrictionCriteria`` and the other conditions above are
     refused under it as without it.

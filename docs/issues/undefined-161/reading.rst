161. .. _reading-undefined-161:

     **A condition on a parameter its packet doesn't carry**
     (`undefined 161`_). A parameter a packet carries is one that an
     entry before the condition, a container the packet includes or a
     base container's entries hold; one an entry after the condition
     holds is `contradictory 79`_'s, ``--resolve-open
     forward-condition``. A condition on any other parameter, one of
     another packet or one with no encoding, is refused as follows.

     A telemetry entry's ``IncludeCondition`` or a container's
     ``RestrictionCriteria`` on such a parameter is refused as not
     supported yet. The Green Book settles them (660.1-G-2, 5.8.3 and
     5.8.4, p. 5-29): the reference is the parameter's value in "a
     conceptual received telemetry table", its last value received in
     any packet, or a session variable, and tcs-xtce follows it, as
     `Where the Element Description settles a point`_ says; but it keeps
     no values from one packet to the next, which that needs, so the
     reading is listed under `Not implemented`_. There is no
     ``--resolve-open`` option for them, and the refusal says the
     document is not supported, not that it is invalid.

     ``--match-implementation condition-outside-packet:yamcs`` reads a
     telemetry entry's ``IncludeCondition`` as Yamcs does, departing
     from the Green Book: a comparison on such a parameter is false, so
     a ``ComparisonList`` or ``ANDedConditions`` that holds one is false,
     ``ORedConditions`` are decided by their other terms, and an entry
     whose condition is then false is left out of the packet. Each such
     comparison gives a warning when the document is read, naming the
     container, the entry and the parameter, where Yamcs gives none;
     since the comparison is false whatever the packet holds, one
     warning at read time says all that decoding would. An entry left
     out carries nothing, so a later condition on one of its parameters
     is read the same way, as Yamcs finds it undefined too. A segment
     entry (``ParameterSegmentRefEntry``, ``ContainerSegmentRefEntry``,
     ``StreamSegmentEntry``) that would be left out is refused, as
     leaving out one part of a value laid out in segments is not built.
     A ``RestrictionCriteria`` is refused under it as without it.

     An alarm's ``AlarmConditions`` or ``ContextMatch``, or a
     ``ValidityCondition``, on such a parameter is refused as
     unsupported (``--resolve-open condition-outside-packet:reject``),
     the only resolution, as the Green Book's reading covers only the
     two above and no known implementation reads these otherwise. Added
     after tcs-xtce 0, which refused all of these as values not decoded
     before the condition, the point keeps ``reject`` under
     ``all:tcsxtce-0``.

     A command container's ``IncludeCondition``, a context calibrator's
     ``ContextMatch`` and a lookup's criteria on such a parameter are
     still refused as a value not decoded before them.

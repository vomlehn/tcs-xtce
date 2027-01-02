69. .. _reading-undefined-69:

    **What a ParameterSet's ParameterRef includes** (`undefined 69`_).
    A ``ParameterRef`` gives the parameter it names a second name, its
    own, in the SpaceSystem that holds the ``ParameterRef``: a reference
    there, or from a SpaceSystem within it, finds the parameter as it
    would one declared there, by the same rules (see
    `reading-contradictory-29`_). It is the same parameter, compiled once,
    where it is defined, not a copy.

    What stays open is read two ways. By default, ``--resolve-open
    parameter-set-ref:reject``, tcs-xtce refuses as unsupported a
    ``ParameterRef`` that would give a SpaceSystem a name a parameter
    declared there, or another ``ParameterRef``, has already, and one that
    names a parameter only another ``ParameterRef`` includes.
    ``--resolve-open parameter-set-ref:also-here`` makes the name had
    already an issue in the document, and follows a ``ParameterRef``
    naming another to the parameter at the end of the chain. Under either
    reading, a chain that loops is refused as a loop, naming each link,
    as is a ``ParameterRef`` that names the name it gives itself, such as
    ``parameterRef="/Sat/X"`` in SpaceSystem ``Sat``, a loop of one link:
    neither reaches a parameter, and what XTCE leaves open doesn't arise.
    The run-time codec's lookups by name (``Mission::parameter`` and the
    like) find a parameter by its own path only.

    Why the parameter is found there with no option: the schema says a
    ``ParameterRef`` is used "to include a Parameter defined in another
    sub-system in this sub-system" (XTCE 1.3 schema, ``ParameterSetType``,
    line 5505; 1.2, line 5150), and the Element Description says it imports
    the parameter "into this SpaceSystem ParameterSet" (660.1-G-2, 4.3.3.1,
    p. 4-121), which makes it an item of that SpaceSystem for its name rules
    (3.3.1, p. 3-2); its example in 5.8.2 (p. 5-28, Figure 5-5) treats a
    parameter a ``ParameterRef`` includes as present where it is included.
    Earlier versions offered the reading ``ignore`` of
    ``parameter-set-ref``, tcs-xtce 0's reading, under which a
    ``ParameterRef`` had no effect on names; nothing gives it that effect,
    and it is gone, so ``all:tcsxtce-0`` finds the parameter through it too.

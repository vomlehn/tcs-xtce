16. .. _reading-ambiguous-16:

    **Which SpaceSystems an algorithm's name spans** (`ambiguous 16`_).
    By default, tcs-xtce refuses algorithms of one name defined in two
    SpaceSystems, where the readings differ, as unsupported; in one
    SpaceSystem the two readings agree. ``--resolve-open
    algorithm-scope:mission`` takes them as one algorithm across the
    mission, and ``algorithm-scope:space-system`` as one in each
    SpaceSystem. The application supplies a function by the algorithm's
    name, as ``algorithms()`` lists it: the name alone, or under
    ``algorithm-scope:space-system`` its qualified name, such as
    ``/Sat/Sub/X``.

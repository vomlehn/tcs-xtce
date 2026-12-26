17. .. _reading-ambiguous-17:

    **Whether the name or an** ``ExternalAlgorithmSet`` **says which code
    an algorithm is** (`ambiguous 17`_). tcs-xtce knows an algorithm's
    function by its name. By default it refuses, as unsupported, where
    reading the ``ExternalAlgorithmSet`` would differ: definitions of one
    name whose external algorithms differ (in ``implementationName`` or
    ``algorithmLocation``), and an external algorithm given for two
    names. ``--resolve-open external-algorithms:name`` goes by the name
    alone, as the external algorithms are for other ground systems.

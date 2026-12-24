28. .. _reading-incomplete-28:

    **A** ``readOnly`` **parameter in a** ``ParameterToSet``
    (`incomplete 28`_). By default tcs-xtce refuses, as unsupported, a
    meta-command whose ``ParameterToSet``, its own or a base's, sets a
    parameter whose ``readOnly`` is true (``--resolve-open
    read-only-set:reject``). ``read-only-set:refuse-set`` would accept
    the document and refuse each such set when it is to be made, and
    ``read-only-set:before-reception-only`` would allow such a set until
    the parameter's first value has come and refuse it after. Both are
    refused as not implemented: tcs-xtce gives a ``ParameterToSet`` to
    the application as data and never carries it out, and knowing
    whether a value has come needs a processor that keeps values from
    packet to packet. A program that gives a value to pack, with
    ``Store::set`` or its C and Python bridges, is the data source of
    the packet it packs, so no reading refuses that.

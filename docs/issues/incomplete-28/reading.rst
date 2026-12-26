28. .. _reading-incomplete-28:

    **A** ``readOnly`` **parameter in a** ``ParameterToSet``
    (`incomplete 28`_). tcs-xtce refuses, as unsupported, a
    meta-command whose ``ParameterToSet``, its own or a base's, sets a
    parameter whose ``readOnly`` is true (``--resolve-open
    read-only-set:reject``, its only resolution): no other reading is
    reasonable, as the user decided (2026-12-25), since the XTCE 1.3
    schema's annotation of ``readOnly`` (``ParameterPropertiesType``,
    line 1077) makes such a parameter non-settable by anything that
    does not represent its data source, and a command's
    ``ParameterToSet`` does not represent it. Accepting the document and
    refusing each such set when it is to be made, or allowing such a
    set until the parameter's first value has come, would each let a
    document name a set that the schema says may not be made. A program
    that gives a value to pack, with ``Store::set`` or its C and Python
    bridges, is the data source of the packet it packs, so this refusal
    doesn't touch that.

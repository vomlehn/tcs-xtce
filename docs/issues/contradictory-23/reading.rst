23. .. _reading-contradictory-23:

    **Referring to a meta-command's** ``CommandContainer``
    (`contradictory 23`_). tcs-xtce allows a command's
    ``ContainerRefEntry`` to one. A ``ContainerRefEntry`` or
    ``BaseContainer`` in telemetry that names one is rejected
    (``--resolve-open telemetry-command-container:reject``, its only
    resolution): no reasonable reading exists, as telemetry holds
    parameters, and nothing says what an argument entry decoded from
    telemetry would be the value of. A ``CommandContainer`` of a
    meta-command without a ``BaseMetaCommand`` that extends another
    meta-command's is `undefined 73`_.

    A ``CommandContainerSet`` container whose ``BaseContainer`` names a
    meta-command's ``CommandContainer`` is what the Element Description
    calls "legal" (660.1-G-2, 4.4.6.2, p. 4-181) and the schema forbids,
    as that container "is private" (XTCE 1.3 schema, ``MetaCommandType``,
    line 2039); nor does either say whose arguments the extended
    container's ``ArgumentRefEntry`` elements then hold. By default
    tcs-xtce refuses such a container as unsupported (``--resolve-open
    command-container-extend:reject``); tcs-xtce 0 refused it too. Under
    ``command-container-extend:own-arguments``, which follows the Element
    Description, a command that includes or extends the
    ``CommandContainerSet`` container holds the extended container
    first, its ``ArgumentRefEntry`` elements taken as that command's own
    arguments of the same names, refusing one it hasn't, as
    ``foreign-command-container:own-arguments`` takes them
    (`reading-undefined-73`_); what that container extends in turn is
    read as ``foreign-command-container`` says, and its meta-command must
    have no ``BaseMetaCommand``. Generated code and the run-time codec
    read it alike. A ``CommandContainerSet`` container a command repeats
    is refused under ``own-arguments`` (see `Known limitations`_).

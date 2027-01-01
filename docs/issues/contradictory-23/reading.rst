23. .. _reading-contradictory-23:

    **Referring to a meta-command's** ``CommandContainer``
    (`contradictory 23`_). tcs-xtce allows a command's
    ``ContainerRefEntry`` to one. It refuses, as unsupported, a
    telemetry container whose ``ContainerRefEntry`` or ``BaseContainer``
    names one, and a ``CommandContainerSet`` container whose
    ``BaseContainer`` names one, with a message saying the container is
    private to its meta-command. A ``CommandContainer`` of a meta-command
    that extends another meta-command's without naming it as its
    ``BaseMetaCommand`` is refused the same way (`undefined 73`_).

    Why no option: the schema's annotation of ``MetaCommandType`` says
    a meta-command's ``CommandContainer`` "is private except as referred
    to in BaseMetaCommand" (XTCE 1.3 schema, line 2039; XTCE 1.2 schema,
    line 1975), so extending it from anywhere else names something XTCE
    doesn't let it name. The Element Description's "It is legal to use
    NameReference to extend ... a MetaCommand/CommandContainer"
    (660.1-G-2, 4.4.6.2, p. 4-181) doesn't contradict that: a
    ``NameReference`` can name such a container from a meta-command that
    extends it through ``BaseMetaCommand``, the one use the schema
    allows. Nor does any source say whose arguments the container's
    ``ArgumentRefEntry`` elements would hold elsewhere: telemetry has no
    arguments, and a ``CommandContainerSet`` container belongs to no
    meta-command. The refusal isn't a finding that the document is
    invalid, as the rule is in an annotation, not in the schema's types;
    it is a refusal to give the reference a meaning XTCE doesn't. It
    replaces the ``--resolve-open`` issues
    ``telemetry-command-container`` and ``command-container-extend``,
    whose ``own-arguments`` reading is gone.

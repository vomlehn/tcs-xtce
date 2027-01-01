80. .. _reading-contradictory-80:

    ``CommandContainer`` **extending another than its**
    ``BaseMetaCommand``'s (`contradictory 80`_). A ``CommandContainer``
    of a meta-command with a ``BaseMetaCommand`` whose ``BaseContainer``
    names another meta-command's ``CommandContainer`` than its
    ``BaseMetaCommand``'s (or, through bases with no ``CommandContainer``
    of their own, theirs) is always refused as unsupported, whatever the
    options: the schema makes a meta-command's ``CommandContainer``
    private "except as referred to in BaseMetaCommand" (XTCE 1.3
    schema, ``MetaCommandType``, line 2039), so XTCE gives such a
    reference no meaning. The Element Description's "A
    MetaCommand/CommandContainer can extend another
    MetaCommand/CommandContainer" (660.1-G-2, 4.4.5.2.4.1, p. 4-165),
    read as covering this case, conflicts with the schema; tcs-xtce
    follows the schema, as the XTCE 1.3 specification makes the schema
    its normative part (clause 2, p. 1, and 6.3, p. 16), and 660.1-G-2 is
    an Informational Report.

    Where the ``BaseContainer`` names a container of a
    ``CommandContainerSet`` or of telemetry, the point is open: such a
    document is refused by default (``--resolve-open
    command-base-other:reject``), as the schema's annotation of the
    ``BaseContainer`` (XTCE 1.3 schema, line 1883) says that it names the
    ``BaseMetaCommand``'s container, while the generic meaning of a
    ``BaseContainer``, to extend the container it names (XTCE 1.3 schema,
    ``BaseContainerType``, line 442; XTCE 1.3, 6.1.3.2.3, p. 15), allows
    any container. The document is not invalid: the annotation is
    documentation, and no validity rule of the schema or its ``appinfo``
    forbids it, though the Element Description calls the reference to the
    parent's container "required by the XTCE syntax" (660.1-G-2,
    4.4.5.2.4.1, p. 4-165). ``command-base-other:named`` takes the
    container named as its only base, as the Element Description's
    4.4.5.2.4.6 (p. 4-167) allows "another SequenceContainer or
    CommandContainerSet/CommandContainer", and its inheritance rules
    then give the meaning: the packet is that container's entries, then
    its own, and the ``BaseMetaCommand``'s container isn't included,
    though its arguments and argument assignments are still inherited
    (660.1-G-2, 4.4.5.2.3.4, rule c), and Table 4-20, p. 4-164). A
    command that includes such a meta-command's container reads it the
    same way.

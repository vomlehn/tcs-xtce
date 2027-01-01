* - ``command-base-other``
  - ``reject``
  - A ``CommandContainer`` of a meta-command with a
    ``BaseMetaCommand`` that extends a container of a
    ``CommandContainerSet`` or of telemetry, rather than its
    ``BaseMetaCommand``'s, is refused as unsupported, as XTCE's
    documents disagree on whether it is allowed, and don't say
    whether the ``BaseMetaCommand``'s container is then included too
    (`contradictory 80`_). One that extends another meta-command's
    container is refused under every reading.
* -
  - ``named``
  - The container it names is its only base; the
    ``BaseMetaCommand``'s container isn't included (see
    `reading-contradictory-80`_). Source: the schema's type of
    ``BaseContainer``, which takes any container, and the Element
    Description's 4.4.5.2.4.6 and inheritance rules.

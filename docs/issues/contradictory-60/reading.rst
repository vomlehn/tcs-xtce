60. .. _reading-contradictory-60:

    **A message's container and its** ``BaseContainer`` (`contradictory 60`_).
    By default tcs-xtce refuses as unsupported a message whose container
    has a ``BaseContainer`` that lays out values or has
    ``RestrictionCriteria`` (``--resolve-open message-container:reject``),
    where the readings differ: the schema's, that the message is its
    container with its bases' entries, and the Element Description's,
    that a ``BaseContainer`` "should be ignored for Message" (660.1-G-2,
    4.3.5, p. 4-155). A base that lays out nothing and has no criteria
    reads the same either way, and is taken.

    ``--resolve-open message-container:with-base`` takes the schema's
    reading, tcs-xtce 0's: the message is generated as a packet derived
    from its container, with the bases' entries and criteria.
    ``message-container:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.

    The Element Description's reading, the container's own entries alone,
    is not offered yet: the message would be a packet of its own, chosen
    by criteria on its own values, which the generated code and the
    run-time codec don't yet check after a packet's entries.

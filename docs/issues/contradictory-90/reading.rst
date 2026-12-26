90. .. _reading-contradictory-90:

    **The order of a base meta-command's transmission constraints**
    (`contradictory 90`_). By default tcs-xtce refuses as unsupported a
    meta-command along whose chain of base meta-commands, its own
    included, more than one meta-command gives a
    ``TransmissionConstraintList`` (``--resolve-open
    sending-inheritance:reject``), as the readings order them differently
    only there. ``sending-inheritance:inherit`` puts the meta-command's own
    constraints first, then each base's in turn, as the Element
    Description's Table 4-20 says; it was tcs-xtce 0's reading, which
    ``sending-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    ``sending-inheritance:base-first`` puts each base's first, the
    furthest base's first, then the meta-command's own, as the schema's
    ``TransmissionConstraintListType`` says (XTCE 1.3 schema, line 2394;
    XTCE 1.2, line 2320; XTCE 1.1, line 1013). Where one meta-command
    alone gives constraints, every reading takes them as they are. An
    ``Interlock`` and alarm suspensions are inherited as
    `reading-undefined-57`_ says, under every reading.

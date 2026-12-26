24. .. _reading-contradictory-24:

    **Whether** ``ArgumentAssignmentList`` **is required**
    (`contradictory 24`_). tcs-xtce follows the schema, whose
    ``ArgumentAssignmentList`` has ``minOccurs="0"``: it may be left out,
    and the derived meta-command then assigns none of its bases'
    arguments. The annotation of ``BaseMetaCommandType`` calls the list
    required. The readings differ on a ``BaseMetaCommand`` with no
    ``ArgumentAssignmentList``; one that assigns only some of the base's
    arguments is valid under both, as the list, when given, needs only
    one ``ArgumentAssignment``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open base-assignments:reject``); the reading
    above is ``base-assignments:optional``, which
    ``base-assignments:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

24. .. _reading-contradictory-24:

    **Whether** ``ArgumentAssignmentList`` **is required**
    (`contradictory 24`_). tcs-xtce takes a ``BaseMetaCommand`` with no
    ``ArgumentAssignmentList``, always: the derived meta-command then
    assigns none of its bases' arguments. One that assigns only some of
    the base's arguments is taken too, as the list, when given, needs
    only one ``ArgumentAssignment``.

    Why no option: the schema gives ``ArgumentAssignmentList``
    ``minOccurs="0"`` (XTCE 1.3 schema, line 1760; XTCE 1.2 schema, line
    1701), and no ``appinfo`` rule requires it. The specification makes
    the schema and its ``appinfo`` rules what a compliant document must
    meet (XTCE 1.3, clause 2, p. 1, and 6.3, p. 16), so the annotation of
    ``BaseMetaCommandType`` that calls the list required (XTCE 1.3
    schema, line 1757; XTCE 1.2 schema, line 1698), which is
    documentation, makes no document without it invalid. The Element
    Description agrees: a child's assignments apply "if present"
    (660.1-G-2, Table 4-20, p. 4-164), and two of its examples derive a
    meta-command without the list (4.4.5.2.4.1, p. 4-165, and 5.6.3.2, p.
    5-23). Earlier versions had a ``--resolve-open`` option for the
    point, ``base-assignments``, which refused such a meta-command by
    default; its reading ``optional``, tcs-xtce 0's, is what tcs-xtce now
    always does.

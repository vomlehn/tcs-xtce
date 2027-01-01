90. .. _reading-contradictory-90:

    **The order of a base meta-command's transmission constraints**
    (`contradictory 90`_). A meta-command's transmission constraints come
    after its bases', the furthest base's first, then each nearer base's
    in turn, then its own. An ``Interlock`` and alarm suspensions are
    inherited as `reading-undefined-57`_ says.

    Why no option: the schema's ``TransmissionConstraintListType`` says
    a derived command's constraints are "Appended to the
    TramsmissionConstraint List of the base command" (XTCE 1.3 schema,
    line 2394; XTCE 1.2, line 2320), and the specification says nothing
    against it; only the informative Element Description's Table 4-20
    puts them first (660.1-G-2, p. 4-164), and where it contradicts the
    normative text, the normative text is followed. The
    ``--resolve-open`` issue ``sending-inheritance``, with its ``reject``
    and ``inherit`` readings, is gone; ``base-first`` is what tcs-xtce
    does. Its ``tcsxtce-0`` pin, ``inherit``, went with it: tcs-xtce 0
    put the meta-command's own constraints first.

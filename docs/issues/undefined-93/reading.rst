93. .. _reading-undefined-93:

    **Who fills in an error check's field when encoding**
    (`undefined 93`_). Decoding computes the check and refuses a packet
    whose field differs, with ``BadChecksum``, under every reading: the
    point is about encoding only. Refusing a document isn't offered, as
    it would refuse nearly every document with a check, telemetry as well
    as commands, though only encoding relies on the point.

    By default (``--resolve-open check-encode:reject``) the generated
    code has no field for the check and computes it, as there is nothing
    the program could give; the run-time codec computes it where the
    program leaves the field unset, and refuses to pack where the program
    set it, with ``CheckGiven`` (``XTCE_DYN_ERROR_CHECK_GIVEN`` in C),
    whatever the value, as only there do the readings differ.

    ``check-encode:compute`` computes the check and writes it into the
    field, as the example command of 660.1-G-2 (9.3.2.2, p. 9-6) says of
    its checksum, that the system calculates it and inserts it; the
    run-time codec takes a value the program set that agrees with the one
    computed, and refuses one that differs with ``Computed``. tcs-xtce 0
    did this; ``check-encode:tcsxtce-0`` and ``all:tcsxtce-0`` give it.

    ``check-encode:caller-value`` writes the value the program gives, as
    for any other field: the generated struct has a field for it, and the
    run-time codec refuses a packet whose field is unset with ``Unset``.
    It is for a program that computes the check itself, or that sends a
    wrong one on purpose, to test a receiver. Source: the XTCE 1.3
    schema's annotation of the ``parameterRef`` of ``ChecksumType``,
    ``CRCType``, ``ParityType`` and ``XORType``, which says that not
    every implementation creates the field from the definition.

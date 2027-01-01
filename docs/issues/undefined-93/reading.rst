93. .. _reading-undefined-93:

    **Who fills in an error check's field when encoding**
    (`undefined 93`_). Encoding computes the check and writes it into the
    field: the generated code has no field for the check, and the
    run-time codec computes it where the program leaves the field unset,
    takes a value the program set that agrees with the one computed, and
    refuses one that differs with ``Computed`` (``XTCE_DYN_ERROR_COMPUTED``
    in C). Decoding computes the check and refuses a packet whose field
    differs, with ``BadChecksum``.

    Why no option: the schema settles it. The annotation of the
    ``parameterRef`` of ``ChecksumType``, ``CRCType``, ``ParityType`` and
    ``XORType`` (XTCE 1.3 schema, lines 2543, 3972, 4218 and 5720) says
    the parameter holds the value of the check computed over the
    container, so a field holding another value contradicts it; its
    remark that not every implementation creates the field explains why
    the attribute may be left out, not what the field holds. The Element
    Description's example command agrees: the system works out its
    checksum and puts it in the packet (660.1-G-2, 9.3.2.2, p. 9-6). Earlier
    versions had a ``--resolve-open`` option, ``check-encode``, which by
    default refused to pack where the program set the field
    (``CheckGiven``, ``XTCE_DYN_ERROR_CHECK_GIVEN``, now gone); its
    reading ``compute``, tcs-xtce 0's, is what tcs-xtce now always does,
    and its reading ``caller-value``, writing what the program gives, is
    gone: sending a wrong check on purpose, to test a receiver, departs
    from XTCE rather than reading it.

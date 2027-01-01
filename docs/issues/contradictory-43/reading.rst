43. .. _reading-contradictory-43:

    **The stream example's sync pattern** (`contradictory 43`_). tcs-xtce
    truncates a ``SyncPattern``'s ``pattern`` from the left to its
    ``patternLengthInBits``, always, dropping its most significant bits,
    so the Element Description's example pattern ``1ACFFC1D`` with a
    length of 8 is ``1D`` (see Streams under `Supported XTCE`_). A
    document that means the whole marker gives ``patternLengthInBits``
    its whole length.

    Why no option: both schemas say that the pattern, and the mask, are
    truncated from the left to their lengths (XTCE 1.3 schema,
    ``SyncPatternType``'s ``patternLengthInBits``, line 3107, and
    ``maskLengthInBits``, line 3102; XTCE 1.2 schema, lines 2964 and
    2959), and the same schema says what truncating from the left
    means, for a binary ``initialValue``: "Extra bits are truncated from
    the MSB (leftmost)" (XTCE 1.3 schema, ``BinaryDataType``, lines 3351
    and 3365; XTCE 1.2 schema, lines 3198 and 3212), as the Element
    Description does (660.1-G-2, 4.3.2.4.5.2, p. 4-90). The Element
    Description's stream example conflicts with it: it gives the 32-bit
    marker ``1ACFFC1D`` a ``patternLengthInBits`` of 8, and surely means
    the whole marker (660.1-G-2, 4.3.6, p. 4-156). tcs-xtce follows the
    schema: the XTCE 1.3 specification makes the schema its normative
    part (clause 2, p. 1, and 6.3, p. 16), and 660.1-G-2 is an
    Informational Report. Earlier versions had a ``--resolve-open``
    option for the point, ``sync-pattern-length``, which refused such a
    pattern by default; its reading ``truncate-left``, tcs-xtce 0's, is
    what tcs-xtce now always does.

39. .. _reading-contradictory-39:

    **The default** ``oneStringValue`` **and** ``zeroStringValue``
    (`contradictory 39`_). tcs-xtce takes a boolean type's
    ``oneStringValue`` and ``zeroStringValue`` to be ``True`` and
    ``False`` where it leaves them out, always (see Booleans under
    `Supported XTCE`_): a boolean held as a string without them is
    written ``True`` or ``False``, and a value written ``True`` in the
    document is the value true. A value written ``true`` for such a type
    is an ``xs:boolean`` and not one of its strings, which
    ``--resolve-open boolean-values`` decides (`reading-ambiguous-8`_).

    Why no option: every version of the schema gives the two attributes
    the defaults ``True`` and ``False`` (XTCE 1.3 schema,
    ``BooleanDataType``, lines 3408 and 3413, and
    ``ArgumentBooleanDataType``, lines 3383 and 3388; XTCE 1.2 schema,
    lines 3255 and 3260), which are what a document that leaves them out
    has, and the annotations there say the same. The Element Description
    conflicts with them: it gives ``true`` and ``false`` as the defaults
    (660.1-G-2, 4.3.2.4.7.2 and 4.3.2.4.7.3, p. 4-98). tcs-xtce follows
    the schema: the XTCE 1.3 specification makes the schema its
    normative part (clause 2, p. 1, and 6.3, p. 16), and 660.1-G-2 is an
    Informational Report. Earlier versions had a ``--resolve-open``
    option for the point, ``boolean-strings``, which refused a document
    that relied on it by default; its reading ``capitalized``, tcs-xtce
    0's, is what tcs-xtce now always does, and its reading ``lowercase``
    is gone.

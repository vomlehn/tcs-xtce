10. .. _reading-undefined-10:

    **How a** ``FixedValueEntry`` **is ordered, and whether it is
    checked** (`undefined 10`_). tcs-xtce writes it big endian, most
    significant bit first, as the schema's "The value provided should be
    in network byte order for encoding" says (XTCE 1.3 schema,
    ``ArgumentFixedValueEntryType``, line 346).

    Nothing says whether decoding checks that a packet's bits hold the
    value. Under ``--resolve-open fixed-value-check:ignore``, tcs-xtce
    0's reading, tcs-xtce's own, decoding reads the bits and ignores
    them. Under ``fixed-value-check:check``, tcs-xtce's own, decoding
    refuses a packet whose bits differ from the value, each repeat's of a
    repeated entry, with ``InvalidValue``, in generated code and the
    run-time codec alike. The bits between repeats are checked only as
    ``--resolve-open unused-bits`` says.

    By default tcs-xtce refuses a ``FixedValueEntry`` as unsupported
    (``--resolve-open fixed-value-check:reject``), as the readings differ
    on every packet that holds one; the reading of tcs-xtce 0 is
    ``fixed-value-check:ignore``, which ``fixed-value-check:tcsxtce-0``
    and ``all:tcsxtce-0`` give too.

26. .. _reading-contradictory-26:

    **The default of** ``minConformance`` (`contradictory 26`_). tcs-xtce:
    1, the XTCE 1.3 schema's default; ``--resolve-open
    min-conformance:min-violations`` takes ``minViolations``, as the
    annotation says and XTCE 1.2 alone does.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open min-conformance:reject``); the reading above
    is ``min-conformance:one``, which ``min-conformance:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

    An XTCE 1.2 document is read with ``minViolations`` as its alarm's
    ``minConformance`` where it gives none, with no option: the 1.2
    schema gives ``minConformance`` no default and says an absent one "is
    treated as being equal to minViolations" (XTCE 1.2 schema,
    ``AlarmType``, lines 5444 and 5446), so the point doesn't arise
    there. tcs-xtce writes that value into the document as it converts it
    to XTCE 1.3 (see `Reading XTCE 1.2`_), so the readings above apply to
    XTCE 1.3 documents only.

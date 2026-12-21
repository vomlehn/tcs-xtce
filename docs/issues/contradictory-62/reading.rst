62. .. _reading-contradictory-62:

    ``SystemName`` **on an argument** (`contradictory 62`_). tcs-xtce follows
    the schema, whose reader refuses a ``SystemName`` on an argument.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), which gives ``SystemName`` only to ``ParameterProperties`` and
    ``MetaCommand`` (XTCE 1.3 schema, lines 1049 and 2049), so an argument with
    one is invalid, with nothing to read.

70. .. _reading-contradictory-70:

    **Aliases in references** (`contradictory 70`_). tcs-xtce follows the
    XTCE 1.3 schema and the Element Description: no reference names an
    item through an alias, and a reference with ``:`` names nothing,
    which is an issue; ``--resolve-open alias-refs:namespace`` reads it
    as ``namespace:alias``, as the XTCE 1.3 specification allows.

    The check of every document against the XTCE 1.3 schema, which comes
    before reading it (see `Checking documents against OMG's schema`_),
    refuses a reference with ``:`` by default, naming
    ``alias-refs:namespace``. Under ``alias-refs:namespace``, the check
    leaves to the reader each reference the schema's pattern refuses
    only for its aliases: one that has a ``:`` and that the pattern
    allows once each step's ``namespace:`` is read as one character of a
    name, so that ``ops:v2:T1`` is judged as ``NT1``. Whether an alias of
    one character may have an index or a member after it is left to
    ``--resolve-open path-short-name`` (`contradictory 89`_), as for any
    name.

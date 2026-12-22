47. .. _reading-contradictory-47:

    **The names of the integer encodings** (`contradictory 47`_).
    tcs-xtce reads the XTCE 1.2 and 1.3 schemas' names, ``unsigned``,
    ``twosComplement``, ``signMagnitude``, ``onesComplement``, ``BCD`` and
    ``packedBCD`` (see Integer encoding under `Supported XTCE`_). Its
    editor, tcs-xtcee, writes XTCE 1.1's ``twosCompliment`` and
    ``onesCompliment`` as ``twosComplement`` and ``onesComplement`` when
    it converts a document from XTCE 1.1, and back when it converts one to
    XTCE 1.1 (see `Converting between versions
    <tcs-xtcee.html#converting-between-versions>`__ in the tcs-xtcee
    manual).

    tcs-xtce refuses the other spellings -- the Element Description's
    ``signedMagnitude`` (Tables 4-6 and 4-15) and ``signed`` (Table
    4-18), and XTCE 1.1's ``twosCompliment`` and ``onesCompliment`` --
    as its check against the schema does, as an issue in the document,
    saying where each comes from and what the schema calls it. Refusal is
    the only choice, as no reading is reasonable: reading one as a schema
    name would accept a document that every XTCE schema refuses, and so
    contradict the schema, which tcs-xtce never does.

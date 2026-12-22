10. .. _reading-contradictory-10:

    **An enumeration's value written as a number** (`contradictory 10`_).
    tcs-xtce takes a label, and otherwise reads the value as an integer,
    so a label that is itself a number wins over the value;
    ``--resolve-open enum-number`` chooses otherwise.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open enum-number:reject``); the reading above is
    ``enum-number:label-first``, which ``enum-number:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

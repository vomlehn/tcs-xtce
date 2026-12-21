39. .. _reading-contradictory-39:

    **The default** ``oneStringValue`` **and** ``zeroStringValue``
    (`contradictory 39`_). tcs-xtce follows the schema: ``True`` and
    ``False`` by default (see Booleans under `Supported XTCE`_);
    ``--resolve-open boolean-strings:lowercase`` takes the Element
    Description's ``true`` and ``false``.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open boolean-strings:reject``); the reading above
    is ``boolean-strings:capitalized``, which ``boolean-strings:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

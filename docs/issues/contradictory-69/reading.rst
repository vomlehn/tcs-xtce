69. .. _reading-contradictory-69:

    **The Header's** ``validationStatus`` (`contradictory 69`_). tcs-xtce
    follows the schema, whose reader takes only its values, and otherwise
    ignores the ``Header``.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), whose enumeration decides the values (XTCE 1.3 schema,
    ``ValidationStatusType``, line 5668), and tcs-xtce computes nothing from the
    ``Header``, so none of its output depends on the meaning.

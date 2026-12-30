52. .. _reading-contradictory-52:

    **Calibrators as named and aliased items** (`contradictory 52`_). tcs-xtce
    follows the schema, whose reader refuses an ``AliasSet`` on a calibrator.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), and the XTCE 1.3 schema's ``BaseCalibratorType`` (line 2791) has no
    ``AliasSet``; the Element Description describes XTCE 1.1's
    ``CalibratorType``, which matters only for XTCE 1.1 documents, which
    tcs-xtce doesn't read.

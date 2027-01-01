35. .. _reading-contradictory-35:

    **Whether** ``ValidRange`` **applies to the raw or the calibrated
    value** (`contradictory 35`_). For a type with no calibrator the two
    are the same. For a calibrated type tcs-xtce does as the range's (or
    its set's) ``validRangeAppliesToCalibrated`` says: left out or
    ``true``, the range applies to the calibrated value, and a size or
    count taken from the type is bounded through the calibrator;
    ``false``, it applies to the raw value. Decoding then checks the raw
    value read, as ``--resolve-open valid-range`` says; encoding checks
    the raw value the inverted calibrator gives, rounded as an integer
    encoding rounds it, so that a value encoded decodes again, and
    refuses one outside with ``OutOfRange``; and a size or count taken
    from the type is bounded by its encoding alone.

    Why no option: the schema gives the choice to the document, with
    ``validRangeAppliesToCalibrated`` on every ``ValidRange`` and
    ``ValidRangeSet``, default ``true`` (XTCE 1.3 schema, lines 3569,
    3642, 3796 and 3813), so a document that relies on either case says
    which it means. The Element Description's passages that put a range
    on the raw value, "before Calibration" (660.1-G-2, 4.3.2.4.4.2, p.
    4-86), and that call the attribute ignored (4.3.2.4.6.2, p. 4-94), are
    informative, and where they contradict the schema the schema is
    followed; they describe the case the attribute's ``false`` gives.
    The ``--resolve-open`` issue ``valid-range-domain``, with its
    ``reject`` and ``raw`` readings, is gone. tcs-xtce 0, which its
    ``tcsxtce-0`` pin followed, left a calibrated type's range marked
    ``false`` unchecked; tcs-xtce now checks it against the raw value.

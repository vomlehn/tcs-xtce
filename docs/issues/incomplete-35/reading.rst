35. .. _reading-incomplete-35:

    **The raw value of a value no packet gave** (`incomplete 35`_). Only
    the run-time codec reads a parameter from its current value table
    (`reading-undefined-168`_), and so only it meets the point: a
    condition that compares, from the table, the raw value
    (``useCalibratedValue="false"``) of a parameter whose raw value is
    kept apart from its value, one with a calibrator or a time. By
    default, ``raw-of-unencoded:reject``, such a condition is refused as
    unsupported when the mission is read, naming the parameter.
    ``raw-of-unencoded:tcsxtce-0`` and ``all:tcsxtce-0`` give ``reject``
    too: tcs-xtce 0 read no value from a table.

    Under ``raw-of-unencoded:no-value``, a value no packet gave, the
    parameter's ``initialValue`` or one the program set, reads as no
    value yet, which the condition's ``no-value-yet-`` point decides
    (`reading-undefined-129`_); a value a packet gave is compared by the
    raw value the packet held. ``raw-of-unencoded:encode``, working the
    raw value out through the inverse of the type's calibrator and its
    encoding, and refusing a value that doesn't come back exactly, is
    not implemented yet: giving it is an error.

    A raw value that is the value itself, as an uncalibrated integer's
    is, needs no reading, and is read from the table under every
    reading. For a parameter whose type has no data encoding,
    ``raw-no-encoding`` decides (`reading-incomplete-31`_).

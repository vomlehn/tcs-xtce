11. .. _reading-contradictory-11:

    **A value too large for what it is compared with**
    (`contradictory 11`_). tcs-xtce follows the annotations of the value
    itself: a value outside what the type's encoding holds, or outside
    its ``ValidRange``, is an issue, so ``300`` compared with an 8-bit
    unsigned value is refused (see Criteria under `Supported XTCE`_);
    ``--resolve-open compare-range:truncate`` cuts it to the field's bits,
    as the ``ComparisonType`` annotation says.

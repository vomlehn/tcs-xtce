* - ``compare-range``
  - ``reject``
  - A comparison's integer value outside what its field's encoding
    holds is refused as unsupported, as the annotations of the value
    itself say (`contradictory 11`_).
* -
  - ``truncate``
  - It is cut to the field's least significant bits, read as the
    field's encoding reads them, as the ``ComparisonType`` annotation
    says: ``300`` against an 8-bit unsigned field is ``44``, ``200``
    against an 8-bit two's complement one ``-56``. The cut value must
    still be in the ``ValidRange``. Values of BCD fields, and
    calibrated values compared as calibrated, aren't cut.

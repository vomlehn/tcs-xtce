* - ``raw-of-unencoded``
  - ``reject``
  - A condition that reads, from the current value table, the raw
    value (``useCalibratedValue="false"``) of a parameter whose raw
    value is kept apart from its value, a calibrated one or a time, is
    refused as unsupported (`incomplete 35`_): a value no packet gave,
    its ``initialValue`` or one the program set, has no raw value until
    something encodes it, and XTCE doesn't say what the condition reads
    then.
* -
  - ``encode``
  - The raw value is worked out as packing would, through the inverse
    of the type's calibrator and its encoding, and a value that doesn't
    come back exactly is refused. Source: tcs-xtce's own. Not
    implemented yet: giving it is an error until the run-time codec can
    work a raw value out as the table is read.
* -
  - ``no-value``
  - A value with no raw value reads as no value yet, which the
    condition's ``no-value-yet-`` point decides (`undefined 129`_), as
    Yamcs comes out (``MatchCriteriaEvaluatorFactory``, Yamcs 5.14.2).

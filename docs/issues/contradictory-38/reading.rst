38. .. _reading-contradictory-38:

    ``useCalibratedValue="false"`` **for parameters and commands**
    (`contradictory 38`_). tcs-xtce takes command arguments as it takes
    parameters: with ``useCalibratedValue="false"``, a comparison reads
    the raw value (see Criteria under `Supported XTCE`_);
    ``--resolve-open argument-calibrated:reversed-for-commands`` reverses
    it for arguments, as the Element Description does (660.1-G-2,
    3.4.3.2.6 b). Under ``reversed-for-commands`` a comparison without
    ``useCalibratedValue="false"`` takes its value as the argument's raw
    value, so a value an enumeration's raw value can't be, such as the
    label ``ON``, is refused when the document is read; the label's
    integer value is taken instead.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open argument-calibrated:reject``); the reading
    above is ``argument-calibrated:as-telemetry``, which
    ``argument-calibrated:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

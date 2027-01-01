38. .. _reading-contradictory-38:

    ``useCalibratedValue="false"`` **for parameters and commands**
    (`contradictory 38`_). tcs-xtce takes command arguments as it takes
    parameters: a comparison reads the calibrated value unless it says
    ``useCalibratedValue="false"``, when it reads the raw value (see
    Criteria under `Supported XTCE`_). So a comparison of an enumerated
    argument is written with its label, such as ``ON``.

    Why no option: the XTCE 1.3 schema settles it for arguments. Its
    ``ArgumentInstanceRefType`` says of ``useCalibratedValue`` that the
    calibrated value is "the default" (line 1558), and its
    ``ArgumentComparisonType`` is "Identical to ComparisonType" (line
    1370). The Element Description's reversed rule for "command
    parameters" (660.1-G-2, 3.4.3.2.6 b, p. 3-8) is about the
    ``Comparison`` element's ``parameterRef``, which names a parameter,
    never an argument, and the Green Book calls the parameters of
    ``CommandMetaData`` "command parameters" (2.2), so no text reverses
    it for arguments. Earlier versions had a ``--resolve-open`` option,
    ``argument-calibrated``, which refused a comparison on a calibrated
    argument by default; its reading ``as-telemetry``, tcs-xtce 0's, is
    what tcs-xtce now always does, and its reading
    ``reversed-for-commands`` is gone.

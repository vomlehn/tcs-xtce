* - ``set-on-failed``
  - ``reject``
  - A meta-command with a ``ParameterToSet`` whose
    ``setOnVerification`` is ``failed``, its own or one it inherits, is
    refused as unsupported, as XTCE doesn't say when the failed stage is
    reached (`undefined 154`_).
* -
  - ``failed-verifier``
  - The parameter is reported as set only when the command's
    ``FailedVerifier``, its own or a base's, passes (``failed_when``
    ``failed-verifier``); for a command without one,
    ``set-on-failed-unverified`` decides. A third reading,
    ``any-failure``, set whenever the command's verification ends in
    failure, is to come.

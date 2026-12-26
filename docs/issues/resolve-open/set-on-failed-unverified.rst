* - ``set-on-failed-unverified``
  - ``reject``
  - A meta-command with a ``ParameterToSet`` whose
    ``setOnVerification`` is ``failed``, and no ``FailedVerifier``, its
    own or a base's, is refused as unsupported, as the Element
    Description's assumption that a missing verifier's stage is reached
    would set it on a command also taken to complete
    (`undefined 155`_). Reached only where ``set-on-failed`` accepts the
    parameter to set.
* -
  - ``never``
  - The parameter is reported as never set (``failed_when`` ``never``).
* -
  - ``assumed``
  - The parameter is reported as set at the command's release, and not
    again if the command then fails (``failed_when`` ``at-release``).
    Source: the Element Description, 4.4.5.3.7, p. 4-178.

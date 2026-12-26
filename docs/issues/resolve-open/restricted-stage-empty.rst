* - ``restricted-stage-empty``
  - ``reject``
  - Under ``verifier-restricted:present-always``, a meta-command is
    refused as unsupported where an ``Interlock`` or an alarm suspension
    waits for a stage every verifier of which has an
    ``ArgumentRestrictionList`` (XTCE 1.3), or, under
    ``stage-without-verifier:assumed``, the first stage before it that
    has a verifier: XTCE doesn't say what the wait does when the command
    is sent with argument values every such list leaves out (`undefined
    157`_).
* -
  - ``never-reached``
  - The stage is never reached for those values: the wait ends only when
    the verifier's check window closes, as a failure. Source: tcs-xtce's
    own. Not implemented: giving it is an error until the report of a
    meta-command's waits has a field for it.
* -
  - ``released-at-timeout``
  - The wait is released when the verifier's check window closes.
    Source: tcs-xtce's own. Not implemented, as ``never-reached``.

* - ``restricted-stage-empty``
  - ``reject``
  - Under ``verifier-restricted:present-always``, a meta-command is
    refused as unsupported where an ``Interlock`` or an alarm suspension
    waits for, or a ``ParameterToSet`` is made at, a stage every
    verifier of which has an ``ArgumentRestrictionList`` (XTCE 1.3), or,
    under ``stage-without-verifier:assumed``, the first stage before it
    that has a verifier: XTCE doesn't say what the wait does, or whether
    the parameter is set, when the command is sent with argument values
    every such list leaves out (`undefined 157`_). As the other readings
    aren't built yet, such a document is refused under every option,
    ``all:tcsxtce-0`` included, though tcs-xtce 0.8.1 read it.
* -
  - ``never-reached``
  - The stage is never reached for those values: the wait ends only when
    the verifier's check window closes, as a failure, and the parameter
    to set isn't set. Source: tcs-xtce's
    own. Not implemented: giving it is an error until the report of a
    meta-command's waits has a field for it.
* -
  - ``released-at-timeout``
  - The stage is taken as reached when the verifier's check window
    closes: the wait is released, and the parameter to set is set, then.
    Source: tcs-xtce's own. Not implemented, as ``never-reached``.

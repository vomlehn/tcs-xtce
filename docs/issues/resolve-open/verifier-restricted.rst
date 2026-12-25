* - ``verifier-restricted``
  - ``reject``
  - A meta-command is refused as unsupported where a verifier with an
    ``ArgumentRestrictionList`` (XTCE 1.3) decides whether it has a
    verifier: every verifier of a stage that its ``Interlock`` or an
    alarm suspension waits for, or, under
    ``stage-without-verifier:assumed``, of the first stage before it
    that has one, or every ``FailedVerifier``, where a parameter to set
    at ``failed`` is accepted by ``set-on-failed:failed-verifier``. XTCE
    doesn't say whether a command sent with argument values the list
    leaves out has the verifier (`undefined 156`_).
* -
  - ``present-always``
  - The verifier counts as present whatever its list, as tcs-xtce did
    before the option. A wait for a stage every verifier of which has a
    list then reaches ``restricted-stage-empty`` (`undefined 157`_).

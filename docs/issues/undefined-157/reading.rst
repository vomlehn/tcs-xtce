157. .. _reading-undefined-157:

     **A wait for a stage whose every verifier leaves out the values
     sent** (`undefined 157`_). Under ``--resolve-open
     verifier-restricted:present-always`` (`reading-undefined-156`_), a
     meta-command whose ``Interlock`` or alarm suspension waits for, or
     whose ``ParameterToSet`` is made at (the user, 2026-12-31,
     Q-asv-2), a stage every verifier of which has an
     ``ArgumentRestrictionList`` --
     or, under ``stage-without-verifier:assumed``, the first stage before
     it that has a verifier -- is refused as unsupported by default
     (``--resolve-open restricted-stage-empty:reject``), as XTCE doesn't
     say what the wait does, or whether the parameter is set, when the
     command is sent with argument values every such list leaves out. Where
     the stage also has a verifier with no ``ArgumentRestrictionList``, the
     point doesn't arise and the document is read. Two further readings are
     not built yet (see `Not implemented`_):
     ``restricted-stage-empty:never-reached``, the stage never reached for
     those values, the wait ending only when the verifier's check window
     closes, as a failure, and the parameter not set; and
     ``restricted-stage-empty:released-at-timeout``, the stage taken as
     reached when that window closes, the wait released and the parameter
     set then. Both are tcs-xtce's own readings, as XTCE says nothing of it,
     and giving either is an error that says it is not implemented yet.
     Added after tcs-xtce 0, the point keeps ``reject`` under
     ``all:tcsxtce-0``. So, until those readings are built, such a document
     is refused under every option, the pin included, though tcs-xtce 0.8.1
     read it.

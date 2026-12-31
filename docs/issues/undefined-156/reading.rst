156. .. _reading-undefined-156:

     **Whether a command has a verifier its argument values leave out**
     (`undefined 156`_). Where a verifier with an
     ``ArgumentRestrictionList`` decides whether a command has a
     verifier -- the only verifiers of a stage that an ``Interlock`` or
     an alarm suspension waits for, or a ``ParameterToSet`` is made at
     (`incomplete 12`_; the user, 2026-12-30, Q-asv-1), or of a stage
     before it under ``--resolve-open stage-without-verifier:assumed``,
     or the only ``FailedVerifier`` of a command with a parameter to set
     at ``failed`` that ``set-on-failed:failed-verifier`` accepts
     (`undefined 154`_, `undefined 155`_) -- the document is refused as
     unsupported by default (``--resolve-open
     verifier-restricted:reject``). ``verifier-restricted:present-always``
     counts the verifier as present whatever its list, as tcs-xtce did
     before the option: the stage is reported as reached when the
     verifier says, and the parameter to set as made when the
     ``FailedVerifier`` passes (``failed_when`` ``failed-verifier``).
     An ``Interlock`` or an alarm suspension waiting for, or a parameter
     to set at, a stage every verifier of which has a list then reaches
     `undefined 157`_, which
     ``--resolve-open restricted-stage-empty:reject`` refuses by default
     (see `reading-undefined-157`_).
     Added after tcs-xtce 0, the point keeps ``reject`` under
     ``all:tcsxtce-0``, though tcs-xtce 0.8.1 read such a document; a
     ``ParameterToSet``, ``Interlock`` or alarm suspension at a stage
     every verifier of which has a list is refused under every option
     until ``restricted-stage-empty``'s other readings are built. A third
     reading, ``per-values``, is not built yet (see `Not implemented`_).

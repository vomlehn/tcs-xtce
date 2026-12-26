155. .. _reading-undefined-155:

     **A parameter to set at failed with no FailedVerifier**
     (`undefined 155`_). Where
     `undefined 154`_ accepts a parameter to set at ``failed``, one on a
     meta-command with no ``FailedVerifier``, its own or a base's, is
     refused as unsupported by default
     (``--resolve-open set-on-failed-unverified:reject``).
     ``set-on-failed-unverified:never`` reports that the missing verifier
     never sets it (``failed_when`` ``never``).
     ``set-on-failed-unverified:assumed`` reports that it is set at the
     command's release, as the Element Description's assumption that a
     missing verifier's stage is reached reads, and not again if the
     command then fails (``failed_when`` ``at-release``).
     ``set-on-failed:reject``, the default of `undefined 154`_, refuses
     such a parameter to set first, whatever this setting.

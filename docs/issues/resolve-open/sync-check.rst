* - ``sync-check``
  - ``reject``
  - A fixed frame stream's ``SyncStrategy`` with a
    ``checkToLockGoodFrames`` above 1 is refused as unsupported
    (`ambiguous 10`_); ``verifyToLockGoodFrames`` is refused by no
    reading, as every reading counts Verify alike.
* -
  - ``consecutive``
  - Verify and Check lock after ``verifyToLockGoodFrames`` and
    ``checkToLockGoodFrames`` good markers in a row, Verify's counted
    after the marker Search found; a miss in either goes back to
    Search. It was the default before 1.0; ``tcsxtce-0`` takes it,
    though tcs-xtce 0 counted Search's marker toward Verify's.
    Source: tcs-xtce's own, after the attributes' names.
* -
  - ``within-frames``
  - Check goes back to Lock at one good marker found within
    ``checkToLockGoodFrames`` frames of the miss that took the stream
    there, and on to Search after that many frames without one; Verify
    is counted as under ``consecutive``. Source: the schema's
    ``SyncStrategyType`` annotation, "within a specified number of
    frames" (XTCE 1.3 schema, line 3076).

* - ``sync-check``
  - ``reject``
  - A fixed frame stream's ``SyncStrategy`` with a
    ``checkToLockGoodFrames`` above 1, or a ``verifyToLockGoodFrames``
    above 0 (4 by default), is refused as unsupported
    (`ambiguous 10`_).
* -
  - ``consecutive``
  - Verify and Check lock after ``verifyToLockGoodFrames`` and
    ``checkToLockGoodFrames`` good markers in a row, the marker Search
    found counting toward Verify's; a miss in either goes back to
    Search. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own, after the attributes' names.

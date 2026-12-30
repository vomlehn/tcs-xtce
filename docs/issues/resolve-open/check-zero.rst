* - ``check-zero``
  - ``reject``
  - A fixed frame stream whose ``SyncStrategy`` gives a
    ``checkToLockGoodFrames`` of 0 is refused as unsupported
    (`undefined 193`_).
* -
  - ``relock-at-once``
  - Check goes back to Lock at the time of the miss that took the
    stream there, so that the lock is never lost. Source: the schema's
    annotation, whose Check goes back to Lock or on to Search.
* -
  - ``search-at-once``
  - Check goes on to Search at the time of the miss that took the
    stream there. Source: the schema's annotation, as for
    ``relock-at-once``.

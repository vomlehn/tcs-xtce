* - ``initial-binary-size``
  - ``reject``
  - An ``initialValue`` of binary data whose size another value gives
    is rejected, as XTCE says only that extra bits are truncated from
    the most significant end (`incomplete 1`_).
* -
  - ``current``
  - It is fitted to the size that value has when the initial values
    are set, its own ``initialValue``, keeping its last bytes; or kept
    whole where encoding computes the size from its length (see
    `reading-incomplete-1`_).

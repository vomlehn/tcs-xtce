* - ``sync-mask-ones``
  - ``reject``
  - A ``SyncPattern`` with a ``mask`` is refused as unsupported, as
    XTCE doesn't say whether a 1 in the mask compares the pattern's bit
    there or ignores it (`undefined 29`_). tcs-xtce 0 compared it, so
    ``tcsxtce-0`` takes ``compare``.
* -
  - ``compare``
  - A 1 in the mask compares the pattern's bit there, and a 0 ignores
    it; bits that a shorter ``maskLengthInBits`` doesn't reach are
    compared. Source: tcs-xtce 0, which read it so, and the mask's
    attribute name, ``mask``, as a mask of the bits that count.
* -
  - ``ignore``
  - A 1 in the mask leaves the pattern's bit there out of the
    comparison, and a 0 compares it; bits that a shorter
    ``maskLengthInBits`` doesn't reach are compared. Source: a mask
    read as marking the bits to leave out.

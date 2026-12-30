* - ``variable-stream-auto-invert``
  - ``reject``
  - A ``VariableFrameStream`` whose ``SyncStrategy`` has an
    ``AutoInvert`` is refused as unsupported, as XTCE describes
    ``AutoInvert`` only by frames and the frame sync marker, which a
    variable stream lacks (`undefined 186`_). It is the only resolution,
    as no reasonable reading has yet been found (see
    `reading-undefined-186`_). tcs-xtce 0 ignored the ``AutoInvert``,
    which no reading gives, so ``tcsxtce-0`` takes ``reject`` too.

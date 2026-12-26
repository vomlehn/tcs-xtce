* - ``block-step-abstract``
  - ``reject``
  - A ``BlockMetaCommand``'s step that names an abstract meta-command is
    refused as unsupported (`undefined 60`_). It is the only
    resolution, as no reading is reasonable: an abstract meta-command
    isn't instantiated, so it can't be sent (see
    `reading-undefined-60`_).

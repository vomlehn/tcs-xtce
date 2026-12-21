* - ``block-packets``
  - ``reject``
  - A ``BlockMetaCommand`` of more than one step is refused as
    unsupported (`ambiguous 110`_).
* -
  - ``per-step``
  - Each step is a packet of its own, sent in order. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: the schema's
    "ordered grouping of MetaCommands" (``BlockMetaCommandType``).
* -
  - ``joined``
  - The steps' packets, in order and with nothing between them, are
    one packet. Source: the Element Description's "sent as one unit"
    (4.4.5.4.3, p. 4-180).

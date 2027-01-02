* - ``base-size-pads``
  - ``not-padded``
  - A base's ``SizeInBits`` doesn't pad the base's part of a command
    that extends it: a base meta-command's ``CommandContainer``, or a
    container of a ``CommandContainerSet`` or of telemetry that a
    ``CommandContainer`` names as its ``BaseContainer``, is padded to its
    size only where it is itself the packet, as a telemetry base is. It
    is the default, as XTCE's documents settle the point, an exception
    the user approved (`ambiguous 9`_; see `reading-ambiguous-9`_).
* -
  - ``reject``
  - A command whose container extends one whose entries don't fill its
    ``SizeInBits`` is refused as unsupported, for a user who wants to be
    told where tcs-xtce 0 read it otherwise.
* -
  - ``padded``
  - The base's part of the command is padded up to the base's size, as
    tcs-xtce 0.8.1 and earlier did: not a reading of the documents,
    offered only so that ``tcsxtce-0``, which takes it, gives what they
    did.

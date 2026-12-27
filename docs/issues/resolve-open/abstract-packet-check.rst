* - ``abstract-packet-check``
  - ``reject``
  - Under ``abstract-packet:pack``, an abstract container or meta-command
    with a check whose field only those derived from it hold is refused,
    as XTCE doesn't say what a packet of it alone does with the check
    (`undefined 178`_).
* -
  - ``runtime-error``
  - Decoding or encoding a packet that is the abstract container alone
    fails with ``Mismatch``, naming the check and its field.
* -
  - ``ignore``
  - Such a packet is read and written without the check, with a
    warning, as ``check-location:ignore`` reads a check that names no
    field (`undefined 104`_).

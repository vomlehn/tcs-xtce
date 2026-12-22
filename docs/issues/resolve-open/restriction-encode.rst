* - ``restriction-encode``
  - ``reject``
  - Packing with the run-time codec is refused where a value a
    telemetry container's ``RestrictionCriteria`` fixes is left unset,
    with ``NotGiven``, as XTCE doesn't say whether it is filled in or
    must be given (`incomplete 7`_). Reading the document isn't refused.
    A value a ``RestrictionCriteria`` in ``CommandMetaData`` fixes is
    filled in under every reading, as the Element Description says.
* -
  - ``fill-missing``
  - Such a value is packed as the one fixed. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: the Element Description's
    reading of a command's criteria, as assertions the system makes true
    (4.4.5.2.4.8, p. 4-168).
* -
  - ``must-give``
  - Such a value must be given, as any other value must, and is refused
    with ``NotGiven`` where it isn't. Source: tcs-xtce's own.

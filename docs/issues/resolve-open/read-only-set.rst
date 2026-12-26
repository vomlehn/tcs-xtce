* - ``read-only-set``
  - ``reject``
  - A ``ParameterToSet``, a meta-command's own or a base's, of a
    parameter whose ``readOnly`` is true is refused as unsupported
    (`incomplete 28`_). It is the only resolution, as no other reading
    is reasonable: the schema makes such a parameter non-settable by
    anything that does not represent its data source (see
    `reading-incomplete-28`_).

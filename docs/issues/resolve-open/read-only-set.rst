* - ``read-only-set``
  - ``reject``
  - A ``ParameterToSet`` of a parameter whose ``readOnly`` is true is
    refused as unsupported, as XTCE doesn't say whether a meta-command
    may set it (`incomplete 28`_).
* -
  - ``refuse-set``, ``before-reception-only``
  - Not implemented: they need a processor that carries out the set
    (see `reading-incomplete-28`_). The document taken and each such set
    refused; or each allowed until the parameter's first value comes.

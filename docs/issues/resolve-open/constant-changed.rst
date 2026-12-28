* - ``constant-changed``
  - ``runtime-error``
  - Decoding a packet that holds a value of a parameter whose
    ``dataSource`` is ``constant`` other than its current value, its
    ``initialValue`` until tcs-xtce keeps a table of current values,
    fails with ``Changed``, as XTCE doesn't say what such a packet means
    (`undefined 176`_). A float ``initialValue`` is compared as its
    encoding holds it; a float or integer one of a calibrated type is
    taken back through
    the calibrator to its raw value and calibrated again, which
    ``calibrator-inverse:reject`` refuses (`undefined 158`_); and an
    aggregate's that gives only some members
    has those members checked. A constant with no ``initialValue`` is
    read as ``constant-no-initial`` says.
* -
  - ``update``
  - The packet's value is delivered; it becomes the parameter's current
    value once tcs-xtce keeps a table of current values. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.

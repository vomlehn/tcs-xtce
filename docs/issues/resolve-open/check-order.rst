* - ``check-order``
  - ``reject``
  - A container one of whose checks has bits that hold another's
    field is refused as unsupported, as XTCE doesn't say in which
    order several checks are computed (`undefined 140`_), unless the
    held check comes first both in the document and in the packet.
* -
  - ``document-order``
  - The checks are computed in the order the ``ErrorDetectCorrect``
    lists them. Source: tcs-xtce's own.
* -
  - ``field-order``
  - The checks are computed in the order of their fields in the
    packet. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own.
* -
  - ``as-received``
  - Each check is computed over the data as it is sent, those whose
    fields others hold first. Source: tcs-xtce's own.

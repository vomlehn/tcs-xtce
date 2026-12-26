* - ``packet-data-source``
  - ``reject``
  - A container entry that places a parameter whose ``dataSource`` is
    ``derived``, ``local`` or ``ground`` is refused as unsupported, as
    XTCE doesn't say what it means (`undefined 170`_).
* -
  - ``decode-as-telemetered``
  - The parameter is read from the packet, and written there, as a
    telemetered one. It was the default before 1.0; ``tcsxtce-0`` takes
    it. Source: tcs-xtce's own.

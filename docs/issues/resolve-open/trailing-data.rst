* - ``trailing-data``
  - ``runtime-error``
  - Decoding a packet fails with ``Trailing`` where the bytes given go
    on after its container ends (`undefined 92`_). No document is
    refused, as any container may meet such a packet: only the bytes
    a program gives rely on the point. Source: tcs-xtce's own.
* -
  - ``ignore-trailing``
  - The bytes after the container are ignored. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.

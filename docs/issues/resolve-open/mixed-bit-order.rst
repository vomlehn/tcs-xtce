* - ``mixed-bit-order``
  - ``reject``
  - A packet in which fields of different ``bitOrder`` may share an
    octet is refused as unsupported (`undefined 2`_).
* -
  - ``share-octet``
  - They may share one, whose bits are numbered one way for all of
    them, from its most significant, the first sent. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as no
    document says how an octet holding fields of both bit orders is
    numbered.

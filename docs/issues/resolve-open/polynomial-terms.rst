* - ``polynomial-terms``
  - ``reject``
  - A ``PolynomialCalibrator`` with two or more ``Term`` elements of one
    ``exponent`` is refused as unsupported (`contradictory 86`_).
    Every reading takes a term's power from its ``exponent``, whatever
    its place.
* -
  - ``accumulate``
  - Every term counts, so the coefficients of one exponent add. It was
    the default before 1.0; ``tcsxtce-0`` takes it. Source:
    space_packet_parser 6.2.0.
* -
  - ``override``
  - A later term of an exponent replaces an earlier one, so only the
    last counts, as ``--match-implementation polynomial-terms:yamcs``
    reads them too. Source: Yamcs 5.14.2, COSMOS (OpenC3) 7.6.0.

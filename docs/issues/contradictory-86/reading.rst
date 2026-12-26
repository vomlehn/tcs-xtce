86. .. _reading-contradictory-86:

    **A polynomial's terms by place or by exponent** (`contradictory
    86`_). A ``PolynomialCalibrator`` term's power is always its
    ``exponent``, whatever its place in the list, under every reading:
    a lone ``<Term coefficient="0.5" exponent="1"/>`` is 0.5x, terms of
    exponents 0 and 2 with none of 1 are 1 + x\ :sup:`2` for coefficients
    of 1, and terms out of order are read by their exponents. The
    schemas' annotation of the calibrator says the first coefficient
    goes with x\ :sup:`0`, the next with x\ :sup:`1` and so on; that
    describes the usual layout of a complete list in increasing order,
    not a rule, as read as a rule it would make the required
    ``exponent`` meaningless (the user, 2026-12-19). So no reading by
    place is offered: no reading of it is reasonable.

    What two or more terms of one exponent in one polynomial mean is
    said nowhere. By default tcs-xtce refuses such a calibrator as
    unsupported, naming the two terms and their exponent
    (``--resolve-open polynomial-terms:reject``). Under
    ``polynomial-terms:accumulate``, tcs-xtce 0's reading, every term
    counts, so their coefficients add: terms 1x, 2 and 3x are 2 + 4x;
    ``polynomial-terms:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    space_packet_parser 6.2.0 reads a polynomial so. Under
    ``polynomial-terms:override`` a later term of an exponent replaces
    an earlier one, so only the last counts, as Yamcs 5.14.2 and
    COSMOS (OpenC3) 7.6.0 read a polynomial, keeping one coefficient for
    each exponent: the same terms are 2 + 3x. ``--match-implementation
    polynomial-terms:yamcs`` reads them as ``override`` does, as Yamcs
    does; as the two agree, both may be given, and it takes precedence
    over ``all:tcsxtce-0``, though ``polynomial-terms`` given another
    resolution with it, ``reject`` too, is refused as giving the issue
    twice. Both readings are applied alike in the generated Rust, C and
    Python and in the run-time codec, encoding inverting the polynomial
    each gives.

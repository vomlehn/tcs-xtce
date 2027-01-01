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

    Two or more terms of one exponent in one polynomial all count, so
    their coefficients add: terms 1x, 2 and 3x are 2 + 4x, in the
    generated Rust, C and Python and in the run-time codec, encoding
    inverting that polynomial. ``--match-implementation
    polynomial-terms:yamcs`` lets a later term of an exponent replace an
    earlier one instead, so only the last counts, as Yamcs 5.14.2 and
    COSMOS (OpenC3) 7.6.0 read a polynomial: the same terms are 2 + 3x.

    Why no option: each ``Term`` is "A single term in the polynomial
    function" (XTCE 1.3 schema, line 2892; XTCE 1.2 schema, line 2749),
    and ``TermType`` is "A term in a polynomial expression" (XTCE 1.3
    schema, line 5613; XTCE 1.2 schema, line 5258); the specification
    calls the calibrator "simply a polynomial expression" (XTCE 1.3,
    6.2.2, p. 16), and the Element Description calls each ``Term`` a term
    of the equation (660.1-G-2, 4.3.2.2.6.3.3.1, p. 4-44). A polynomial's
    value is the sum of its terms, so every term counts; keeping only the
    last would discard a term the document lists. Earlier versions had a
    ``--resolve-open`` option for the point, ``polynomial-terms``, which
    refused such a calibrator by default; its reading ``accumulate``,
    tcs-xtce 0's, is what tcs-xtce now always does, and its reading
    ``override`` is ``--match-implementation polynomial-terms:yamcs``.

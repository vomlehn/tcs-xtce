21. .. _reading-ambiguous-21:

    **When a CRC's** ``InitRemainder`` **is applied** (`ambiguous 21`_).
    A CRC's register may start from its ``InitRemainder`` in either of the
    two usual algorithms: the direct one, in which each data bit is
    combined with the bit shifted out of the top of the register, or the
    augmented one, which follows long division and shifts the data
    through the register, followed by ``width`` zero bits. From zero the
    two give the same CRC, and from any other value they don't: CRC-16 of
    polynomial ``1021`` over the ASCII ``123456789``, from ``FFFF``, is
    ``29B1`` by the direct algorithm and ``E5CC`` by the augmented one.

    By default tcs-xtce refuses as unsupported a CRC whose
    ``InitRemainder`` isn't zero (``--resolve-open crc-init:reject``).
    ``crc-init:direct-register`` starts the direct register from it, as
    table-driven code does, and as tcs-xtce 0 did;
    ``crc-init:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
    ``crc-init:augmented-register`` starts the augmented register from
    it, which tcs-xtce computes as the direct register started from the
    ``InitRemainder`` times x to the power ``width``, modulo the
    polynomial (``1D0F`` for ``FFFF`` above), as Williams (1993) shows the
    two to be the same. The generated Rust, C and Python and the run-time
    codec compute the CRC alike under each.

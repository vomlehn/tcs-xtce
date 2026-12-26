98. .. _reading-undefined-98:

    **A float value too large for its encoding** (`undefined 98`_). By
    default tcs-xtce refuses to encode a finite value that an IEEE 754
    encoding narrower than a double would hold as an infinity, such as
    1e300 for a 32-bit encoding: encoding fails with ``OutOfRange``
    (``--resolve-open float-overflow:reject``), in the generated Rust, C
    and Python and in the run-time codec, a raw value set as it is too.
    No document is refused, as any such encoding may meet such a value:
    the readings differ only in the values a program gives.
    ``float-overflow:ieee-overflow`` encodes it as the infinity of its
    sign, as IEEE 754's rounding to nearest gives, and as tcs-xtce 0 did;
    ``float-overflow:tcsxtce-0`` and ``all:tcsxtce-0`` give it too. The
    other float formats have no infinity, and refuse such a value with
    ``OutOfRange`` under both; an infinity or a NaN is encoded as it is
    under both.

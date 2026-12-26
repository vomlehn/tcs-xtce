92. .. _reading-undefined-92:

    **A packet longer than its container** (`undefined 92`_). Under
    ``--resolve-open trailing-data:runtime-error``, the default, decoding
    a packet fails with ``Trailing`` where the bytes it is given go on
    after the container ends, in the generated Rust, C and Python
    (``decode``) and in the run-time codec (``unpack`` and
    ``classify``). Under ``trailing-data:ignore-trailing`` those bytes are
    ignored, as tcs-xtce 0 did; ``trailing-data:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. The functions that decode a packet at
    the start of more bytes, which they leave for what follows, are the
    same under both: ``decode_prefix``, which gives the bytes the packet
    took, a batch's and a stream's. Both readings are tcs-xtce's own.

    Refusing the document isn't offered, so ``trailing-data`` has no
    ``reject``, an exception the user approved (2026-12-19) to the rule
    that the most restrictive reading is the default: any container may
    meet a packet longer than itself, as a packet's length is known only
    when it arrives, so refusing the documents that could meet one would
    refuse every document. Only the bytes a program gives rely on the
    point, which the default refuses when they come.

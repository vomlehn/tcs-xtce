61. .. _reading-contradictory-61:

    **The inheritance example's abstract packet** (`contradictory 61`_).
    By default tcs-xtce follows the schema: an abstract container or
    meta-command is never a packet (``--resolve-open
    abstract-packet:reject``). The document isn't refused, as the
    readings differ only in what a program asks of the container: the
    generated code has no packet for it, the run-time codec refuses to
    pack one as unsupported, naming ``abstract-packet:pack``, and
    decoding a packet whose deepest match is abstract fails with
    ``NoMatch``. tcs-xtce 0 did the same, which ``abstract-packet:tcsxtce-0``
    and ``all:tcsxtce-0`` give.

    ``--resolve-open abstract-packet:pack`` reads the Green Book's
    inheritance example, whose abstract ``MyPacket1`` "constructs a packet
    with the three entries: ID, Length, and Volt" (660.1-G-2, 4.3.4.9.5.3,
    p. 4-154): an abstract container or meta-command is a packet of its
    own entries, with its bases', as a concrete one is. The generated code
    has a packet for it, and it is a member of its kind, so that decoding
    may end at it; the run-time codec packs it, and unpacking it still
    classifies a packet as one of those derived from it, as it does an
    abstract one, the packet being the abstract container itself where
    none of theirs holds. Everything tcs-xtce asks of a concrete
    container or meta-command is then asked of it too, such as a value
    for each argument it sends (`undefined 37`_). It changes nothing of
    a ``ContainerRefEntry`` to an abstract container
    (`contradictory 22`_), or of a ``BlockMetaCommand``'s step that names
    an abstract meta-command, which is refused under every resolution
    (`undefined 60`_).

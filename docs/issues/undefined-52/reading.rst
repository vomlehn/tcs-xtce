52. .. _reading-undefined-52:

    **A negative binary size** (`undefined 52`_). tcs-xtce refuses a
    ``SizeInBits`` of ``-1`` as unsupported, so that
    ``--skip-unsupported`` skips the packets that use it, and any other
    negative size as invalid. ``--resolve-open negative-size:rest-of-packet``
    reads ``-1`` as Yamcs does: binary data takes the rest of the packet,
    whole bytes of it, and must be the packet's last entry; data that a
    ``FromBinaryTransformAlgorithm`` decodes is offered the rest of the
    packet, the algorithm says how much it takes, and entries may follow
    it. Its ``Yamcs:EmbeddedTc`` form is still refused, as is ``-1`` on a
    string, an array element, an aggregate member or a container's
    ``BinaryEncoding``.

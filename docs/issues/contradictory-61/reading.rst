61. .. _reading-contradictory-61:

    **The inheritance example's abstract packet** (`contradictory 61`_).
    tcs-xtce follows the schema: an abstract container or meta-command is
    never a packet. The document isn't refused, as the point bears only
    on what a program asks of the container: the generated code has no
    packet for it, the run-time codec refuses to pack one as
    unsupported, and decoding a packet whose deepest match is abstract
    fails with ``NoMatch``.

    Why no option: the schema says an abstract container is one of the
    definitions "that are not instantiated, rather only used as bases to
    inherit from" (XTCE 1.3 schema, ``SequenceContainerType``'s
    ``abstract``, line 661), and says the same of an abstract
    meta-command (``MetaCommandType``'s ``abstract``, line 2102); the
    Element Description's inheritance rules agree (660.1-G-2,
    4.3.4.9.5.2, p. 4-152, rule e). The Element Description's inheritance
    example conflicts with them: its abstract ``MyPacket1`` "constructs a
    packet with the three entries: ID, Length, and Volt" (4.3.4.9.5.3, p.
    4-154). tcs-xtce follows the schema: the XTCE 1.3 specification makes
    the schema its normative part (clause 2, p. 1, and 6.3, p. 16), and
    660.1-G-2 is an Informational Report. Earlier versions had a
    ``--resolve-open`` option for the point, ``abstract-packet``, whose
    reading ``pack`` made such a container or meta-command a packet of
    its own entries; it is gone, and with it ``abstract-packet-check``
    (`reading-undefined-178`_). Its reading ``reject``, tcs-xtce 0's, is
    what tcs-xtce now always does.

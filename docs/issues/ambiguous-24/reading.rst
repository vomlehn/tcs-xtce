24. .. _reading-ambiguous-24:

    **Which container a packet is when its base isn't abstract**
    (`ambiguous 24`_). By default tcs-xtce refuses a container that isn't
    abstract and that another container derives from (``--resolve-open
    non-abstract-base:reject``), naming it, with every container derived
    from it; making it abstract is the usual fix, as it is then no packet
    of its own. ``non-abstract-base:derived`` takes a packet that a
    derived container's criteria match as that container, and one that
    none matches as the base, as tcs-xtce always has; ``tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. ``non-abstract-base:base`` takes every
    packet whose criteria the base's own hold as the base: decoding never
    tries the containers derived from it, which can still be encoded.
    Under ``base``, a base whose hierarchy a stream carries, the
    stream's ``ContainerRef`` naming it or a container it derives from,
    is refused as unsupported: the Element Description includes every
    child container of a stream's container (4.3.6, p. 4-156), which
    ``base`` would never decode. The option isn't set per stream, so
    ``base`` stays for the other containers, as a service, whose
    containers are listed one by one, keeps a base apart from those
    derived from it (4.5.1, p. 4-182).
    ``non-abstract-base:both``, Yamcs's reading, decodes as ``derived``
    does, and the packet is also each base it derives from that isn't
    abstract, which the run-time codec's ``Mission::also`` lists, nearest
    first (``xtce_dyn_also_count`` and ``xtce_dyn_also`` in C,
    ``Mission.also`` in Python); generated code reports the one container
    it decodes. ``Mission::unpack`` decodes a packet as the container it is
    given unless that is abstract; ``Mission::classify`` recognises it
    from any container, abstract or not, under each reading
    (``xtce_dyn_classify``, ``Mission.classify``).

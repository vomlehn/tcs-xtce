28. .. _reading-undefined-28:

    ``containerEnd`` **in a container whose size varies**
    (`undefined 28`_). tcs-xtce: where the data ends; the entry must be the
    packet's last (see Locations under `Supported XTCE`_), as where the
    packet ends when it is encoded isn't said for one that other entries
    follow. An entry whose size only decoding it tells, such as a
    terminated string, is refused from either kind of end, as the Green
    Book makes ``containerEnd`` depend on "a known fixed size or range"
    and nothing gives its start; so is an entry located from the end of an
    included container whose size only its entries give. ``--resolve-open
    end-not-last:fit`` and ``end-unsized-container:packet-end`` read the
    first and the last of these instead (see `Resolving open issues:
    --resolve-open`_). An entry whose size only decoding it tells has no
    reading, and ``end-self-sized:reject`` refuses it: reading it after
    the entry before it, as earlier versions' ``after-previous`` did,
    would let it end short of the place its location gives, with zeros
    between, but the schema makes the place the entry's end ("the
    location refers to the end of the entry", ``ReferenceLocationType``,
    XTCE 1.3 schema, line 830), as the Element Description's worked
    ``containerEnd`` example does (5.3.2.2.4, p. 5-5). Reading it so that
    it ends exactly at the place would contradict nothing, but isn't
    built. Under ``end-not-last:fit``
    decoding places the entry its distance back from the end of the data,
    the schema's ``LocationInContainerInBitsType`` (XTCE 1.3, line 585)
    making ``containerEnd`` an offset from the container's end, and reads
    the entries after it from there, which must end by the end of the
    data; encoding lays the entry out after the one before it, then the
    entries after it, then zeros to the distance, so that decoding finds
    each where encoding put it. Wherever the entry is placed from the end
    of a packet whose size varies, a short packet may put it over the
    entries before it, which ``--resolve-open overlap`` decides
    (`undefined 8`_) where the distance and the entry's size are fixed;
    where a value gives either, which ``overlap`` doesn't cover (the
    user's decision, 2026-12-27), decoding such a packet fails with
    ``BadPosition``. A long packet leaves a gap, which ``unused-bits``
    decides (`undefined 6`_). Though
    ``nextEntry`` is proposed for deprecation, tcs-xtce still reads it,
    with a warning, and refuses it with no entry after it, which is an
    issue; an entry before the next whose size varies is
    `undefined 55`_.

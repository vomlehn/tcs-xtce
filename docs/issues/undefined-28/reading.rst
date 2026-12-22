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
    end-not-last:fit``, ``end-self-sized:after-previous`` and
    ``end-unsized-container:packet-end`` read each of these instead (see
    `Resolving open issues: --resolve-open`_). Though
    ``nextEntry`` is proposed for deprecation, tcs-xtce still reads it,
    with a warning, and refuses it with no entry after it, which is an
    issue; an entry before the next whose size varies is
    `undefined 55`_.

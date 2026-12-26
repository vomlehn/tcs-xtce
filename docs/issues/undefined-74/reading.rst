74. .. _reading-undefined-74:

    **An outside check on a field in a transformed container**
    (`undefined 74`_). tcs-xtce rejects such a check whose bits run, or
    may run, into the container (``--resolve-open
    check-into-transform:reject``, its only resolution). Covering the
    container's bytes on the wire has no reasonable reading, as they hold
    the field's own value once transformed, so the check would change as
    its value is written; and a reading covering its bytes before the
    transform would cost too much: decoding and encoding would have to
    keep those bytes beside the ones on the wire, and check a run of bits
    made of both, in every language. A check that covers bytes before or
    after the container only is read (see Transform algorithms under `Supported XTCE`_).
    A base container's check that runs into the entries of a derived
    container whose transform covers only its own entries
    (``derived-transform-span:own-entries``, `reading-undefined-160`_) is
    such a check where its field is in those entries, and refused the same
    way; where its field is in the base, it is `reading-undefined-27`_'s
    second case, which ``transform-check:after`` reads.

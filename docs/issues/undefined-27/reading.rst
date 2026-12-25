27. .. _reading-undefined-27:

    **Checks on a transformed container** (`undefined 27`_). tcs-xtce: the
    bytes before the transform, its entries (``--resolve-open
    transform-check:before``, as tcs-xtce has always read it);
    ``transform-check:reject``, the default, rejects such a check. It holds for a
    packet, an included container and each copy of a repeated one alike
    (see `reading-undefined-31`_ for the copies). A base container's check
    inside a derived container whose transform covers the whole container
    (``derived-transform-span:whole-container``,
    `reading-undefined-160`_) is such a check too; no new point arises.

    The point has a second case (the user, 2026-12-25): a base container's
    check whose field is in the base, outside the transformed data, but
    whose bits run into a derived container's entries that its transform
    covers on their own (``derived-transform-span:own-entries``,
    `reading-undefined-160`_), as under ``check-span:exclude-field`` or
    with ``reference="end"``. ``transform-check:after`` covers those
    bytes as sent, after the transform: encoding transforms the entries
    first and then computes the check over the bytes on the wire, and
    decoding checks the bytes on the wire before taking the transform
    back. Reading it before the transform, the base's entries as sent and
    the derived container's as they were before it, is left out: it would
    cost what `reading-undefined-74`_ says a reading before the transform
    costs there, keeping both copies of the bytes, and checking a run made
    of both, in every language. ``before`` reads only the first case and
    ``after`` only the second; each refuses the other's, naming the
    reading that takes it. A check whose field is inside the transformed
    data from outside it stays `reading-undefined-74`_'s refusal under
    every reading.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open transform-check:reject``).
    ``transform-check:tcsxtce-0`` and ``all:tcsxtce-0`` give ``before``
    for the first case and ``after`` for the second, as tcs-xtce 0 read a
    check of a transformed container and a derived packet's base check.

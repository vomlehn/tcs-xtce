* - ``next-container``
  - ``reject``
  - A ``NextContainer`` in a ``SequenceContainer``'s
    ``RestrictionCriteria`` is refused as unsupported: it names the
    container that must follow in a stream, but XTCE leaves unsaid
    which packet that is and what happens when another follows
    (`contradictory 18`_).
* -
  - ``direct-only``
  - Such a container is decoded only when it is asked for by name:
    decoding its base never picks it, so a packet its criteria match,
    decoded through the base, is the base. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as a packet
    codec can't see the stream the packet is in.

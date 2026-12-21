* - ``dynamic-match``
  - ``reject``
  - A ``ContainerRefEntry`` to an abstract container that others derive
    from is refused as unsupported, as XTCE's documents disagree on
    what it includes (`contradictory 22`_).
* -
  - ``first``
  - It includes the abstract container's entries, then those of the
    first concrete container derived from it, in document order, whose
    criteria hold, or the abstract container's alone where none does.
    Source: the Green Book, 4.3.4.8.5.2 (p. 4-143) and 5.5 (p. 5-15),
    for what is included; taking the first is tcs-xtce's own.
* -
  - ``overlay``
  - It includes the abstract container's entries, then those of every
    concrete container derived from it whose criteria hold, each from
    where the first starts, laid over one another, the packet going on
    after the one that ends furthest; or the abstract container's
    alone where none does. Encoding fails with ``BadOverlay`` where
    their bits differ. Source: the Green Book, 4.3.4.8.5.2 c) (p.
    4-143) and 5.5 (pp. 5-15 and 5-16); refusing bits that differ is
    tcs-xtce's own.

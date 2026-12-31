22. .. _reading-contradictory-22:

    **Including an abstract container that others derive from**
    (`contradictory 22`_). By default tcs-xtce refuses a container that
    includes an abstract container others derive from as unsupported
    (``--resolve-open dynamic-match:reject``), as the Element Description
    gives two answers to what it includes.

    ``--resolve-open dynamic-match:first`` includes the abstract
    container's entries, then, of the concrete containers derived from
    it, the first in document order (with several documents, in the order
    they are given) whose ``RestrictionCriteria`` hold, with its own
    entries; where none holds, the abstract container's entries alone, as
    the Element Description says (4.3.4.8.5.2 b), p. 4-143, and 5.5, p.
    5-15: "If no child matches occur, the abstract container itself is
    inserted"). Taking the first is a reading of tcs-xtce's own: 5.5
    leaves "the order of evaluation of the conditions" to the
    implementer, and the Element Description's own reading, a union of
    every match, is ``overlay`` below. The two agree wherever at most one
    derived container matches.

    ``--resolve-open dynamic-match:overlay`` is the Element Description's
    reading: it includes the abstract container's entries, then the
    entries of every concrete container derived from it whose
    ``RestrictionCriteria`` hold, each starting where the first does,
    "literally one container overlays the other", so that together they
    take "a block large enough to hold the largest EntryList among them";
    where none holds, the abstract container's entries alone (4.3.4.8.5.2
    c), p. 4-143: "If multiple derived containers of that abstract
    container match, all will be dynamically included as a union"; 5.5,
    pp. 5-15 and 5-16). The Green Book's pattern with dynamic secondary
    header matching relies on it (6.2.5, p. 6-3, Figure 6-4). Decoding
    reads each match from the same start, and goes on after the one that
    ends furthest. Each derived container's entries are optional fields
    of the packet, present when its criteria hold, so that several
    matches give several sets of fields. Encoding writes each match from
    the same start, and refuses the packet with ``BadOverlay`` where
    their bits differ, as the Green Book doesn't say which wins; bits a
    match leaves unused count as zeros there, all but its padding up to
    a ``SizeInBits`` of its own, which follows the containers laid over
    one another (`reading-incomplete-41`_). In the run-time codec, a
    parameter that two matches both hold has one value: decoding fails
    with ``BadOverlay`` where the two values decoded differ. The
    generated code keeps each as a field of its own.

    Under both, a container reached only as a candidate of an included
    abstract container, a concrete one derived directly from an abstract
    container that a ``ContainerRefEntry`` names, which none derives from
    in turn, is not a packet of its own, in the run-time codec and the
    generated code alike: its criteria may compare values only the
    including container holds, as the time stamp formats of the Green
    Book's pattern with dynamic secondary header matching do (6.2.5, p.
    6-3, Figure 6-4). Under ``dynamic-match:reject`` every concrete
    container is a packet, as such an entry is refused.

    Under both, a container derived from the abstract one that is
    abstract itself, or that others derive from in turn, is refused as
    unsupported, as the Element Description speaks only of the "derived
    concrete child containers" and what such a one includes isn't
    decided yet; so are a repeated ``ContainerRefEntry`` to the abstract
    container and a derived container with a ``BinaryEncoding`` with
    checks or transform algorithms (see `Not implemented`_). A derived
    container's own ``SizeInBits`` sizes it from the included
    container's start under ``first``, and under ``overlay`` is
    ``--resolve-open union-size``'s reading (`reading-incomplete-41`_).
    Yamcs 5.14.2 includes every derived container that matches, as
    ``overlay`` does, without comparing their bits: its
    ``SequenceContainerProcessor.extract`` reads each from the same bit
    and goes on from the furthest bit any of them reached, starting from
    the root of the included container's tree. No public document
    includes an abstract container so.

22. .. _reading-contradictory-22:

    **Including an abstract container that others derive from**
    (`contradictory 22`_). A container that includes an abstract
    container others derive from includes the abstract container's
    entries, then the entries of every concrete container derived from
    it whose ``RestrictionCriteria`` hold, each starting where the first
    does, laid over one another, so that together they take a block as
    large as the largest of them; where none holds, the abstract
    container's entries alone. Decoding reads each match from the same
    start, and goes on after the one that ends furthest. Each derived
    container's entries are optional fields of the packet, present when
    its criteria hold, so that several matches give several sets of
    fields. Encoding writes each match from the same start, and refuses
    the packet with ``BadOverlay`` where their bits differ, as the Green
    Book doesn't say which wins; bits a match leaves unused count as
    zeros there, all but its padding up to a ``SizeInBits`` of its own,
    which follows the containers laid over one another
    (`reading-incomplete-41`_). In the run-time codec, a parameter that
    two matches both hold has one value: decoding fails with
    ``BadOverlay`` where the two values decoded differ. The generated
    code keeps each as a field of its own. ``BadOverlay`` is tcs-xtce's
    own: no source says what a union holds where its containers' bits
    differ.

    A container reached only as a candidate of an included abstract
    container, a concrete one derived directly from an abstract container
    that a ``ContainerRefEntry`` names, which none derives from in turn,
    is not a packet of its own, in the run-time codec and the generated
    code alike: its criteria may compare values only the including
    container holds, as the time stamp formats of the Green Book's
    pattern with dynamic secondary header matching do (6.2.5, p. 6-3,
    Figure 6-4).

    A container derived from the abstract one that is abstract itself,
    or that others derive from in turn, is refused as unsupported, as the
    Element Description speaks only of the "derived concrete child
    containers" and what such a one includes isn't decided yet; so are a
    repeated ``ContainerRefEntry`` to the abstract container and a
    derived container with a ``BinaryEncoding`` with checks or transform
    algorithms (see `Not implemented`_). A derived container's own
    ``SizeInBits`` is its extent, as `reading-incomplete-41`_ says; the
    abstract container's, which those derived from it inherit, is read as
    `reading-ambiguous-9`_ says, under ``--resolve-open
    inherited-size:inherit-literally`` and ``not-inherited`` sizing the
    abstract container's own entries where none of them is taken. Yamcs 5.14.2 includes every derived
    container that matches, as tcs-xtce does, without comparing their
    bits: its ``SequenceContainerProcessor.extract`` reads each from the
    same bit and goes on from the furthest bit any of them reached,
    starting from the root of the included container's tree.

    Why no option: the specification and the schemas say only that a
    ``ContainerRefEntry`` refers to another container, and the Element
    Description answers the point. If several containers derived from
    the included abstract one match, "all will be dynamically included
    as a union" (4.3.4.8.5.2 c), p. 4-143), and a union is one in which
    "one container overlays the other", taking a block large enough for
    the largest ``EntryList`` among them (5.5, pp. 5-15 and 5-16); the
    Green Book's pattern with dynamic secondary header matching relies on
    it (6.2.5, p. 6-3, Figure 6-4). The order in which the criteria are
    evaluated, which 5.5 leaves to the implementer, then changes only the
    cost of matching, not what is included, so taking only the first
    match contradicts 4.3.4.8.5.2 c) wherever two match. Its "always
    included" (p. 5-16) and 4.3.4.8.5.2 b) agree with this: each match
    brings the abstract container's entries, and laying whole matches
    over one another is the same as the abstract container's entries once
    followed by the matches' own entries laid over one another. tcs-xtce
    so follows the Element Description, as `Where the Element
    Description settles a point`_ says. Earlier versions had a
    ``--resolve-open`` option for the point, ``dynamic-match``, which
    refused such an entry by default; its reading ``overlay`` is what
    tcs-xtce now always does, and its reading ``first``, which included
    only the first match in document order, is gone, as no implementation
    is known to read the point so.

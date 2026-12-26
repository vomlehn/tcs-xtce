24. .. _reading-undefined-24:

    **Which derived container a packet is** (`undefined 24`_). By default
    (``--resolve-open derived-match:reject``) tcs-xtce refuses, as
    unsupported, a container derived from one whose criteria may hold
    together with those of another derived from the same one before it:
    the readings below differ there. Two sets of criteria are known not to
    hold together where their comparisons of some one value with
    constants leave no value that meets them all: ``== 1`` and ``== 2``,
    ``> 10`` and ``<= 10``, ``== 5`` and ``> 10``, ``< 3`` and ``>= 3``,
    ``== 4`` and ``!= 4``, or ranges that don't overlap, such as ``>= 1``
    and ``<= 5`` in one ``ComparisonList`` and ``>= 6`` in the other.
    Values are ordered as decoding compares them: integers and floats by
    their numeric value, exactly, strings and binary data byte by byte,
    and false before true; a value compared with no constant, such as a
    comparison of two parameters or a custom algorithm, may hold of any
    packet. tcs-xtce assumes nothing of the values between two constants,
    so ``> 1`` and ``< 2`` are refused even of an integer, and refuses
    whatever it can't show to be exclusive. A set holding where one of
    several alternatives does (``ORedConditions``) is exclusive with
    another where every alternative is. Under
    ``forward-condition:decode-then-test`` (`reading-contradictory-17`_),
    criteria comparing each container's own entries count two entries as
    one value where each lies the same number of bits after the base's
    entries, after entries of a fixed size, with the same type: the two
    then read the same bits the same way. An entry at another place, of
    another type, or after one whose size varies, counts as a different
    value. This is the test ``context-alarms:reject`` uses too. One with
    no criteria may hold with any.

    ``first``, tcs-xtce 0's reading, tries the containers derived from one
    in document order (with several documents, in the order they are
    given) and takes the first whose criteria hold. If that one is
    abstract and none derived from it matches, decoding fails with
    ``NoMatch`` rather than trying the next. ``runtime-error`` tests the
    criteria of all of them first, and decoding fails with ``Ambiguous``
    where more than one hold; otherwise it reads as ``first``. Both are
    tcs-xtce's own readings: the specification and the schema call the
    containers an unordered set, and the Element Description leaves the
    order of evaluation to the implementer (660.1-G-2, 5.5, p. 5-15).

    ``most-derived`` takes the packet to be the container reached through
    the most derivations from the one decoded whose criteria, and those of
    each container on the way to it, hold: the most specific of the
    subtypes the criteria identify (XTCE 1.3, 6.1.2.3.1, p. 9, "a
    constraint to identify a SequenceContainer subtype from its
    BaseContainer"), a reading of tcs-xtce's own. Each container derived
    from the one decoded, and each derived from those in turn, is tried
    with its own entries decoded, and the reader goes back to where it
    was after each; then the entries of the containers on the way to the
    one taken are decoded again. Where two that are equally deep hold and
    none deeper does, decoding fails with ``Ambiguous``; where none
    holds, the container decoded is the packet, or decoding fails with
    ``NoMatch`` if it is abstract. Only a concrete container is taken: an
    abstract one whose criteria hold, with none derived from it that
    does, is passed over, as an abstract container is never a packet
    (660.1-G-2, 4.3.4.9.5.2 e, p. 4-152), unless ``--resolve-open
    abstract-packet:pack`` makes it one (see `reading-contradictory-61`_).
    Every container is tried, so a
    packet too short for the entries of any of them fails with
    ``Truncated`` (and the like), even where another container fits it:
    which of the two is meant hasn't been decided, and this, the
    restrictive one, is the reading until it is. The generated code
    allocates nothing to try a container: the reader's state is copied,
    and the values decoded are kept in locals that end with the block.

    The ``Message``\ s on a container are tried after the containers
    derived from it under every reading, and aren't compared with them;
    under ``most-derived``, those on the container taken.

    Encoding is the same under every reading: the program names the
    container or meta-command, and its criteria fix or check the values,
    as without derivations. A packet encoded may decode as another,
    under ``first`` or ``most-derived``, or fail with ``Ambiguous`` under
    ``runtime-error`` or ``most-derived``, where the criteria of others
    hold for it too.

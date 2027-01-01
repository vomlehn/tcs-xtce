17. .. _reading-contradictory-17:

    **Criteria on a derived container's own entries**
    (`contradictory 17`_). tcs-xtce reads them as the Green Book does
    (660.1-G-2, 5.8.3, p. 5-29: unqualified references in a container's
    ``RestrictionCriteria`` "first refer to the entries in that
    container"; and its example in 4.3.4.9.3, p. 4-151): the derived
    container's own entries are decoded first, and then its criteria
    tested. Where they don't hold, the reader goes back to where it was
    and the next derived container is tried, as ``derived-match`` reads
    it (`reading-undefined-24`_); a packet too short for its entries
    while it is tried fails with ``Truncated`` (and the like), the
    restrictive choice, as which is meant hasn't been decided. Decoding
    the container itself tests the criteria once its entries are
    decoded, and fails with ``Mismatch`` where they don't hold. Encoding
    is unchanged: the program names the container, and a criterion that
    compares an own entry with ``==`` fixes it, as one on the base's
    values does, and others are checked. Only criteria that can't be
    compiled on the base's values are compiled on the container's own
    entries; the containers a ``ContainerRefEntry`` includes, and those
    derived from an included abstract one (`reading-contradictory-22`_),
    are still refused where their criteria compare their own entries.

    Why no option: the specification says ``RestrictionCriteria``
    "constrain the values of one or more entries from the parent
    Container" (XTCE 1.3, 6.1.3.2.3, p. 15), which can be read as the
    criteria's purpose or as a limit on which entries they may compare,
    and the schema says nothing of whose entries they compare (XTCE 1.3
    schema, lines 444, 449 and 847); an instance's value is "the first
    value in a container" (line 1035). Where the normative text is
    ambiguous in this way and the Green Book is clear, tcs-xtce follows
    the Green Book (see `Where the Element Description settles a
    point`_), and it reads such criteria on the container's own entries
    in three places (5.8.3, p. 5-29; 4.3.4.9.3, p. 4-151; 4.3.4.9.5.3,
    p. 4-154). The ``--resolve-open forward-condition`` reading
    ``decode-then-test`` is gone, as is ``reject`` for this point; a
    condition on a value that comes later is otherwise as
    `reading-contradictory-79`_ says.

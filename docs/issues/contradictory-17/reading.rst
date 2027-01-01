17. .. _reading-contradictory-17:

    **Criteria on a derived container's own entries**
    (`contradictory 17`_). By default tcs-xtce follows the
    specification: criteria are on the base's values, and the Element
    Description's container, whose criteria compare an entry of its own,
    is refused as unsupported (``--resolve-open forward-condition:reject``;
    see `reading-contradictory-79`_).

    ``forward-condition:decode-then-test`` reads it as the Green Book does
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

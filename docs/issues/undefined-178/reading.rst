178. .. _reading-undefined-178:

     **A check of an abstract packet whose field it doesn't hold**
     (`undefined 178`_). The point isn't reached: it arises only where an
     abstract container or meta-command is a packet of its own entries,
     and tcs-xtce follows the schema, which says one never is
     (`reading-contradictory-61`_). A check of an abstract container, or
     of a container it derives from, whose field only the containers
     derived from it hold is made in each packet of those containers, as
     any check is. Earlier versions, which could make an abstract
     container a packet under the ``pack`` reading of the
     ``--resolve-open`` option ``abstract-packet``, had a
     ``--resolve-open`` option for the point, ``abstract-packet-check``;
     it went with ``abstract-packet``. Yamcs
     reads a container's ``BinaryEncoding`` only for its size, and so
     never makes or verifies such a check (see `Issues with other XTCE
     implementations <xtce-implementation-issues.html>`__).

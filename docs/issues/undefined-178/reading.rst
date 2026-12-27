178. .. _reading-undefined-178:

     **A check of an abstract packet whose field it doesn't hold**
     (`undefined 178`_). It arises only under ``--resolve-open
     abstract-packet:pack`` (`contradictory 61`_), which makes an abstract
     container or meta-command a packet of its own entries: a check of
     it, or of a container it derives from, whose field neither it nor
     any container it derives from holds, only those derived from it. By
     default tcs-xtce refuses the container
     (``abstract-packet-check:reject``), naming the check, its field and
     the issue. Under ``abstract-packet-check:runtime-error`` the document
     is read, and decoding or encoding a packet that is that container
     alone, none derived from it matching, fails with ``Mismatch``,
     naming the check and its field; a packet of a container derived from
     it is checked as before. Under ``abstract-packet-check:ignore`` such
     a packet is read and written without the check, which is neither
     computed nor verified, and tcs-xtce warns of each such check, naming
     it, its field and the container, when it reads the document, as
     ``check-location:ignore`` does for a check that names no field
     (`undefined 104`_). Each reading holds alike in the generated Rust,
     C and Python and in the run-time codec. tcs-xtce 0 refused such a
     container as invalid, saying its field isn't in the container;
     ``abstract-packet-check:tcsxtce-0`` takes ``reject``. Yamcs reads a
     container's ``BinaryEncoding`` only for its size, and so never makes
     or verifies such a check (see `Issues with other XTCE implementations
     <xtce-implementation-issues.html>`__).

2. .. _reading-contradictory-2:

   **A container's** ``BinaryEncoding`` (`contradictory 2`_). XTCE 1.3's
   ``ContainerBinaryDataEncodingType`` has no ``bitOrder`` or
   ``byteOrder``, and tcs-xtce refuses either in an XTCE 1.3 document as
   an unexpected attribute, even where ``--match-implementation
   element-namespace:yamcs`` reads an earlier version's elements. Reading
   an XTCE 1.2 document (see `Reading XTCE 1.2`_), it drops a
   ``SequenceContainer``'s or a ``CommandContainer``'s orders where they
   are the defaults, ``mostSignificantBitFirst`` and
   ``mostSignificantByteFirst``. Any other it refuses (``--resolve-open
   container-order:reject``); ``container-order:ignore`` takes them to
   have no effect, each entry using its own order, and leaves them out
   with the other descriptive items. ``tcs-xtcee convert`` takes the same
   reading as an answer, ``--set resolve-open:container-order=ignore``.

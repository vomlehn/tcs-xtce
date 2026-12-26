2. .. _reading-contradictory-2:

   **A container's** ``BinaryEncoding`` (`contradictory 2`_). tcs-xtce
   reads only XTCE 1.3, whose ``ContainerBinaryDataEncodingType`` has no
   ``bitOrder`` or ``byteOrder``: it refuses either as an unexpected
   attribute, even where ``--match-implementation element-namespace:yamcs``
   reads an earlier version's elements, and refuses a document of XTCE 1.1
   or 1.2 otherwise, naming the converter, tcs-xtcee. Converting to 1.3,
   tcs-xtcee drops the ``bitOrder`` and byte order of a
   ``SequenceContainer``'s or a ``CommandContainer``'s ``BinaryEncoding``
   (an XTCE 1.1 ``ByteOrderList`` becoming ``byteOrder`` first) where they
   are the defaults, ``mostSignificantBitFirst`` and
   ``mostSignificantByteFirst``; any other it records as lost, which XTCE
   1.3 can't say, and refuses to convert without ``--allow-loss``, with
   which it drops it (see `converting between versions
   <tcs-xtcee.html#converting-between-versions>`__ in the tcs-xtcee
   manual).

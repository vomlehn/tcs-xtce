2. .. _reading-contradictory-2:

   **A container's** ``BinaryEncoding`` (`contradictory 2`_). XTCE 1.3's
   ``ContainerBinaryDataEncodingType`` has no ``bitOrder`` or
   ``byteOrder``, and tcs-xtce refuses either in an XTCE 1.3 document as
   an unexpected attribute, even where ``--match-implementation
   element-namespace:yamcs`` reads an earlier version's elements. Reading
   an XTCE 1.2 document (see `Reading XTCE 1.2`_), it drops a
   ``SequenceContainer``'s or a ``CommandContainer``'s orders where they
   are the defaults, ``mostSignificantBitFirst`` and
   ``mostSignificantByteFirst``. Any other it refuses as unsupported
   (``--resolve-open container-order:reject``, the only resolution).

   Why only a refusal: the XTCE 1.2 schema says a container's
   ``BinaryEncoding`` "May be used to ... change byte order" (line 437),
   on a type with ``bitOrder`` and ``byteOrder`` (lines 3759 and 3760), so
   the orders have an effect, and taking them to have none, as the Element
   Description's 4.3.4.7 NOTE 1 (p. 4-137) says, contradicts the schema,
   which is normative where the Element Description is not. But nothing
   says how a container's order combines with each entry's own, or how a
   ``ByteOrderList`` applies to a container of any length, so no reading
   is reasonable. Earlier versions also offered the Element Description's
   reading, ``ignore``; it is gone.

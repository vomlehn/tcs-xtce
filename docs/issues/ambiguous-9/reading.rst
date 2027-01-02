9. .. _reading-ambiguous-9:

   **A container's** ``SizeInBits`` (`ambiguous 9`_). A derived
   container's own ``SizeInBits`` counts its own entries only, not those
   it inherits, as the Element Description's example of a command has
   it (9.3.2.5, p. 9-7; the user's decision Q-dp-4, 2026-12-31), with no
   option: its entries are padded to it from the start of its own
   entries, and its ``containerEnd`` is that start plus the size, though
   its ``containerStart`` is the packet's start, as the
   ``LocationInContainerInBits`` annotations say (Q-dp-6, 2027-01-01). A
   container with no base counts all its entries, its whole packet. A
   derived container without a ``BinaryEncoding`` has its base's, as the
   Element Description's Table 4-19 says ("otherwise, child gets
   parent's content if specified"), and what that size counts is read
   as ``--resolve-open inherited-size`` says: refused by default;
   ``inherit-literally`` counts the derived container's own entries, as
   its own size would, its ``containerEnd`` placed so too;
   ``not-inherited`` leaves it without a size; ``whole-packet``, which
   tcs-xtce 0 read, counts the whole packet, its bases' entries too,
   from the packet's start, and gives a repeated copy of a container and
   a container a command includes or extends no size, as neither is a
   packet and tcs-xtce 0 gave them none, so that its pin reproduces
   0.8.1 (the user's decision Q-dp-25, 2027-01-01). A concrete container that others derive
   from is padded to its own size when it is the packet, under every
   reading (see Containers under `Supported XTCE`_). An abstract
   container included with the containers derived from it
   (`reading-contradictory-22`_) whose size they inherit is read under
   ``whole-packet`` only, the size then counting the included container
   whichever is taken; the other readings refuse it as not built yet.
   Entries that take fewer bits than the size are padded up to it;
   entries that may take more are `incomplete 36`_, read as
   ``--resolve-open size-overrun`` says (`reading-incomplete-36`_).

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
   0.8.1 (the user's decision Q-dp-25, 2027-01-01). A meta-command's
   ``CommandContainer`` without a ``BinaryEncoding`` has the size of the
   container it extends, its base meta-command's ``CommandContainer`` or
   another its ``BaseContainer`` names, read as ``inherited-size`` says,
   except that ``whole-packet`` gives it none, a command's own container
   (its packet) and one a command includes alike: tcs-xtce 0.8.1 gave a
   ``CommandContainer`` no inherited size, and ``whole-packet`` is what
   the ``tcsxtce-0`` pin takes, which reproduces tcs-xtce 0 exactly (the
   user's decision Q-dp-25, 2027-01-01, applied). Why no option: the Element Description says that
   MetaCommand/CommandContainer inheritance follows the same rules as
   container inheritance (660.1-G-2, 4.4.5.2.3.4 c), p. 4-164, and
   4.4.5.2.4.9, p. 4-168), its Table 4-20's ``CommandContainer`` row
   that the container is "inherited like other containers" (quoted), and
   so Table 4-19's size rule holds for it too (reported to the user,
   2027-01-01).

   A base's own ``SizeInBits`` doesn't pad the base's part inside a
   derived container, telemetry's or a command's: the derived
   container's entries start where the base's last entry ends, and the
   base's size counts only where the base is itself the packet, under
   every reading of ``inherited-size`` (the user's decisions Q-dp-26,
   2027-01-01, for telemetry, and Q-dp-27, 2027-01-02, for commands). So
   a concrete container that others derive from is padded to its own
   size when it is the packet, no derived container matching (see
   Containers under `Supported XTCE`_), and so are a base meta-command's
   ``CommandContainer`` and a container a ``CommandContainer`` extends,
   as CommandContainer inheritance follows the same rules (4.4.5.2.3.4
   c) and 4.4.5.2.4.9). Why it is settled, the default rather than a
   refusal: the annotation of a container's
   ``SizeInBits`` (XTCE 1.3 schema, line 3904; 1.2 has none) gives it as
   the number of bits "this container occupies on the stream being
   encoded/decoded" (quoted), which speaks only of a container that is
   the whole of what is encoded, not of its part inside another; Table
   4-19 (p. 4-153) says only that the size is inherited; and the readers
   of it agree: Yamcs 5.14.2 starts the containers that inherit from a
   base at the position the base's entries reached
   (``SequenceContainerProcessor.extract``, lines 99 to 118, commit
   be5f7d1) and pads no command's base, as
   ``MetaCommandContainerProcessor.encode`` (lines 38 to 111) measures a
   command by where its entries end, never by a container's size (both
   read, not copied), and tcs-xtce 0.8.1 read telemetry so. tcs-xtce
   0.8.1 padded a command's base part up to the base's size:
   ``--resolve-open base-size-pads:padded`` does so too, offered only so
   that its ``tcsxtce-0`` pin gives what 0.8.1 did, and
   ``base-size-pads:reject`` refuses a command whose base's size would
   pad its part.

   An abstract
   container included with the containers derived from it
   (`reading-contradictory-22`_) whose size they inherit is refused by
   default; under ``whole-packet`` the size counts the included
   container whichever is taken; under ``inherit-literally`` a derived
   container taken without a size of its own has the size, counting its
   own entries, and under ``not-inherited`` it has none; under both, the
   size counts the abstract container's own entries where none of those
   derived from it is taken, as the abstract container is then included
   alone, and a derived container may have a size of its own beside it.
   Entries that take fewer bits than the size are padded up to it;
   entries that may take more are `incomplete 36`_, read as
   ``--resolve-open size-overrun`` says (`reading-incomplete-36`_).

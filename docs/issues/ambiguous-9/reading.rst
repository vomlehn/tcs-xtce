9. .. _reading-ambiguous-9:

   **A container's** ``SizeInBits`` (`ambiguous 9`_). tcs-xtce follows
   the Element Description's Table 4-19: a container without a
   ``BinaryEncoding`` has its base's, and the size covers the whole
   packet, base containers' entries too. A concrete container with a
   size that others derive from is rejected by default (``--resolve-open
   inherited-size:reject``), as its own packet may take the size alone or
   share it with theirs; ``inherited-size:shared`` shares it: its own
   packet is padded to the size when no derived container matches, and
   each derived container's packet is padded to it too (see Containers
   under `Supported XTCE`_). A third reading,
   ``inherited-size:own-packet``, in which the size is its own packet's
   alone, is planned (see `Not implemented`_). Entries that take fewer
   bits than the size are padded up to it; entries that may take more
   are `incomplete 36`_, read as ``--resolve-open size-overrun`` says
   (`reading-incomplete-36`_).

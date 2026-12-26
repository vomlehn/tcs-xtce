1. .. _reading-ambiguous-1:

   **What** ``bitOrder`` **means** (`ambiguous 1`_). tcs-xtce follows the
   Element Description, which says which bit "is the first bit in the
   stream". Whether that order runs within each byte of the value or
   across the whole value is a further point, which ``--resolve-open
   bit-order-scope`` settles (`reading-ambiguous-2`_): ``per-byte`` reads
   it for each group of 8 bits, ``whole-value`` for the whole value, and
   the default, ``reject``, refuses a value where the two differ.

   Why no option for what ``bitOrder`` means: the specification and the
   schemas leave it open, and the Element Description settles it
   (4.3.2.2.5.2, p. 4-24), as `Where the Element Description settles a
   point`_ says.

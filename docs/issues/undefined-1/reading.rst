1. .. _reading-undefined-1:

   **Where bit 0 is** (`undefined 1`_). tcs-xtce: the first bit sent, the
   most significant bit of the first octet, as CCSDS and Yamcs have it.

   Why no option: the Element Description numbers a container's bits in the
   order they are sent, defining ``bitOrder`` by which bit comes first in the
   stream (4.3.2.2.5.2, p. 4-24), counting parity offsets from the first bit
   sent (4.3.2.2.5.3, p. 4-25) and placing entries one after another with no gap
   (4.3.4.8.10.2.2, pp. 4-147 and 4-148), so bit 0 can only be the first bit
   sent.

29. .. _reading-undefined-29:

    **What a stream's settings mean** (`undefined 29`_). tcs-xtce inverts
    the levels before decoding, starts NRZ at level 0, takes a flag as
    ``flagSizeInBits`` ones with a zero on each side (HDLC's, for 6) and
    removes the bit stuffed after ``flagSizeInBits - 1`` ones, takes a 1 in
    the mask as "compare", and counts a frame in bits. A flag of 1 bit is
    rejected (``--resolve-open short-flag:reject``, its only resolution):
    no reasonable reading exists, as a bit stuffed after no ones would
    follow every bit, and XTCE gives no other pattern for the flag.

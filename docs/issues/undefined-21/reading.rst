21. .. _reading-undefined-21:

    **A 1-bit signed integer** (`undefined 21`_). tcs-xtce refuses it;
    ``--resolve-open signed-one-bit:twos`` takes a two's complement one
    as 0 or -1, and ``signed-one-bit:arithmetic`` takes each encoding's
    arithmetic: two's complement as 0 or -1, and sign-magnitude and ones'
    complement as 0 for either bit, encoding 0 as a 0 bit.

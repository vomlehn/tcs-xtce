55. .. _reading-undefined-55:

    ``nextEntry`` **before an entry whose size varies**
    (`undefined 55`_). tcs-xtce follows the Element Description's "known
    fixed size or range": where the next entry is placed from its
    container's start or end, an entry whose size values decoded before
    it give goes back that size from it, an included container or
    segment as well as a value. One whose size only decoding it tells is
    refused; ``--resolve-open next-self-sized:after-previous`` reads it
    after the entry before it, and it must end by the place the location
    gives (see Locations under `Supported XTCE`_). Where the next entry
    is placed from the entry before it, nothing goes back: the distance
    is the gap between them, and the entry is read after the one before
    it whatever its size, so both readings read it alike and none is
    refused.

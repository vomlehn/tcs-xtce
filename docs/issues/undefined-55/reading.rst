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
    is placed from the entry before it, it has no fixed address to count
    back from, and the document is refused under both readings, as
    660.1-G-2 5.3.2.2.5 (p. 5-5) says ``nextEntry`` needs one.

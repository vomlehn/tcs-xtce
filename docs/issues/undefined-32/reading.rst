32. .. _reading-undefined-32:

    **A check in a transformed container that covers bytes after it**
    (`undefined 32`_). tcs-xtce rejects a check on a field in a
    transformed container whose size on the wire varies, whose bits may
    start after the container (``--resolve-open
    check-after-transform:reject``, its only resolution). A reading would
    cost too much: where the bits start depends on the container's size
    on the wire, known only once it is transformed, so encoding would have
    to transform the container, place the check's bits, compute the check
    into the container's bytes and transform them again, with the size
    allowed to change between the two.

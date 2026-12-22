63. .. _reading-undefined-63:

    **A CRC, checksum or XOR in a data encoding** (`undefined 63`_).
    tcs-xtce refuses it as unsupported (``--resolve-open
    encoding-check:reject``, its only resolution); give it in the
    container's ``BinaryEncoding``. No reasonable reading exists, as
    nothing says which bits it covers or where its value is, and XTCE 1.3
    deprecates the element there.

14. .. _reading-contradictory-14:

    ``ErrorDetectCorrect`` **in a data encoding** (`contradictory 14`_).
    tcs-xtce refuses a ``Parity`` there as unsupported (``--resolve-open
    encoding-parity:reject``, its only resolution), as the documents
    place its bits differently, and XTCE 1.3 deprecates the element
    there; give it in the container's ``BinaryEncoding``. A reading would
    cost too much: each numbering of the bits would need a parity layout
    used nowhere else, for an element XTCE 1.3 deprecates there. A CRC,
    checksum or XOR there is refused too (see `reading-undefined-63`_).

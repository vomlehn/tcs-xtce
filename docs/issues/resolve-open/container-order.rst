* - ``container-order``
  - ``reject``
  - An XTCE 1.2 container whose ``BinaryEncoding`` gives a
    ``bitOrder`` or ``byteOrder`` other than the most significant first
    is rejected, as XTCE's documents disagree on what it does
    (`contradictory 2`_).
* -
  - ``ignore``
  - The container's orders have no effect, and each entry is read in
    its own; they are left out, counted with the other descriptive
    items left out. Source: the Green Book, 4.3.4.7, note 1.

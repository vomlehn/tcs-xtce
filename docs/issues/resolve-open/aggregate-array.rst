* - ``aggregate-array``
  - ``reject``
  - An aggregate's member of an array type is refused as unsupported
    (`contradictory 77`_). ``tcsxtce-0`` takes it.
* -
  - ``allow``
  - It is laid out packed, with no alignment or padding, as any
    member, as ``--match-implementation aggregate-array:yamcs`` lays
    it out too. Source: the Green Book, 4.3.2.4.11.2, p. 4-110.

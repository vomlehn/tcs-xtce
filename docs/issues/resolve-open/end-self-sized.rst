* - ``end-self-sized``
  - ``reject``
  - An entry whose size only decoding it tells, such as a terminated
    string, located from its container's end is refused, as nothing
    gives its start (`undefined 28`_).
* -
  - ``after-previous``
  - It starts after the entry before it, as with no location, and must
    have ended by the place its location gives: decoding then moves
    there, failing with ``BadPosition`` if it ended after it, and
    encoding writes zeros up to it (in a packet whose size varies, the
    fewest that end the packet on a byte boundary, then the location's
    distance).

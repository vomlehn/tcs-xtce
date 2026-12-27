* - ``repeat-back-location``
  - ``reject``
  - An entry with a ``RepeatEntry`` whose count may be above 1, located
    from its container's end or from the next entry, is refused, as XTCE
    doesn't say whether the location gives the end of its last copy or of
    its first (`undefined 177`_).
* -
  - ``last-copy``
  - The copies, with the gaps between them, end at the location. It was
    the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``first-copy``
  - The first copy ends at the location, and the others follow it. A
    copy's size must be fixed, and from the next entry or the end of a
    packet whose size varies, the count, the gap and the distance too.

* - ``idle-pattern``
  - ``reject``
  - A packet that may have bits no entry occupies, where its container
    or one it is derived from has an ``idlePattern`` other than 0, is
    rejected.
* -
  - ``whole-container``
  - An ``idlePattern`` is the pattern of a whole container sent when
    there is no telemetry, which a packet codec never makes, and is
    ignored; unallocated bits are zero (`contradictory 21`_). It was
    the default before 1.0; ``tcsxtce-0`` takes it. Source: the Green
    Book, 4.3.4.4 (p. 4-135).

    Why no option for writing the pattern into the gaps: no source says
    which bits of the pattern fill them, and ``whole-container`` covers
    the use.

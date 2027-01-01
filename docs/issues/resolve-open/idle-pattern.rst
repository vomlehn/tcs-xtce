* - ``idle-pattern``
  - ``reject``
  - A packet that may have bits no entry occupies, where its container
    or one it is derived from has an ``idlePattern`` other than 0, is
    rejected: the schema puts the pattern in those bits, and XTCE
    doesn't say how it is laid there, where it starts, whether it
    repeats, and how it is cut at the end (`contradictory 21`_). It is
    the only resolution for now; writing the pattern into the bits, by
    a layout the user chooses, is planned. tcs-xtce 0's reading,
    ``whole-container``, which left the bits zero, is gone, as the
    schema's text rules it out.

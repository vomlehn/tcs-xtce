* - ``frame-too-long``
  - ``truncate``
  - A variable frame stream's frame longer than the largest container
    it holds is cut to that container's size, and its first bits are
    decoded (`undefined 193`_). The default by the user's decision,
    2026-12-31. Source: tcs-xtce's own.
* -
  - ``reject``
  - Pushing a variable frame stream input that completes such a frame
    fails with ``FrameTooLong``.

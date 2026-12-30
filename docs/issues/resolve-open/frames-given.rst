* - ``frames-given``
  - ``reject``
  - Pushing a fixed frame stream input that completes a frame whose sync
    marker was found outside Lock fails with ``FrameOutsideLock``
    (`undefined 194`_).
* -
  - ``locked-only``
  - The stream gives only the frames whose markers are found in Lock.
    Source: the schema's annotation, under which frames in Lock are
    good.
* -
  - ``from-locking-frame``
  - The stream gives the frames whose markers are found in Lock and
    each frame whose marker takes it into Lock. Source: the schema's
    annotation, as for ``locked-only``, the locking frame being the
    first found good.

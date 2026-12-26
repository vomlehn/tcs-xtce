* - ``transform-size``
  - ``reject``
  - A transformed container whose ``SizeInBits`` isn't whole bytes,
    or an included or repeated one without one, is refused as
    unsupported (`undefined 30`_). It is the only resolution, as a
    reading would cost too much (see `reading-undefined-30`_).

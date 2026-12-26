* - ``check-after-transform``
  - ``reject``
  - A check on a field in a transformed container whose size on the
    wire varies, whose bits may start after the container, is refused
    as unsupported (`undefined 32`_). It is the only resolution, as a
    reading would cost too much (see `reading-undefined-32`_).

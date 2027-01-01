* - ``time-no-encoding``
  - ``reject``
  - A time type without an ``Encoding`` that a packet lays out is refused as
    unsupported (`contradictory 12`_); one no packet lays out is taken,
    as a local value. It is the only resolution, as nothing gives such a
    type's bits (see `reading-contradictory-12`_).

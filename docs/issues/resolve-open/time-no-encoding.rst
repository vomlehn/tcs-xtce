* - ``time-no-encoding``
  - ``reject``
  - A time type without an ``Encoding`` that a packet lays out is refused as
    unsupported (`contradictory 12`_); one no packet lays out is taken,
    as a local value. No reading lays one out (see
    `reading-contradictory-12`_). It was the default before 1.0;
    ``tcsxtce-0`` takes it.
* -
  - ``invalid``
  - Every time type without an ``Encoding`` is an issue in the
    document, used or not. Source: the schema, ``BaseTimeDataType``'s
    annotation.

* - ``segment-order``
  - ``reject``
  - A value split into two or more segments is rejected.
* -
  - ``msb-first``
  - A value's segment of lowest ``order``, or without ``order`` its first in
    the document, holds its most significant bits (`contradictory 20`_). It
    was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``lsb-first``
  - It holds its least significant bits.

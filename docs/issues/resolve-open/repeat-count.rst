* - ``repeat-count``
  - ``reject``
  - Every ``RepeatEntry`` is rejected, as the readings differ by one on every
    count.
* -
  - ``count-all``
  - A ``RepeatEntry`` ``Count`` is the number of entries (`contradictory
    15`_). It was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``count-extra``
  - It is the number of repeats after the first, so 0 is one entry.

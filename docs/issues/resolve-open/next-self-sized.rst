* - ``next-self-sized``
  - ``reject``
  - An entry located from the next entry whose size only decoding it
    tells, such as a terminated string, is refused where that next
    entry is placed from its container's start or end, as its start
    can't be found from its end (`undefined 55`_). Before an entry
    placed from the one before it, the document is refused under either
    reading, as that entry has no fixed address (660.1-G-2 5.3.2.2.5).
* -
  - ``after-previous``
  - It is read after the entry before it, and must end the location's
    bits before the next entry starts, or decoding and encoding fail
    with ``BadPosition``.

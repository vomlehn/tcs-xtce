* - ``transform-check``
  - ``reject``
  - An ``ErrorDetectCorrect`` check of a transformed container, or of one it
    includes, is refused as unsupported, and so is a base container's
    check, its field in the base, that runs into a derived container's
    entries transformed on their own (`undefined 27`_).
* -
  - ``before``
  - An ``ErrorDetectCorrect`` check of a transformed container, or of one it
    includes, covers its bytes before the transform, its entries (`undefined
    27`_). A base container's check that runs into a derived container's
    entries transformed on their own is refused, naming ``after``. It was
    the default before 1.0; ``tcsxtce-0`` takes it, but for that check,
    which it reads as ``after`` does.
* -
  - ``after``
  - A base container's check, its field in the base, that runs into a
    derived container's entries transformed on their own covers the bytes
    as sent, after the transform (`undefined 27`_), as tcs-xtce 0 read a
    packet's; a check of a transformed container, or of one it includes,
    is refused, naming ``before``.

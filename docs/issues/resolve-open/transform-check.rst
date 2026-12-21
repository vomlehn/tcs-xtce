* - ``transform-check``
  - ``reject``
  - An ``ErrorDetectCorrect`` check of a transformed container, or of one it
    includes, is refused as unsupported (`undefined 27`_).
* -
  - ``before``
  - An ``ErrorDetectCorrect`` check of a transformed container, or of one it
    includes, covers its bytes before the transform, its entries (`undefined
    27`_). It was the default before 1.0; ``tcsxtce-0`` takes it.

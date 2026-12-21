* - ``initial-array-count``
  - ``reject``
  - An ``initialValue`` of an array whose count another value gives is
    rejected, as XTCE doesn't say what count it has
    (`undefined 62`_).
* -
  - ``current``
  - It is cut, or filled out with its element type's ``initialValue``,
    to the count that value has when the initial values are set; or
    kept whole where encoding computes the count from its length (see
    `reading-undefined-62`_).

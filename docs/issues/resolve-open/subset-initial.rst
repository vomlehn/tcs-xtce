* - ``subset-initial``
  - ``reject``
  - An entry whose ``DimensionList`` gives part of an array, where the
    parameter or argument has an ``initialValue``, is rejected, as XTCE
    doesn't say which elements the part starts with
    (`undefined 66`_).
* -
  - ``indices``
  - The part starts with the ``initialValue``'s elements at its
    indices; where another value gives its size, as many as
    ``initial-array-count`` says (see `reading-undefined-66`_).

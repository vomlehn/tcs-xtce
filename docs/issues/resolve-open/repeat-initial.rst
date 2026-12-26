* - ``repeat-initial``
  - ``reject``
  - An entry with a ``RepeatEntry`` whose parameter or argument has an
    ``initialValue``, or a repeated ``ContainerRefEntry`` whose
    container holds one, is rejected, as XTCE doesn't say what the
    copies start with (`undefined 64`_).
* -
  - ``each``
  - Every copy starts with the ``initialValue``, or a container's copy
    with those of its values; where another value gives the count, as
    many as ``initial-array-count`` says (see
    `reading-undefined-64`_).

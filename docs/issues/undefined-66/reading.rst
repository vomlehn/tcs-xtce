66. .. _reading-undefined-66:

    **The** ``initialValue`` **of an entry that holds part of an array**
    (`undefined 66`_). By default, tcs-xtce refuses an
    ``ArrayParameterRefEntry`` or ``ArrayArgumentRefEntry`` whose
    ``DimensionList`` gives less than the whole array, where the
    parameter or argument has an ``initialValue``, its own or its
    type's, as unsupported. ``--resolve-open subset-initial:indices`` starts
    the part with the ``initialValue``'s elements at the part's indices,
    in the array type's index space: elements 1 to 2 of ``[1, 2, 3, 4]``
    give ``[2, 3]``; with several dimensions, the same in each, the last
    index fastest, as the part's elements are laid out. Where another
    value gives the part's ``EndingIndex``, the part follows
    ``initial-array-count`` (`reading-undefined-62`_): refused under its
    ``reject``, and under its ``current`` as many elements as that
    value's own ``initialValue`` gives, refused if that reaches past the
    array's end. Under ``repeat-initial:each`` (`reading-undefined-64`_)
    each copy of a repeated part starts with the part's elements; a
    repeated part whose size another value gives is refused, as is a
    part of an array whose own size another value gives. A
    ``DimensionList`` of the whole array, which XTCE says is not a
    subset, keeps the ``initialValue`` under either reading.

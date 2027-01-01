66. .. _reading-undefined-66:

    **The** ``initialValue`` **of an entry that holds part of an array**
    (`undefined 66`_). An ``ArrayParameterRefEntry`` or
    ``ArrayArgumentRefEntry`` whose ``DimensionList`` gives less than the
    whole array, where the parameter or argument has an ``initialValue``,
    its own or its type's, starts the part with the ``initialValue``'s
    elements at the part's indices, in the array type's index space:
    elements 1 to 2 of ``[1, 2, 3, 4]`` give ``[2, 3]``; with several
    dimensions, the same in each, the last index fastest, as the part's
    elements are laid out. Where another value gives the part's
    ``EndingIndex``, the part follows ``initial-array-count``
    (`reading-undefined-62`_): refused under its ``reject``, and under
    its ``current`` as many elements as that value's own
    ``initialValue`` gives, refused if that reaches past the array's end.
    Under ``repeat-initial:each`` (`reading-undefined-64`_) each copy of
    a repeated part starts with the part's elements; a repeated part
    whose size another value gives is refused, as is a part of an array
    whose own size another value gives. A ``DimensionList`` of the whole
    array, which XTCE says is not a subset, keeps the whole
    ``initialValue``.

    Why no option: an entry's ``DimensionList`` is a list of
    ``DimensionType``, which the XTCE 1.3 schema describes, for partial
    entries of an array, as a starting and an ending index, counted from
    zero (lines 3423 and 3429), and which holds only ``StartingIndex`` and
    ``EndingIndex``. The part is so a range of positions in the array, and
    its elements are the array's at those positions; starting it with the
    array's first elements instead would leave a nonzero
    ``StartingIndex`` meaning nothing. The "dimension sizes" wording of
    ``ArrayParameterRefEntryType`` (line 406) and of the Element
    Description (4.3.2.5.4.1, p. 4-120) speaks of the part's size, not of
    which elements it holds, and the annotation's "OR the Size must be
    specified" (line 3423) names an element neither schema has. No text
    forbids an ``initialValue`` with a part. Earlier versions had a
    ``--resolve-open`` option for the point, ``subset-initial``, which
    refused such an entry by default; its reading ``indices`` is what
    tcs-xtce now always does.

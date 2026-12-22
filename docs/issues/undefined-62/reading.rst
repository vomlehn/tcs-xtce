62. .. _reading-undefined-62:

    **An array** ``initialValue`` **whose count another value gives**
    (`undefined 62`_). By default, tcs-xtce refuses one as unsupported.
    ``--resolve-open initial-array-count:current`` reads its JSON as
    having as many elements as it gives in the dimension that varies, the
    same in each of that dimension's arrays, and then fits it as
    `reading-incomplete-1`_ fits binary data: to the count the other
    value has when the value is first made, cutting elements from the
    end or filling it out with the element type's own ``initialValue``
    (refused where the element type has none); or, where encoding
    computes the count from the data's length, keeping it whole, within
    its largest count. An array of several dimensions is laid out as
    `reading-ambiguous-18`_ says, and cut or filled out in its dimension
    that varies. A count from a ``DiscreteLookupList`` is found, and the
    array refused, as `reading-incomplete-1`_ says for binary data; so is
    one whose count comes from a value that the packet's restriction
    criteria or argument assignments fix at a value other than its
    ``initialValue``, or that two packets sharing the array would fit
    differently. Under ``--match-implementation member-reference:yamcs``,
    an array member of a command's aggregate counted by an earlier member
    of it is fitted to that member's value in the same aggregate.

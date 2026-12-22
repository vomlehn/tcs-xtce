64. .. _reading-undefined-64:

    **The** ``initialValue`` **of a repeated parameter or argument**
    (`undefined 64`_). By default, tcs-xtce refuses an entry with a
    ``RepeatEntry`` whose parameter or argument has an ``initialValue``,
    its own or its type's, as unsupported; a ``Count`` of 1, which XTCE says
    is no repetition, is not refused. ``--resolve-open
    repeat-initial:each`` starts every copy with the ``initialValue``: a
    fixed ``Count`` gives that many copies. Where another value gives
    the ``Count``, the copies follow ``initial-array-count``
    (`reading-undefined-62`_): refused under its ``reject``, and under
    its ``current`` as many as that value's own ``initialValue`` gives,
    even where encoding computes the count from the copies, each the
    repeated ``initialValue`` rather than its type's.

    The same holds of a ``ContainerRefEntry`` with a ``RepeatEntry``
    whose container's entries hold parameters or arguments with an
    ``initialValue``, their own or their types'. By default the document
    is refused, naming the container and the values each copy holds that
    have one; it used to be read, and its copies started empty, so
    encoding a packet or command whose program set none of a copy's
    values failed with ``BadSize``. Under ``repeat-initial:each`` every
    copy starts with those values' ``initialValue``\ s, and those with
    none start unset, as do those an ``IncludeCondition`` makes optional
    and those an assignment fixes; a value the program sets replaces the
    one a copy starts with. A ``Count`` of 1 is no repetition: the one
    copy starts with them under either reading. This applies alike in the
    run-time codec and in the generated Rust, C and Python.

15. .. _reading-ambiguous-15:

    **Algorithms of one name defined in place** (`ambiguous 15`_).
    tcs-xtce takes the reading the schema's note on algorithms supports,
    which all three versions of the schema give: an algorithm's name may
    be its reference to the code outside the document, so algorithms of
    one name are one algorithm, the same code, with one function however
    many places define it. The definitions must agree in what that
    function is: a criterion's, ``CustomAlgorithm``'s or
    ``CustomAlarm``'s definitions of one name must give it the same
    inputs (names and types), and a ``CustomAlgorithm``'s the same number
    of outputs; one name used as two kinds of algorithm, such as a
    transform and a criterion, is refused too, as one function can't be
    both. Each is refused as unsupported; give the algorithms names of
    their own. An ``AlgorithmText``, which tcs-xtce never runs, may
    differ. ``--resolve-open algorithm-names:reject`` refuses a second
    definition of a name, even one alike in all but where it is; one
    definition reached many times, as a base container's criterion is
    for each container derived from it, or a type's transform or alarm
    for each type that inherits it, is still one definition.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open algorithm-names:reject``); the reading above
    is ``algorithm-names:share``, which ``algorithm-names:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

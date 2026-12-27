28. .. _reading-contradictory-28:

    **Instance 0** (`contradictory 28`_). tcs-xtce: the value decoded last
    before the reference; ``--resolve-open instance-zero:first-in-packet`` takes
    the first in the packet, as the schema says.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open instance-zero:reject``); the reading above is
    ``instance-zero:last``, which ``instance-zero:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

    A parameter that a ``RepeatEntry`` lays out several times is held as
    many times as the entry has copies, and a comparison on it reads one
    copy. It doesn't read the copies as a whole array: they are one
    parameter laid out again, not an array, so `undefined 77`_, which is
    about comparing a whole array or aggregate, doesn't apply. Under
    ``reject`` such a comparison is refused wherever the packet holds the
    parameter more than once before it. ``last`` reads the last copy and
    ``first-in-packet`` the first. Where the copies are an
    ``IndirectParameterRefEntry``'s that the packet may leave out, the
    value read in their place is the parameter laid out once, as for any
    entry the packet may leave out. Not yet supported, and refused: the
    last copy where another value gives the ``RepeatEntry``'s count, an
    instance other than 0 of such a parameter, and a parameter that is an
    array or an aggregate.

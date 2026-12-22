99. .. _reading-undefined-99:

    **A number too large for a double** (`undefined 99`_). By default
    tcs-xtce refuses a finite number written in a document as an
    ``xs:double`` that is beyond the largest 64-bit float (about
    1.8E308), such as ``1E400``, ``-1E400`` or ``1.8E308``
    (``--resolve-open double-overflow:reject``), naming it and where it
    is: in an attribute, such as a polynomial's ``coefficient`` or a
    float type's ``initialValue``, as the document is read; in a
    comparison's ``value`` or an argument assignment's for a float, or
    a ``ValueOperand``, as unsupported. ``double-overflow:infinity`` reads
    it as the infinity of its sign, as XML Schema 1.1 and IEEE 754's
    overflow do; it is tcs-xtce 0's reading, which
    ``double-overflow:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    ``INF``, ``-INF`` and ``NaN`` are read under both, and a number too
    small for a double rounds to zero, or to the nearest double, as any
    number does. A number held as text in a packet is
    `reading-undefined-19`_, which refuses one too large with
    ``OutOfRange``.

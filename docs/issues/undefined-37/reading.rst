37. .. _reading-undefined-37:

    **What an initialValue gives** (`undefined 37`_). XTCE says only
    that an ``initialValue`` is the value a parameter or argument starts
    with, the argument's or parameter's own taking precedence over its
    type's. That a value the application sets replaces it is settled by
    that, and needs no option; how a boolean ``initialValue`` written
    ``true`` or ``1`` is read is ``boolean-values``' point
    (`reading-ambiguous-8`_). Three points are left open, each with an
    option of its own.

    *An argument with no value* (``argument-no-value``). tcs-xtce: a
    field starts with its ``initialValue`` and is sent so until the
    application sets it; one with no ``initialValue`` starts zero (or
    empty) in the generated code, which sends it so (see Initial values
    under `Supported XTCE`_), a reading of tcs-xtce's own: XTCE never
    says that an argument with no value is sent, nor that a command
    can't be sent without one. An array of a fixed size starts full,
    each element with no starting value zero; an array whose count
    another value gives starts empty. The run-time codec's ``Store``
    starts such an argument zero (or empty) too, and packs it so: an
    array of a fixed size full, each element not set zero, and an array
    whose count another value gives, no element of which is set, empty,
    as the generated code starts them. Packing checks that zero as it
    checks any value, so one its type doesn't allow, such as a zero
    outside its valid range, fails as such a value does.
    ``argument-no-value:tcsxtce-0`` and ``all:tcsxtce-0`` give the
    reading too, but as tcs-xtce 0 did: the run-time codec refuses to
    pack such an argument with ``Unset`` until it is set, and the
    generated code starts an array of a fixed size whose elements have
    no starting value empty, which encoding refuses until the
    application fills it. The readings differ on an argument a concrete
    meta-command sends, which the application sets, that has no
    starting value: neither its own ``initialValue`` nor its type's (for
    an aggregate, each member's; for an array of a fixed size, each
    element's; for an array whose count another value gives, its own),
    and that no ``ArgumentAssignment`` or ``==`` criterion fixes.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open argument-no-value:reject``), with the
    meta-command and those derived from it; the reading above is
    ``argument-no-value:zero``, which ``argument-no-value:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too. A third reading, ``runtime-error``, is
    planned: encoding, in the generated code as in the run-time codec,
    would fail for an argument the application never set. It needs a
    record, in each language, of which values were set, and isn't built
    yet.

    *A parameter a packet leaves out* (``absent-initial``). XTCE doesn't
    say what a packet gives a parameter with an ``initialValue`` that it
    leaves out: an entry whose ``IncludeCondition`` doesn't hold, one in
    a container included under such a condition, or an alternative an
    indirect entry doesn't choose. tcs-xtce: the packet gives it no
    value, as it gives any value it leaves out, so it has no alarm level
    and the generated code's field is empty (``None`` in Rust); the
    ``initialValue`` is only the value it starts with before anything is
    set. The run-time codec's ``Store``, a table of current values,
    keeps the value it had, as it does for any value a packet leaves
    out: the one the last packet that held it gave, or its
    ``initialValue`` if none has. The readings differ on a parameter
    with a starting value, its own ``initialValue``, its type's, or its
    members' or elements', in such an entry.

    By default tcs-xtce refuses a container or meta-command that holds
    such a parameter as unsupported (``--resolve-open
    absent-initial:reject``), with those derived from it; the reading
    above is ``absent-initial:absent``, which
    ``absent-initial:tcsxtce-0`` and ``all:tcsxtce-0`` give too. Two more
    readings are planned: ``initial-value``, the packet giving such a
    parameter its ``initialValue``, and ``last-value``, the packet giving
    it the value from the last packet that held it, or its
    ``initialValue`` if none has. Neither is built yet: what the
    packet's later entries read of it, what encoding does with the value
    decoding gave, and, for ``last-value``, where the generated code
    would keep values from one packet to the next, which it doesn't do
    now, are still open.

    *A condition reading a value the packet left out*
    (``left-out-read``). A condition, such as an ``IncludeCondition``,
    may read a parameter that an entry before it in the same packet
    holds, where that entry may be left out: its own
    ``IncludeCondition`` doesn't hold. XTCE doesn't say what the
    condition reads then. tcs-xtce offers two readings. ``absent``: the
    value is absent, and ``absent-compare`` (`undefined 34`_) says what
    a comparison with an absent value gives; tcs-xtce 0 read it so, and
    ``left-out-read:tcsxtce-0`` and ``all:tcsxtce-0`` give it.
    ``last-value``: the condition reads the value from the last packet
    that held the parameter, from the run-time codec's current value
    table, as Yamcs reads it; where no packet has held it yet,
    ``no-value-yet-decode`` (`undefined 129`_) says what the condition
    reads. Only the run-time codec keeps the table, through
    ``Mission::unpack_with`` and the other ``_with`` functions; the
    generated codecs refuse ``last-value``. The readings differ only on
    a packet that leaves the entry out. The option is a condition's
    only: a custom algorithm's input that names such a parameter is
    given it absent, as it is given any value the packet leaves out.

    By default tcs-xtce refuses a container that holds such a condition
    as unsupported (``--resolve-open left-out-read:reject``), with
    those derived from it.

    *An initialValue among the earlier values*
    (``initial-in-history``). A condition may read an earlier value of a
    parameter from the run-time codec's current value table, a negative
    ``instance``, -1 being the value recorded before the latest. Before
    any value is recorded the latest is the parameter's
    ``initialValue``, the value it starts with; once one is, XTCE doesn't
    say whether the ``initialValue`` is the value before it or there is
    none. tcs-xtce offers two readings. ``counts``: the ``initialValue``
    is the first value recorded, so it is -1 once one value has come, as
    Yamcs reads it (its ``ProcessorData`` puts each parameter's initial
    value into the last-value cache, and ``LastValueCache`` keeps a value
    already held as the first of the history it starts; Yamcs 5.14.2).
    ``not-counted``: only values recorded after the table is made count,
    so -1 has no value until two have come. Either way a value further
    back than those that have come has none, which the context's
    ``no-value-yet-`` reading decides (`undefined 129`_). The readings
    differ only on a parameter with an ``initialValue``.

    By default tcs-xtce refuses a condition that reads an earlier value
    of a parameter with an ``initialValue`` from the table as
    unsupported (``--resolve-open initial-in-history:reject``), with the
    container and those derived from it.

    *A base's initialValue against an assignment*
    (``assignment-initial``). A meta-command derived from another may
    give an argument of its base a value with an ``ArgumentAssignment``
    other than the one the argument starts with, its own
    ``initialValue`` or its type's. XTCE doesn't say whether the
    assignment fixes the value, the ``initialValue`` being only where it
    starts, or whether the two disagree. tcs-xtce: the assignment fixes
    the value, which the derived meta-command sends; a value the
    application sets for the argument must still be the assigned one.
    tcs-xtce 0's generated code read it so; its run-time codec refused
    to pack such a command, saying, for example, that ``/Sat/Base#K is
    0, but /Sat/D requires K = 7``, until the application set the
    assigned value. The readings differ only where the two values
    differ; an assignment of the value the argument starts with is
    taken.

    By default tcs-xtce refuses such a meta-command as unsupported
    (``--resolve-open assignment-initial:reject``), with those derived
    from it; the reading above is
    ``assignment-initial:assignment-wins``, which
    ``assignment-initial:tcsxtce-0`` and ``all:tcsxtce-0`` give too, but
    there the run-time codec refuses to pack the ``initialValue``
    against the assignment, as tcs-xtce 0 did.

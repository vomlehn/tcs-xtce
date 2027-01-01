60. .. _reading-undefined-60:

    **What a block's step may name, and the values it needs**
    (`undefined 60`_). A step names a concrete ``MetaCommand``, or a
    ``MetaCommandRef``, which is followed to the meta-command it imports.
    The step's values are checked against the arguments' types, and two
    for one argument are an issue.

    *A step naming an abstract meta-command.* tcs-xtce refuses such a
    step as an issue in the document, naming a concrete meta-command to
    use instead.

    Why no option: the schema settles it. A step is a meta-command with
    the argument values to send (XTCE 1.3 schema,
    ``MetaCommandStepType``, line 2023), and abstract meta-commands "are
    not instantiated, rather only used as bases to inherit from"
    (``MetaCommandType``'s ``abstract``, line 2102); the Element
    Description agrees that such a meta-command is not itself a concrete
    command (660.1-G-2, 4.4.5.2.2, p. 4-162). Earlier versions refused
    it as unsupported, with a ``--resolve-open`` option,
    ``block-step-abstract``, whose only resolution was ``reject``; it is
    gone.

    *Where a step's argument values come from.* The schema says a block
    "contains argument values fully specified" (XTCE 1.3 schema,
    ``BlockMetaCommandType``, line 1782), and the Element Description that
    "the argument list and the necessary argument values may be specified
    as well" (660.1-G-2, 4.4.5.4.3, p. 4-180); neither says whether a
    value may come from anywhere but the step. Under ``--resolve-open
    block-step-values:any-source``, tcs-xtce 0's reading, an argument's
    value comes from the step, from an ``ArgumentAssignment`` of the
    meta-command or its bases, or from its ``initialValue``, as the
    Element Description's "may be specified" allows. Under
    ``block-step-values:step-only``, which reads the schema's "fully
    specified" as the step giving them all, the step gives every argument
    its value, and a step that leaves one to an ``ArgumentAssignment`` or
    an ``initialValue`` is an issue. An argument with no value from
    anywhere is an issue under both.

    By default tcs-xtce refuses a step that leaves a value to an
    ``ArgumentAssignment`` or an ``initialValue`` as unsupported
    (``--resolve-open block-step-values:reject``); the reading of
    tcs-xtce 0 is ``block-step-values:any-source``, which
    ``block-step-values:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    *A step naming another* ``BlockMetaCommand``. A step's
    ``metaCommandRef`` is a reference, and the schema says each step is "a
    MetaCommand with associated arguments" (XTCE 1.3 schema,
    ``MetaCommandStepListType``, line 2018), without saying whether it may
    name a block. By default tcs-xtce refuses such a step as unsupported
    (``--resolve-open block-nesting:reject``); tcs-xtce 0 refused it too,
    as an issue in the document. Under ``block-nesting:expand``, a reading
    of tcs-xtce's own, the step is replaced by the named block's steps, in
    order, those naming blocks expanded in turn; a step naming a block
    gives no values, as a block has no arguments, and one that does is an
    issue. Under every reading, a block that reaches itself through such
    steps is refused as a loop, naming each step of it; two paths to one
    block are not a loop.

    *A step value for an argument an* ``ArgumentAssignment`` *fixes.*
    Neither document says whether a step may give one. By default
    tcs-xtce refuses such a step as unsupported (``--resolve-open
    block-step-override:reject``); tcs-xtce 0 refused it too, as an issue
    in the document.
    Under ``block-step-override:step``, a reading of tcs-xtce's own, the
    step's value takes the assignment's place: it is reported among the
    step's values, checked against the argument's type, and the step
    sends it: the run-time codec's ``pack_block`` packs the step with the
    step's value in the argument, the assignment waived for that step
    alone. Packing the meta-command by itself, with ``pack``, still writes
    what the assignment fixes, and fails with ``Requires`` if another
    value is set for the argument, since the meta-command, unlike the
    step, has only the assignment's value. Under
    ``block-step-values:step-only``, a step gives every argument its
    value, those an assignment fixes too, so a step of a meta-command
    with assignments is read only under ``block-step-override:step``.

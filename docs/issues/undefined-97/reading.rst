97. .. _reading-undefined-97:

    **A value given for an entry left out** (`undefined 97`_). When a
    packet or command is encoded, an entry whose ``IncludeCondition``
    doesn't hold is left out, and so is every entry inside it, such as
    those of a container it includes. Under ``--resolve-open
    excluded-value:runtime-error``, the default, encoding fails with
    ``Excluded`` (``XTCE_PK_EXCLUDED`` in C), naming the field and why
    it is left out, if a value is given for a field of such an entry: in the
    generated Rust and Python, a field that isn't ``None``; in the
    generated C, one whose ``has_`` flag is set; in the run-time codec, a
    slot the program set, not one unpacking filled. Under
    ``excluded-value:ignore`` the value is dropped, and the packet is
    written without it. A size or count the packet works out, a value
    the packet fixes, and a checksum field are never a value given;
    nor are an argument's value that an ``ArgumentAssignment`` fixes
    and an argument's or parameter's ``initialValue``, so leaving out an
    entry that has one is never refused under either reading. Only
    a value that ends up nowhere in the packet is refused: a field that
    another entry of the packet writes, one whose own include conditions
    hold, isn't. With
    ``flag`` 0 and ``extra`` included only where ``flag`` is 1, ``extra``
    given 0xAA makes encoding fail under one, and gives ``flag`` and what
    follows it under the other. Both readings are tcs-xtce's own, applied
    alike in the generated Rust, C and Python and in the run-time codec.

    The same holds for two other constructs that leave out a value
    given, though they aren't ``IncludeCondition`` entries: the
    parameters an ``IndirectParameterRefEntry`` can hold but its
    selecting value didn't choose, and the entries of the containers
    derived from an abstract one that a container includes but that
    weren't chosen, as ``dynamic-match:first`` or ``dynamic-match:overlay``
    chooses them. ``Excluded`` then says which selecting value chose
    which parameter, or which container was chosen instead, or that none
    was. Here too only a value that ends up nowhere in the packet is
    refused: the entries of the abstract container itself are always
    written, and a value that is also written where an alternative taken
    holds it, or by another entry outside the group, isn't refused.

    For all three, in the generated code each entry is a field of its
    own, so a field is never written by another entry, and a value given
    for one left out is always refused. A field is written by two
    entries only in the run-time codec, where the entries of one
    parameter in containers laid over one another
    (``dynamic-match:overlay``) share its slots; there, another entry of
    one parameter in the packet has no slots of its own, and so is a
    field of its own as well.

    Refusing the document isn't offered, so ``excluded-value`` has no
    ``reject``, an exception the user approved to the rule that the most
    restrictive reading is the default: only a value a program gives
    relies on the point, never the document, and refusing it there would
    refuse every ``IncludeCondition``. The default refuses the value when
    it comes.

79. .. _reading-contradictory-79:

    **A condition on a value that comes later** (`contradictory 79`_).
    tcs-xtce refuses a criterion, an ``IncludeCondition`` or an
    ``IndirectParameterRefEntry`` on a value the telemetry packet decodes
    after it as unsupported (``--resolve-open forward-condition:reject``),
    citing the Green Book (5.8.4). For an ``IndirectParameterRefEntry`` or
    a lookup's criteria no reading is reasonable, as the value isn't known
    when the condition is, and they are refused under every resolution.
    For an ``IncludeCondition`` one is, though not yet implemented (see
    `Not implemented`_): ``forward-condition:history`` would test it
    against the parameter's value from the last packet that held it, as
    the Green Book reads an instance of zero, "the last decommutated value
    of the named Parameter (Last Recorded Value)" (660.1-G-2, 3.4.4, p.
    3-18), and a reference no entry of the container answers, which "refers
    to a conceptual received telemetry table" (5.8.3, p. 5-29). Until it
    is, such an ``IncludeCondition`` is refused under every resolution. For
    a derived container's
    ``RestrictionCriteria`` on its own entries, one is:
    ``decode-then-test`` decodes the derived container's entries first,
    then tests its criteria, as the Green Book's 5.8.3 (p. 5-29:
    unqualified references "first refer to the entries in that
    container") and its example in 4.3.4.9.3 (p. 4-151) read them (see
    `reading-contradictory-17`_). A value the packet doesn't hold at all
    is `undefined 168`_'s (see `reading-undefined-168`_). A
    ``MathOperationCalibrator``'s operand naming a value decoded later is
    not a condition: it is an input with no value yet (see
    `reading-undefined-85`_).

    For such ``RestrictionCriteria``, ``forward-condition:history`` is
    planned too, though not yet implemented (see `Not implemented`_): the
    criteria would be tested before the derived container's entries are
    decoded, against the value each names from the last packet that held
    it, as Yamcs tests them.

    A command's ``IncludeCondition`` may compare an argument whose entry
    comes after it in the ``CommandContainer``, as one sending a
    ``Payload`` only when a later ``Mode`` is 2 does. ``reject``, the
    default, refuses it as unsupported, as ``decode-then-test`` does too,
    which reads telemetry's criteria alone. ``forward-condition:given-value``
    reads it for building the command: encoding tests the condition
    against the value the program gives the later argument, as it gives
    every argument before encoding starts. Decoding a received command
    can't, as the later argument isn't read yet where the condition is, so
    decoding such a command fails with ``Undecodable``
    (``XTCE_PK_UNDECODABLE`` in C), in the run-time codec and in the
    generated Rust, C and Python alike: it can be built, not decoded.
    Only an argument whose later entry holds it whole and once is read
    so; one whose entry is repeated or holds part of an array, one the
    command's entries never hold, and one an included container holds,
    stay refused under every resolution.

    Each command is judged by its own packet. A derived meta-command
    whose own entry places an argument that a base meta-command's
    condition compares, and that no entry of the base places, holds the
    argument after the condition: ``reject`` refuses it, offering
    ``given-value``, which tests the condition against the value the
    program gives the argument, as above, where that entry holds it
    whole and once. The base meta-command alone, which never holds the
    argument, is `undefined 171`_'s (see `reading-undefined-171`_).

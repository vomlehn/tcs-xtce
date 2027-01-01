64. .. _reading-contradictory-64:

    **Which way a transmission constraint works** (`contradictory 64`_).
    tcs-xtce gives a transmission constraint to the application as data
    and never acts on it (see Sending a command under `Supported
    XTCE`_), so the reading is one it reports: each constraint carries
    ``send_when_true``, false, which says the application is to hold the
    command while the condition is true. ``--match-implementation
    constraint-sense:yamcs`` makes it true, holding the command until the
    condition is true, as Yamcs does: its
    ``CommandQueueManager.TransmissionConstraintChecker.check`` keeps a
    command pending while a constraint's criteria don't match (checked at
    Yamcs 5.14.2). The Rust, C and Python run-time interfaces report it
    alike; the generated code holds no transmission constraints.

    Why no option: the specification and the schema's annotation of
    ``TransmissionConstraintList`` say the same thing, that a constraint
    "may block the transmission of the command if the constraint
    condition is true" (XTCE 1.3, 6.1.3.2.4, p. 15; XTCE 1.3 schema, line
    2367); only the informative Element Description's example holds the
    command until its condition is true (660.1-G-2, 4.4.5.3.2, p.
    4-171), and where it contradicts the normative text, the normative
    text is followed. The ``--resolve-open`` issue ``constraint-sense``,
    with its ``reject`` and ``send-when-true`` readings, is gone, and so
    is its ``tcsxtce-0`` pin, ``send-when-true``: tcs-xtce 0 described
    the condition as one "that must hold before the command may be
    sent".

64. .. _reading-contradictory-64:

    **Which way a transmission constraint works** (`contradictory 64`_).
    tcs-xtce gives a transmission constraint to the application as data
    and never acts on it (see Sending a command under `Supported
    XTCE`_), so the reading is one it reports: each constraint carries
    ``send_when_true``, which says whether the application is to hold
    the command until the condition is true or while it is true.

    By default tcs-xtce refuses as unsupported a meta-command that has a
    ``TransmissionConstraint``, its own or one it inherits
    (``--resolve-open constraint-sense:reject``), as only there does the
    point arise. ``constraint-sense:block-when-true`` reports that the
    command is held while the condition is true (``send_when_true``
    false), as the specification's description of
    ``TransmissionConstraintList`` and the schema's annotation of it say.
    ``constraint-sense:send-when-true`` reports that it is held until the
    condition is true (``send_when_true`` true), as the Element
    Description says, and as Yamcs does: its command queue keeps a command
    waiting until each constraint's criteria hold (Yamcs 5.14,
    ``CommandQueueManager``). tcs-xtce 0 reported the condition without a
    reading, describing it as one "that must hold before the command may
    be sent", so ``constraint-sense:tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``send-when-true``. The Rust, C and Python run-time interfaces report
    it alike; the generated code holds no transmission constraints.

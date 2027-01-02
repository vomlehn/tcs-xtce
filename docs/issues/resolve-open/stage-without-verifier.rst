* - ``stage-without-verifier``
  - ``reject``
  - A meta-command whose ``Interlock`` (its own or its nearest base's)
    waits for, or one of whose alarm suspensions starts at, a stage
    that none of its verifiers, its bases' included, checks is refused
    as unsupported, and so is one with some verifiers one of whose
    ``ParameterToSet`` is made at such a stage before ``complete``: XTCE
    takes such a stage as completed only for a parameter to set, and
    doesn't say when (`incomplete 12`_). A ``ParameterToSet`` at
    ``complete`` is set once all the command's verifiers have passed, as
    the schema says, under either resolution. ``release``, which no
    verifier checks, and ``failed`` are never refused under this
    setting, and nor is an
    alarm suspension or a ``ParameterToSet`` of a meta-command with no
    verifiers at all, which the Element Description settles. Its
    ``Interlock`` is refused like any other: the Element Description
    says nothing of an ``Interlock`` waiting for a stage no verifier
    checks, and has the ``Interlock`` "tied to a verifier"
    (4.4.5.3.5.5, p. 4-174). tcs-xtce 0.8.1 and earlier read every such
    wait as ``assumed`` does, and so read a document this refuses.
* -
  - ``assumed``
  - The stage is reported as given, to be taken as reached when the
    stage before it is; an ``Interlock`` of a meta-command with no
    verifiers is so released when the command is, and a parameter to
    set at such a stage is made then. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: by analogy with the Element
    Description, 4.4.5.3.7, p. 4-178, which takes such a stage as
    completed for a parameter to set, and, for a meta-command with no
    verifiers, 4.4.5.3.8, p. 4-179.
* -
  - ``failed-windows-close``
  - Reads one stage alone: ``complete`` on a meta-command whose only
    verifiers, its bases' included, are ``FailedVerifier`` elements,
    for a ``ParameterToSet``, an ``Interlock`` and an alarm suspension
    waiting for it alike. ``complete`` is reached once every
    ``FailedVerifier``'s check window has closed without its condition
    holding: the parameter is set, the ``Interlock`` released and the
    suspension started then. If any holds, the command failed: the
    parameter isn't set, the ``Interlock`` is never released, and the
    suspension ends as the command fails. Each is reported as given.
    Where a ``FailedVerifier`` has an ``ArgumentRestrictionList``,
    ``verifier-restricted`` decides whether its window is waited for.
    Everything else is refused as under ``reject``, the message naming
    ``failed-windows-close`` and offering ``assumed``. Source: the
    user's decisions Q-dp-15 (the parameter to set) and Q-dp-24 (the
    ``Interlock`` and the alarm suspension), 2027-01-01; no XTCE
    document says it. It takes the schema's "after the command has been
    verified (all verifications have passed)" (XTCE 1.3,
    ``ParameterToSetType``'s annotation, line 2255) to be met for such a
    command when no ``FailedVerifier`` has fired by the time its window
    closes, and applies the same stage to every wait.

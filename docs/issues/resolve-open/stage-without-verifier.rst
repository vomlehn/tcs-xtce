* - ``stage-without-verifier``
  - ``reject``
  - A meta-command whose ``Interlock`` (its own or its nearest base's)
    waits for, or one of whose alarm suspensions starts at, a stage
    that none of its verifiers, its bases' included, checks is refused
    as unsupported, as XTCE says when such a stage is reached only for
    a parameter to set (`incomplete 12`_). ``release``, which no
    verifier checks, and ``failed`` are never refused under this
    setting, and nor is anything of a meta-command with no verifiers
    at all, whose suspensions start at its release and whose
    ``Interlock`` is released at once.
* -
  - ``assumed``
  - The stage is reported as given, to be taken as reached when the
    stage before it is, as the Element Description has it for a
    parameter to set. It was the default before 1.0; ``tcsxtce-0``
    takes it. Source: the Element Description, 4.4.5.3.7, p. 4-178.

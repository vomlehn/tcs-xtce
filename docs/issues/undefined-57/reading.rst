57. .. _reading-undefined-57:

    **Inheriting constraints, an Interlock and alarm suspensions**
    (`undefined 57`_). tcs-xtce follows the Element Description's Table
    4-20: a meta-command's transmission constraints come first, then each
    base's in turn; its ``Interlock`` replaces its bases', and it has its
    nearest base's when it gives none; and its alarm suspensions come
    first, each replacing a base's for the same parameter. Source: the
    Element Description's Table 4-20 (4.4.5.2.3.4, pp. 4-164 and 4-165);
    the specification says nothing. ``--resolve-open
    sending-inheritance:base-first`` puts each base's transmission
    constraints first instead, the furthest base's first, then the
    meta-command's own, and inherits the rest as ``inherit`` does. Source:
    the schema, whose ``TransmissionConstraintListType`` says a
    meta-command's constraints are "Appended to the TramsmissionConstraint
    List of the base command. Constraints are checked in order." (XTCE 1.3
    schema, line 2394; XTCE 1.2, line 2320; XTCE 1.1, line 1013). The
    readings differ on a meta-command any of whose bases gives a
    ``TransmissionConstraintList``, an ``Interlock`` or
    ``ParametersToSuspendAlarmsOnSet``, which another reading may leave
    out or combine otherwise.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open sending-inheritance:reject``); the
    reading above is ``sending-inheritance:inherit``, which
    ``sending-inheritance:tcsxtce-0`` and ``all:tcsxtce-0`` give too. It
    governs these three alone: a base's significances are reported as
    `reading-contradictory-74`_ says, its verifiers combine as
    ``--resolve-open verifier-inheritance`` (or ``--match-implementation
    verifier-inheritance:yamcs``) says, and its parameters to set as
    ``parameter-to-set-inheritance`` says, none of them under
    ``sending-inheritance``.

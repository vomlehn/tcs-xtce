57. .. _reading-undefined-57:

    **Inheriting constraints, an Interlock and alarm suspensions**
    (`undefined 57`_). tcs-xtce follows the Element Description's Table
    4-20 (4.4.5.2.3.4, pp. 4-164 and 4-165): a meta-command's
    ``Interlock`` replaces its bases', and it has its nearest base's when
    it gives none; and its alarm suspensions come first, then each base's,
    one for the same parameter as a suspension already taken being left
    out, so that the nearest one's for a parameter holds. The order of
    its transmission constraints and its bases' is `contradictory 90`_,
    which ``--resolve-open sending-inheritance`` reads
    (`reading-contradictory-90`_).

    Why no option: the specification and the schemas say nothing of how a
    derived meta-command inherits an ``Interlock`` or
    ``ParametersToSuspendAlarmsOnSet``, and the Element Description's
    Table 4-20 settles both, as `Where the Element Description settles a
    point`_ says. Before, ``sending-inheritance`` covered these too, and
    its ``reject`` refused a meta-command whose base gave either.

    A base's significances are reported as `reading-contradictory-74`_
    says, its verifiers combine as ``--resolve-open
    verifier-inheritance`` (or ``--match-implementation
    verifier-inheritance:yamcs``) says, and its parameters to set as
    ``parameter-to-set-inheritance`` says.

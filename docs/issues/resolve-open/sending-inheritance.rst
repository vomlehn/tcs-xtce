* - ``sending-inheritance``
  - ``reject``
  - A meta-command whose base gives a ``TransmissionConstraintList``,
    an ``Interlock`` or ``ParametersToSuspendAlarmsOnSet`` is refused
    as unsupported (`undefined 57`_). Significances, verifiers and
    parameters to set have issues of their own.
* -
  - ``inherit``
  - Its transmission constraints come first, then each base's; its
    ``Interlock`` replaces its bases', or is its nearest base's; its
    alarm suspensions come first, each replacing a base's for the same
    parameter. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the Element Description's Table 4-20 (4.4.5.2.3.4, pp.
    4-164 and 4-165).
* -
  - ``base-first``
  - As ``inherit``, but each base's transmission constraints come
    first, the furthest base's first, then its own. Source: the
    schema's ``TransmissionConstraintListType`` (XTCE 1.3, line 2394;
    1.2, line 2320; 1.1, line 1013).

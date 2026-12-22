* - ``sending-inheritance``
  - ``reject``
  - A meta-command along whose chain of base meta-commands, its own
    included, more than one meta-command gives a
    ``TransmissionConstraintList`` is refused as unsupported
    (`contradictory 90`_). An ``Interlock`` and alarm suspensions are
    inherited as the Element Description says under every reading
    (`undefined 57`_).
* -
  - ``inherit``
  - Its own transmission constraints come first, then each base's in
    turn. It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    the Element Description's Table 4-20 (4.4.5.2.3.4, p. 4-164).
* -
  - ``base-first``
  - Each base's transmission constraints come first, the furthest
    base's first, then its own. Source: the schema's
    ``TransmissionConstraintListType`` (XTCE 1.3, line 2394; 1.2, line
    2320; 1.1, line 1013).

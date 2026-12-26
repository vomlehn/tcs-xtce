* - ``constraint-sense``
  - ``reject``
  - A meta-command that has a ``TransmissionConstraint``, its own or
    one it inherits, is refused as unsupported, as XTCE doesn't say
    whether the constraint holds the command while its condition is true
    or until it is (`contradictory 64`_).
* -
  - ``block-when-true``
  - Each constraint is reported as holding the command while its
    condition is true. Source: the specification and the schema's
    annotation of ``TransmissionConstraintList``.
* -
  - ``send-when-true``
  - Each constraint is reported as holding the command until its
    condition is true. ``tcsxtce-0`` takes it. Source: the Element
    Description; Yamcs does the same.

* - ``space-system-at-risk``
  - ``reject``
  - A meta-command that inherits a ``Significance`` without
    ``spaceSystemAtRisk`` from a base meta-command in another
    SpaceSystem is rejected, as which SpaceSystem is "the current
    SpaceSystem" there XTCE doesn't say (`undefined 54`_). Only a
    significance in force is inherited (Table 4-20 of the Element
    Description): a base's ``DefaultSignificance`` that the meta-command's
    own overrides is not, and is never rejected.
* -
  - ``defining``
  - The base's SpaceSystem, which defines the significance.
* -
  - ``issuing``
  - The derived meta-command's SpaceSystem, whose issuance it is.

75. .. _reading-contradictory-75:

    **Where a base meta-command's parameters to set go**
    (`contradictory 75`_). Where only one meta-command along the chain
    gives parameters to set, they are taken as they are. Where more than
    one does, the document is rejected (``--resolve-open
    parameter-to-set-inheritance:reject``). Under every other reading a
    derived command's entry for a parameter that a base also sets
    overrides the base's, as the Element Description's Table 4-20 says,
    which the specification and the schemas leave unsaid.
    ``parameter-to-set-inheritance:base-first-in-place`` appends each
    derived command's to its base's, as the specification and the
    schemas say, an overriding entry taking the place of the base's;
    ``base-first-moved`` appends them too, an overriding entry going
    after all the base's and the base's being dropped; and
    ``own-first-replace`` puts the derived command's first, each
    replacing a base's for the same parameter, as Table 4-20 says.
    The reading ``base-first-all``, which appended them and kept every
    base's entry, overridden or not, was removed, as Table 4-20's
    overriding holds under every reading.

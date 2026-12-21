75. .. _reading-contradictory-75:

    **Where a base meta-command's parameters to set go**
    (`contradictory 75`_). Where only one meta-command along the chain
    gives parameters to set, they are taken as they are. Where more than
    one does, the document is rejected; ``--resolve-open
    parameter-to-set-inheritance:base-first-all`` appends each derived
    command's to its base's, keeping all, and ``own-first-replace`` puts the
    derived command's first, each replacing a base's for the same
    parameter.

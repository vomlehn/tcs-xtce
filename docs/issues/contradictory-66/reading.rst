66. .. _reading-contradictory-66:

    **Inheriting constraints, verifiers and parameters to set** (`contradictory
    66`_). For verifiers, a stage of one verifier is the derived
    meta-command's own, as every source agrees. Where both it and its base
    give Complete verifiers, or both give Execution verifiers, tcs-xtce
    rejects the meta-command; ``--resolve-open verifier-inheritance``
    combines them as the schema, the specification or the Element
    Description says (see `Resolving open issues: --resolve-open`_).
    Yamcs keeps the base's verifier of a stage and
    drops the derived command's, against all three, and keeps only the
    first of several Complete verifiers with no names, taking a named
    verifier's stage to be its name;
    ``--match-implementation verifier-inheritance:yamcs`` copies it.
    tcs-xtce reports transmission constraints and parameters to set as
    data (see Sending a command under `Supported XTCE`_): a meta-command's
    transmission constraints come first, then each base's in turn, as
    `reading-undefined-57`_ says, and its parameters to set combine with
    its bases' as `reading-contradictory-75`_ says.

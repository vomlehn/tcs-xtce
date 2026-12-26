39. .. _reading-undefined-39:

    **Assignments in an included container** (`undefined 39`_). tcs-xtce
    reads what XTCE leaves unstated so:

    * a copy is plain only when no ``IncludeCondition`` or
      ``RepeatEntry`` encloses it, at any depth of inclusion;
    * otherwise the innermost enclosing kind decides whether it is
      conditional or repeated;
    * the whole ``BaseMetaCommand`` chain of the included meta-command
      supplies the assignments, the most derived winning;
    * a meta-command that includes another's container can't assign the
      included container's arguments.

    Then, with ``--resolve-open included-assignment:checked``, a plain
    copy's assigned values are written by the codec, as the command's
    own are; a conditional or repeated copy's are values the application
    sets, which decoding and encoding check, and which the run-time codec
    gives slots of their own, named through the includes as
    docs/runtime-codec-design.rst describes. With
    ``--resolve-open included-assignment:fixed``, every copy's are
    written by the codec and checked when decoding, and are no fields:
    a conditional copy's when its condition holds, each repeated copy's
    in every copy. A repeated copy that holds nothing but what it is
    fixed at has nothing to set, and the run-time codec writes as many
    copies as its count says. Both cover argument assignments and ``==``
    restriction criteria with a constant alike. Under ``fixed``, a value
    whose size or count a fixed value gives has the size that value
    gives, the same in every copy: an array a fixed count, a string or
    binary value a fixed size. A fixed value that gives no size the
    value allows -- not a whole, non-negative number of its units, or
    more than its largest -- is refused, naming both values, with or
    without ``--skip-unsupported`` (see `Issues in the documents`_).

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open included-assignment:reject``); the reading
    above is ``included-assignment:checked``, which
    ``included-assignment:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

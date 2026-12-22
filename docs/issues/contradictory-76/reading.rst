76. .. _reading-contradictory-76:

    **How a block's step gives argument values** (`contradictory 76`_).
    tcs-xtce follows the schemas: a step's values are in an
    ``ArgumentAssignmentList``. A step with the Element Description's
    ``ArgumentList`` is refused, with a message that says it is that
    example's form and what to write instead.

    Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
    p. 16), which has only the ``ArgumentAssignmentList`` (XTCE 1.3 schema,
    ``MetaCommandStepType``, line 2033), so the example's form is invalid, with
    nothing to read; tcs-xtce's refusal already says what to write.

171. .. _reading-undefined-171:

     **A command's condition on an argument no entry places**
     (`undefined 171`_). A command container entry's ``IncludeCondition``
     whose ``Comparison``, ``ComparisonList`` or ``BooleanExpression``
     compares an argument of the meta-command, or of a base
     meta-command, that no entry of the command places compares, when the
     command is built, the value the program gives the argument, or the
     one it gets from the rules for an argument with no value
     (``argument-no-value``); the generated codecs keep the argument as a
     field of the command, as they keep any other. Decoding such a
     command fails with ``Undecodable``, naming the condition, whether or
     not decoding would reach it, as the packet never holds the value; a
     command derived from such a meta-command fails the same way. An
     ``ArgumentAssignment`` to such an argument in a derived meta-command
     fixes it, as it fixes any argument: the condition compares the value
     assigned, the generated codecs give the derived command no field for
     it, and decoding still fails with ``Undecodable``. Each command is
     judged by its own packet: a derived meta-command that places, in an
     entry of its own, an argument a base meta-command's condition
     compares holds it after the condition, which is `contradictory 79`_'s
     (see `reading-contradictory-79`_), while the base alone stays this
     point's. Where an entry of another entry list, such as a container
     the command includes, places the argument after the condition, it is
     refused, as a criterion on an argument "not decoded before it".

     Why no option: the schema settles it. An argument reference "is
     always resolved locally to the metacommand" (XTCE 1.3 schema,
     ``ArgumentInstanceRefType``, line 1549), and arguments are local to
     it (line 1569) and supplied by an operator or automation software
     (XTCE 1.3 specification, 6.1.3.2.2, pp. 14-15), so the value compared
     is the one the command is built with, placed or not; the schema uses
     argument values no entry places elsewhere too, in the
     ``ArgumentRestrictionList`` (lines 1941 and 2373). Nothing requires a
     command to be decodable from its bytes alone. Earlier versions had a
     ``--resolve-open`` option, ``condition-unplaced-argument``, which
     refused such a condition by default (the user, 2026-12-26); its
     reading ``argument-value`` is what tcs-xtce now always does.

     ``--match-implementation condition-unplaced-argument:yamcs`` leaves
     the condition of an ``ArgumentRefEntry`` or a ``FixedValueEntry``
     out, as Yamcs 5.14.2 does, which never reads it, so that the entry
     is always there; each such condition gives a warning when the
     document is read, naming the meta-command, the entry and the
     argument. Yamcs reads the condition of other entries, and so under
     it such a condition on another entry compares the value given, as
     XTCE says.

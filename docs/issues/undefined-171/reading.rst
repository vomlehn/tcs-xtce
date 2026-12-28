171. .. _reading-undefined-171:

     **A command's condition on an argument no entry places**
     (`undefined 171`_). A command container entry's
     ``IncludeCondition`` whose ``Comparison``, ``ComparisonList`` or
     ``BooleanExpression`` compares an argument of the meta-command, or
     of a base meta-command, that no entry of the command places is
     refused as unsupported by default (``--resolve-open
     condition-unplaced-argument:reject``), the refusal naming the
     meta-command, the entry and the argument. Before this point it was
     refused too, as a criterion on an argument "not decoded before it",
     which remains the refusal where an entry of another entry list, such
     as a container the command includes, places the argument after the
     condition.

     ``argument-value`` compares, when the command is built, the value
     the program gives the argument, or the one it gets from the rules
     for an argument with no value (``argument-no-value``); the generated
     codecs keep the argument as a field of the command, as they keep
     any other. Decoding such a command fails with ``Undecodable``,
     naming the condition, whether or not decoding would reach it, as the
     packet never holds the value; a command derived from such a
     meta-command fails the same way. An ``ArgumentAssignment`` to such
     an argument in a derived meta-command fixes it, as it fixes any
     argument: the condition compares the value assigned, the generated
     codecs give the derived command no field for it, and decoding still
     fails with ``Undecodable``. Each command is judged by its own
     packet: a derived meta-command that places, in an entry of its own,
     an argument a base meta-command's condition compares holds it after
     the condition, which is `contradictory 79`_'s (see
     `reading-contradictory-79`_), while the base alone stays this
     point's.

     ``--match-implementation condition-unplaced-argument:yamcs`` leaves
     the condition of an ``ArgumentRefEntry`` or a ``FixedValueEntry``
     out, as Yamcs 5.14.2 does, which never reads it, so that the entry
     is always there; each such condition gives a warning when the
     document is read, naming the meta-command, the entry and the
     argument. Yamcs reads the condition of other entries, and so under
     it such a condition on another entry is refused as unsupported.

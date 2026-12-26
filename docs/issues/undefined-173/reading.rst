173. .. _reading-undefined-173:

     **An argument assigned whole and by a part in one list**
     (`undefined 173`_). A ``BaseMetaCommand``'s
     ``ArgumentAssignmentList`` that assigns an argument whole and an
     element or member of it too is refused as unsupported by default
     (``--resolve-open assignment-whole-and-part:reject``), the refusal
     naming the meta-command, the argument and the part.

     ``part-overrides`` would take the whole value, each part assigned
     replacing its piece of it, and ``--match-implementation
     assignment-whole-and-part:yamcs`` would take the whole value and
     leave the parts out, as Yamcs 5.14.2 does. Both need the whole value
     of an aggregate or an array from an ``argumentValue``, whose form
     XTCE gives only for an ``initialValue``, and that isn't yet
     supported: under either, such a list is refused as not yet
     supported, the refusal saying to assign the argument by its parts
     alone.

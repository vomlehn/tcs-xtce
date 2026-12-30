179. .. _reading-undefined-179:

     **An array's or an aggregate's whole value in an argumentValue**
     (`undefined 179`_). A ``BaseMetaCommand``'s ``ArgumentAssignment``
     whose ``argumentValue`` gives the whole value of an array or an
     aggregate argument is refused as unsupported by default
     (``--resolve-open assignment-whole-value:reject``), the refusal
     naming the meta-command, the argument and the value.

     ``json`` reads it as JSON, as an array's or an aggregate's
     ``initialValue`` is read (`reading-undefined-53`_), but with every
     member of each aggregate given, as the assignment fixes the whole
     value: a member left out is refused as invalid, where an
     ``initialValue``'s would take the member's own ``initialValue``. An
     array of more than one dimension follows ``--resolve-open
     json-dimensions``. The value is compared, and encoded, element by
     element and member by member, in the run-time codec and the
     generated Rust, C and Python alike. With it,
     ``assignment-whole-and-part:part-overrides`` and
     ``--match-implementation assignment-whole-and-part:yamcs``
     (`reading-undefined-173`_), and ``assignment-parts-inherited``
     over a base's whole value (`reading-undefined-174`_), can be read.
     Not yet supported, and refused under either reading: a whole value
     of an array whose size or layout another value gives, or of an
     aggregate or array holding one. A ``MetaCommandStep``'s value, and a
     verifier's ``ArgumentRestriction``, still give scalar values alone.

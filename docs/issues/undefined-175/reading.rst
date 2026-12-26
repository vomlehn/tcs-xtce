175. .. _reading-undefined-175:

     **An element assigned in an array whose size is known when sent**
     (`undefined 175`_). An ``ArgumentAssignment`` to an element of an
     array argument whose size is known only when the command is sent,
     such as one a ``DynamicValue`` gives, is refused as unsupported by
     default (``--resolve-open assignment-variable-element:reject``), the
     refusal naming the meta-command and the element.

     ``refuse-if-short`` accepts it. When the command is built, an array
     with no element at the place assigned is a run-time error,
     ``ShortArray`` (``XTCE_PK_SHORT_ARRAY`` in C), naming the argument,
     the element's place, counted from 0, and the number of elements the
     array has; an array that has the element must hold the value
     assigned there, or building the command fails with ``Mismatch``, as
     for any assignment the program's value contradicts. Decoding such a
     command checks the element too. The run-time codec and the
     generated Rust, C and Python behave alike. Not yet supported, and
     refused under either reading: an element of such an array inside an
     aggregate or another array, and an array of more than one
     dimension.

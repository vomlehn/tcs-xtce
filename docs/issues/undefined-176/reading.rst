176. .. _reading-undefined-176:

     **A packet that holds another value of a constant parameter**
     (`undefined 176`_). Decoding a packet that holds a value of a
     parameter whose ``ParameterProperties`` give
     ``dataSource="constant"`` other than its current value fails by
     default (``--resolve-open constant-changed:runtime-error``) with
     ``Changed`` (``XTCE_PK_CHANGED``, 30, in C), naming the parameter,
     the packet's value and the current value, each as its canonical
     text; a packet's value longer than 44 bytes as text is cut, and
     ``...`` marks the cut. The run-time codec, and the Rust, C and
     Python a binding generates, all check it; through the C bridge to
     the run-time codec the message says "another value", as its result
     has no room for the packet's. Until tcs-xtce keeps a table of current
     values, which is designed but not yet built, a constant's current
     value is its ``initialValue``. Under the default,
     a constant with no ``initialValue``, one whose aggregate
     ``initialValue`` gives a member no value, one whose float
     ``initialValue`` its 32-bit IEEE 754 encoding can't hold exactly,
     and one whose float encoding isn't IEEE 754 are refused as not
     supported yet. A packet that leaves the parameter out, as an entry
     whose ``IncludeCondition`` doesn't hold, isn't checked, and nor is
     encoding: a constant's value is written as the program gives it.

     ``update`` delivers the packet's value, which will become the
     parameter's current value once tcs-xtce keeps a table of current
     values. It was the default before 1.0, as tcs-xtce 0 never read
     ``dataSource``, and ``constant-changed:tcsxtce-0`` and
     ``all:tcsxtce-0`` take it.

     ``--match-implementation constant-changed:yamcs`` delivers the
     packet's value for that packet and keeps the first value, the
     ``initialValue``, as the current one, as Yamcs 5.14.2 does. Until
     tcs-xtce keeps a table of current values, that delivers what
     ``update`` delivers.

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
     value is its ``initialValue``.

     The values are compared by their canonical texts, the text each
     runtime's ``describe`` writes. A float ``initialValue`` is first
     rounded to the nearest value the parameter's float encoding holds,
     in any float format, as encoding it would round it: one the
     encoding can't hold exactly, such as 0.1 in 32 bits, is compared as
     the value a packet holds for it. Two floats are the same where
     their texts are: -0.0 differs from 0.0, as their texts do, and every
     NaN is the same as every other, as each is written ``NaN``. Where an
     aggregate's ``initialValue`` gives only some of its members, at any
     depth, each member it gives is checked, named by its path, such as
     ``K.Hi``, and the others aren't.

     A constant with no ``initialValue`` has no current value to compare
     the packet's with. By default (``--resolve-open
     constant-no-initial:reject``) a document that places one is
     refused; ``constant-no-initial:unchecked`` delivers each packet's
     value of it unchecked, as tcs-xtce 0 did
     (``constant-no-initial:tcsxtce-0``). A third reading,
     ``first-packet``, which would make the first packet's value the
     current one and check each later packet's against it, is planned
     for once tcs-xtce keeps a table of current values.

     A float or integer ``initialValue`` of a calibrated type, whose
     encoding holds the raw value, is compared as the value a packet
     holds for it: it is taken back through the calibrator to its raw
     value, which is rounded to what the encoding holds, as encoding it
     would round it, and calibrated again, as decoding calibrates it; an
     integer type's calibrated value is then rounded to an integer as
     decoding rounds it (``calibrated-rounding``, `undefined 14`_), and
     refused where the type can't hold the result. Taking a telemetry
     type's calibrator back is what ``calibrator-inverse`` reads
     (`undefined 158`_): under ``calibrator-inverse:reject``, the default,
     a document that places such a constant is refused, and the message
     names the two readings that read it, ``calibrator-inverse:invert``,
     which takes the calibrator back, and ``constant-changed:update``,
     which compares nothing. Under ``invert`` a calibrator is taken back
     as packing takes it back: a ``PolynomialCalibrator`` of degree 1 or a
     ``SplineCalibrator`` of order 1 whose calibrated values steadily rise
     or fall, in a float encoding of any format or an integer encoding,
     whose raw value is rounded as ``calibrated-rounding`` says
     (`undefined 14`_). Any other calibrator, such as a
     ``MathOperationCalibrator``, is refused, as is a
     ``ContextCalibratorList``, whose calibrator the packet's values
     choose, an ``initialValue`` outside the calibrated values of a
     spline that doesn't extrapolate, and one whose raw value the
     encoding can't hold. A command's type, whose calibrator encoding
     always takes back (`reading-contradictory-57`_), is taken back under
     either reading of ``calibrator-inverse``.

     Under the default, these are refused as not supported yet: an
     ``initialValue`` that leaves a member of an array's element without
     a value; and a float ``initialValue`` outside what its encoding
     holds, which no packet can hold. A packet that leaves the parameter out, as an
     entry whose ``IncludeCondition`` doesn't hold, isn't checked.
     Encoding isn't checked yet either: a constant's value is written as
     the program gives it; a check when encoding is planned.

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

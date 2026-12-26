103. .. _reading-ambiguous-103:

     **The fraction digits without maximumFractionDigits** (`ambiguous
     103`_). By default tcs-xtce refuses as unsupported a type whose
     ``NumberFormat`` has no ``maximumFractionDigits`` and whose values
     can have a fraction, and refuses with ``Unformattable`` a value,
     such as one a program gives the runtime, whose exact digits and
     fewest digits differ (``--resolve-open
     number-format-unbounded:reject``); a value whose exact digits are
     its fewest, as 2.5's are, is shown under either. Under ``shortest``
     the fraction shows the fewest decimal digits that read back as the
     same double, as Rust's own formatting gives them, so that 0.1 is
     ``0.1`` and 1/3 is ``0.3333333333333333``; a whole value shows its
     exact integer digits, as it has no fraction, and in scientific
     notation its fewest digits, so that the double nearest 1e23 is
     ``1E23``. The digits are those of the float the value is: a single
     precision value's own fewest digits, so that the 32-bit float
     nearest 0.1 is ``0.1``, not the double's ``0.10000000149011612``. A
     value is single precision where the type's ``sizeInBits`` is 32 under
     ``--resolve-open float-type-size:type-size``, or, under its other
     readings, where it is held in a 32-bit ``IEEE754`` encoding with no
     calibrator; the runtimes' formats say so with a float size of 32,
     and show a value that isn't a single precision one as the double it
     is. The reading is tcs-xtce's own, applied
     alike in the generated Rust, C and Python and in the run-time
     codec.

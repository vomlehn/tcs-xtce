48. .. _reading-undefined-48:

    **A computed value for an integer or enumeration** (`undefined 48`_).
    An algorithm computes a double. An output of a float type is that
    double. Under ``--resolve-open algorithm-output:typed`` an output of
    another type takes its parameter's type, as
    an output parameter is "a parameter that will be updated by this
    algorithm" (XTCE 1.3 schema, ``OutputParameterRefType``, line 2721;
    XTCE 1.3 specification, 6.1.2.6.4, p. 11: the outputs "are named
    ParameterRefs") and the Element Description's pseudo-parameters are
    "session parameters (variables) associated with an algorithm used to
    produce them" (660.1-G-2, 5.11, p. 5-30):

    * an integer's is the double rounded as ``--resolve-open
      calibrated-rounding`` says: towards zero under
      ``calibrated-rounding:half-up``, as that reading takes a value no
      calibrator gives, and under ``calibrated-rounding:toward-zero``; half
      away from zero under ``calibrated-rounding:half-away``; and half to
      even under ``calibrated-rounding:half-even``. One its type doesn't hold fails with
      ``OutOfRange``, and has no value; it is not wrapped. Its type holds
      what its integer encoding holds, or, where it is calibrated, held as
      text or has no encoding, what its own ``sizeInBits`` (default 32)
      and ``signed`` (default true) hold, as a calibrated value is
      rounded into; and only what its ``ValidRange`` holds, where that
      applies to the value once calibrated (`contradictory 35`_);
    * an enumeration's is the double rounded the same way, named by the
      label that lists it, and fails with ``InvalidValue`` when none does:
      the double is its raw value, which a label lists, so that
      ``--resolve-open algorithm-output-value`` must say so
      (`reading-undefined-100`_);
    * a boolean's is true for any value but 0, as the logical operators
      take an operand and as a boolean's integer encoding takes a raw
      value; NaN, which is no number, fails with ``InvalidValue``, and
      has no value.

    A string, binary data, a time, an array or an aggregate is refused
    as unsupported under ``typed``, as nothing makes a number one, and so
    is an integer whose range a 128-bit signed integer doesn't hold, a
    limitation of tcs-xtce's own.

    By default tcs-xtce refuses as unsupported an algorithm whose output
    parameter isn't of a float type (``--resolve-open
    algorithm-output:reject``). Under ``typed``,
    ``calibrated-rounding:reject`` refuses an integer or enumerated output,
    as the readings of `undefined 14`_ round it differently. Whether the
    double is the raw or the engineering value of an output parameter
    whose type has a calibrator, or of an enumeration under ``typed``, is
    `reading-undefined-100`_, under either reading.

    Why the double itself is no reading: an output parameter is "a parameter
    that will be updated by this algorithm" (XTCE 1.3 schema, line 2721),
    and its type says what values it has: an integer type's are integers
    (line 3625), a boolean's "two values only" (line 3398), an enumeration's
    its labels (line 3498). A double such as 0.5, which the schema's own
    example algorithm "4 8 /" computes (line 2857), is none of them. Earlier
    versions offered the reading ``double`` of ``algorithm-output``,
    tcs-xtce 0's reading, under which every output was that double whatever
    its type; it is gone, and ``all:tcsxtce-0`` refuses such an output as
    ``reject`` does.

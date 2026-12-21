22. .. _reading-undefined-22:

    **The precision of calibration** (`undefined 22`_). tcs-xtce
    calibrates in 64-bit floating point, and rejects a calibrated integer
    type wider than 64 bits (``--resolve-open wide-calibration:reject``);
    ``wide-calibration:double`` calibrates one in 64-bit floating point
    all the same, rounds the result as ``calibrated-rounding`` says, and refuses
    a value outside the type's range with ``OutOfRange``. Nothing says how exact
    an elementary function must be -- a power (``^``, ``y^x``, and a
    ``PolynomialCalibrator`` term of any exponent but 0 and 1), a logarithm
    (``ln``, ``log``, ``e^x``), a trigonometric or a hyperbolic function -- and
    libraries differ in the last bit. Every language computes them in the one
    runtime, ``tcsxtce``, so a value is calibrated alike in Rust, C, C++ and
    Python, and on every target; ``--resolve-open calibration-precision``
    chooses with which library. ``libm``, the default, uses the ``libm``
    crate, a port of musl's functions to Rust, which builds for any
    target. ``correctly-rounded`` uses CORE-MATH's, which are correctly
    rounded, as glibc's are from 2.43, and differ from libm's in the last
    bit of a value now and then. CORE-MATH is C, compiled when the runtime
    is built, so it is the runtime's ``coremath-c`` feature, off by
    default, and code that needs it fails to build (Rust), to link (C and
    C++, against a ``libtcsxtce`` built without it) or to import (Python)
    without it, rather than calibrating with libm. ``reject`` rejects a
    document that uses an elementary function, naming the element.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open calibration-precision:reject``); the reading
    above is ``calibration-precision:libm``, which
    ``calibration-precision:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

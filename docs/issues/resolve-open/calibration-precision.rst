* - ``calibration-precision``
  - ``reject``
  - A document that uses an elementary function -- a power, a logarithm, a
    trigonometric function -- is refused as unsupported, naming the element
    (`undefined 22`_).
* -
  - ``libm``
  - An elementary function -- a power, a logarithm, a trigonometric or
    hyperbolic function -- is computed by the ``libm`` crate, alike on every
    target and in every language (`undefined 22`_). It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``correctly-rounded``
  - It is computed correctly rounded, by CORE-MATH, whose C the
    runtime builds only with its ``coremath-c`` feature: Rust's
    ``tcsxtce``, C's ``libtcsxtce`` and Python's ``tcsxtce`` (built
    with maturin's ``--features coremath-c``), and ``tcsxtce-parse``
    for the run-time codec. Code that needs it fails to build, link or
    import without it.

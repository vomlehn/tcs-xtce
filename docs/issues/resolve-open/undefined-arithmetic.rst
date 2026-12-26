* - ``undefined-arithmetic``
  - ``runtime-error``
  - A value one of whose operations is undefined, such as ``/`` by 0,
    fails with ``Undefined``: decoding a field whose calibrator has
    one, or a ``MathAlgorithm``'s output (`undefined 47`_). There is
    no ``reject``, as only such a value relies on the point (see
    `reading-undefined-47`_). Source: tcs-xtce's own.
* -
  - ``float-result``
  - The operation gives what IEEE 754 arithmetic gives, such as an
    infinity or NaN, and the value carries on. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.

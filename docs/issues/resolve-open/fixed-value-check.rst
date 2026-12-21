* - ``fixed-value-check``
  - ``reject``
  - A ``FixedValueEntry`` is refused as unsupported, as XTCE doesn't say
    whether decoding checks it (`undefined 10`_).
* -
  - ``ignore``
  - Decoding reads its bits and ignores them. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``check``
  - Decoding refuses a packet whose bits differ from its value with
    ``InvalidValue``. Source: tcs-xtce's own.

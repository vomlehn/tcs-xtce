* - ``missing-terminator``
  - ``runtime-error``
  - Decoding fails with ``Unterminated`` where a ``Variable`` string
    whose size a ``DynamicValue`` or ``DiscreteLookupList`` gives holds
    no terminator within that size, and encoding fails with
    ``TooLong`` for a value that leaves no room for one (`undefined
    102`_). There is no ``reject``, as only such a packet or value
    relies on the point (see `reading-undefined-102`_). Source:
    tcs-xtce's own.
* -
  - ``fill-allocation``
  - The string runs to the end of its size, and a value that fills it
    is written without a terminator. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own.

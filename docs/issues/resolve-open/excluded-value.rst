* - ``excluded-value``
  - ``runtime-error``
  - Encoding fails with ``Excluded`` if a value is given for a field
    that is left out of the packet: one of an entry whose
    ``IncludeCondition`` doesn't hold, a parameter an
    ``IndirectParameterRefEntry`` didn't choose, or an entry of a
    container derived from an included abstract one that wasn't
    chosen (`undefined 97`_). There is no ``reject``, as only such a
    value relies on the point (see `reading-undefined-97`_). Source:
    tcs-xtce's own.
* -
  - ``ignore``
  - Such a value is dropped, and the packet is written without it.
    Source: tcs-xtce's own.

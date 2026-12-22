* - ``parameter-set-ref``
  - ``reject``
  - A reference that would find a parameter only by way of a
    ``ParameterSet``'s ``ParameterRef``, or a ``ParameterRef`` whose
    name is had already in its SpaceSystem, is refused as unsupported,
    as XTCE doesn't say how a name finds the parameter it includes
    (`undefined 69`_).
* -
  - ``also-here``
  - The parameter is found under its own name in the ``ParameterRef``'s
    SpaceSystem too, as one declared there would be; it stays one
    parameter (see `reading-undefined-69`_). Source, by analogy: the
    Element Description's ``MetaCommandRef``, 4.4.5.4.2.
* -
  - ``ignore``
  - A ``ParameterRef`` has no effect on names; its reference must name
    a parameter. It was the default before 1.0; ``tcsxtce-0`` takes it.

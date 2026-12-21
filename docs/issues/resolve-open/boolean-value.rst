* - ``boolean-value``
  - ``reject``
  - Every boolean type, a parameter's or an argument's, is refused as
    unsupported (`ambiguous 22`_).
* -
  - ``boolean``
  - A boolean's engineering value is true for raw 1 and false for raw
    0. It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    the Element Description, 3.4.3.2.6, p. 3-9, "For Boolean,
    xsd:boolean is used".
* -
  - ``string``
  - A boolean's engineering value is the text of its
    ``oneStringValue`` for raw 1 and of its ``zeroStringValue`` for raw
    0, in the run-time codec; the generators refuse it. Source: the
    schema's ``oneStringValue``, "Enumeration string representing the
    1 value".

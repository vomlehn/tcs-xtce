* - ``assignment-repeated``
  - ``reject``
  - A ``BaseMetaCommand``'s or a ``MetaCommandStep``'s
    ``ArgumentAssignmentList`` that assigns an argument, or an element or
    member of one, more than once is refused as unsupported, as XTCE
    doesn't say which value holds (`undefined 172`_).
* -
  - ``last-wins``
  - The last value the list gives holds. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce 0's own.

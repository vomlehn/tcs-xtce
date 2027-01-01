* - ``string-sizes``
  - ``reject``
  - A fixed string with both a ``LeadingSize`` and a ``TerminationChar``,
    and an XTCE 1.2 ``Variable`` string with a ``DynamicValue`` or
    ``DiscreteLookupList`` and a ``LeadingSize`` or ``TerminationChar``,
    are refused as unsupported, as the Element Description calls more
    than one size an error (`contradictory 7`_). An XTCE 1.3
    ``Variable`` string reads as its schema says, under every reading.
* -
  - ``tag-or-terminator``
  - A fixed string with both a ``LeadingSize`` and a ``TerminationChar`` is
    sized by its tag, and an XTCE 1.2 ``Variable`` string with a
    ``DynamicValue`` or ``DiscreteLookupList`` as well as a tag or
    terminator takes the whole allocation that value gives, its
    characters ended by the tag or terminator within it, as XTCE 1.3's
    schema says. It was the default before 1.0; ``tcsxtce-0`` takes it.

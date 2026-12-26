* - ``string-sizes``
  - ``reject``
  - A fixed string with both a ``LeadingSize`` and a fixed size is refused as
    unsupported, as the Element Description says (`contradictory 7`_).
* -
  - ``tag-or-terminator``
  - A fixed string with both a ``LeadingSize`` and a ``TerminationChar`` is
    sized by its tag, and a ``Variable`` string with a ``DynamicValue`` or
    ``DiscreteLookupList`` as well as a tag or terminator takes the whole
    allocation that value gives, its characters ended by the tag or
    terminator within it, as the schema allows (`contradictory 7`_). It was the default before 1.0; ``tcsxtce-0`` takes it.

* - ``assignment-whole-and-part``
  - ``reject``
  - A ``BaseMetaCommand``'s ``ArgumentAssignmentList`` that assigns an
    argument whole and an element or member of it too is refused as
    unsupported, as XTCE doesn't say which value the part has
    (`undefined 173`_).
* -
  - ``part-overrides``
  - The whole value holds, each part assigned replacing its piece of it.
    The whole value is read as ``assignment-whole-value`` says
    (`undefined 179`_). Source: tcs-xtce's own.

* - ``assignment-whole-and-part``
  - ``reject``
  - A ``BaseMetaCommand``'s ``ArgumentAssignmentList`` that assigns an
    argument whole and an element or member of it too is refused as
    unsupported, as XTCE doesn't say which value the part has
    (`undefined 173`_).
* -
  - ``part-overrides``
  - The whole value holds, each part assigned replacing its piece of it;
    not yet supported, as an ``argumentValue`` giving an aggregate's or
    an array's whole value isn't. Source: tcs-xtce's own.

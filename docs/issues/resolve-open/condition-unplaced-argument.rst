* - ``condition-unplaced-argument``
  - ``reject``
  - A command entry's ``IncludeCondition`` that compares an argument no
    entry of the command places is refused as unsupported, as XTCE
    doesn't say what the comparison gives (`undefined 171`_).
* -
  - ``argument-value``
  - The comparison tests the value the program gives the argument when
    it builds the command; decoding such a command fails with
    ``Undecodable``, as the packet doesn't hold the value. Source:
    tcs-xtce's own.

* - ``parameter-to-set-inheritance``
  - ``reject``
  - A meta-command that gives parameters to set, and whose base
    meta-commands give some too, is rejected, as the specification
    and the Element Description combine them differently
    (`contradictory 75`_).
* -
  - ``base-first-all``
  - The base's come first and the derived command's are appended to
    them, all kept, as the specification and the schemas say.
* -
  - ``own-first-replace``
  - The derived command's come first, each replacing a base's for the
    same parameter, as the Element Description's Table 4-20 says.

* - ``v12-variable-string``
  - ``reject``
  - An XTCE 1.2 ``Variable`` string with neither a ``LeadingSize`` nor a
    ``TerminationChar`` is refused as unsupported, as XTCE 1.2 doesn't say
    whether it ends at a 00 terminator or fills its size (`undefined
    166`_).
* -
  - ``terminator-00``
  - It ends at a 00 terminator, ``TerminationChar``'s default.

* - ``v12-variable-string``
  - ``reject``
  - An XTCE 1.2 ``Variable`` string with neither a ``LeadingSize`` nor a
    ``TerminationChar`` is refused as unsupported, as XTCE 1.2 doesn't say
    whether it ends at a 00 terminator or fills its size (`undefined
    166`_).
* -
  - ``terminator-00``
  - It ends at a 00 terminator, ``TerminationChar``'s default.
* -
  - ``fills-size``
  - Not built yet: the string's content would be the whole size its
    ``DynamicValue`` or ``DiscreteLookupList`` gives, its trailing NULs
    kept or stripped as ``string-fixed-padding`` says for a ``Fixed``
    string with neither. Giving it is an error that says so. Source: the
    Element Description, 4.3.2.2.5.5.7, p. 4-31, which gives the lookup,
    a leading size and a terminator as three ways to give the length.

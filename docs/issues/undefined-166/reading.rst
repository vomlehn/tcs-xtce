166. .. _reading-undefined-166:

     **An XTCE 1.2 variable string with no leading size or terminator**
     (`undefined 166`_). By default tcs-xtce refuses as unsupported an
     XTCE 1.2 ``Variable`` string with neither a ``LeadingSize`` nor a
     ``TerminationChar`` (``--resolve-open v12-variable-string:reject``;
     see `Reading XTCE 1.2`_). ``v12-variable-string:terminator-00`` ends
     it at a 00 terminator, ``TerminationChar``'s default; the string
     then has the size its ``DynamicValue`` or ``DiscreteLookupList``
     gives and a terminator too, so it is also asked about under
     ``string-sizes``, as a written ``TerminationChar`` is, and is
     refused unless ``string-sizes:tag-or-terminator`` is given as well
     (`contradictory 7`_).
     ``v12-variable-string:fills-size``, which would make the string's
     content the whole size its ``DynamicValue`` or ``DiscreteLookupList``
     gives, isn't built yet: XTCE 1.3, into which tcs-xtce converts the
     document, requires a ``LeadingSize`` or a ``TerminationChar`` on a
     ``Variable`` string, so it can't say it. It is the Element
     Description's reading: it lists the lookup, a leading size and a
     terminator as three ways to give the length, and calls more than
     one of them an error (4.3.2.2.5.5.7, p. 4-31), so a string sized by
     its lookup alone ends where the size does. Its trailing NULs would
     then be kept or stripped as ``string-fixed-padding`` says for a
     ``Fixed`` string with neither (`contradictory 73`_), which is the
     same question for a size given as a constant: ``keep-padding``
     corresponds to ``fills-size`` and ``strip-nul`` to ``terminator-00``.

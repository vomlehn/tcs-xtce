166. .. _reading-undefined-166:

     **An XTCE 1.2 variable string with no leading size or terminator**
     (`undefined 166`_). By default tcs-xtce refuses as unsupported an
     XTCE 1.2 ``Variable`` string with neither a ``LeadingSize`` nor a
     ``TerminationChar`` (``--resolve-open v12-variable-string:reject``;
     see `Reading XTCE 1.2`_). ``v12-variable-string:terminator-00`` ends
     it at a 00 terminator, ``TerminationChar``'s default.

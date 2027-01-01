* - ``parameter-set-ref``
  - ``reject``
  - A ``ParameterRef`` whose name is had already in its SpaceSystem, by
    a parameter declared there or another ``ParameterRef``, or that
    names a parameter only another ``ParameterRef`` includes, is
    refused as unsupported, as XTCE doesn't say what it does then
    (`undefined 69`_). A name found through a ``ParameterRef`` is taken
    under every reading.
* -
  - ``also-here``
  - A name had already is an issue in the document, and a
    ``ParameterRef`` naming another is followed to the parameter at the
    end of the chain (see `reading-undefined-69`_). Source, by analogy:
    the Element Description's ``MetaCommandRef``, 4.4.5.4.2.

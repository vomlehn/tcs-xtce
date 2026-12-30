* - ``v12-lookup-default``
  - ``reject``
  - An XTCE 1.2 ``DiscreteLookupList`` with no ``defaultValue`` is refused
    as unsupported, as XTCE 1.2 doesn't say what happens when no lookup
    matches. A reading that fails the decoding or encoding then isn't
    available yet (`undefined 165`_).

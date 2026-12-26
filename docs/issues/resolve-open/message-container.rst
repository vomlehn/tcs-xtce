* - ``message-container``
  - ``reject``
  - A message whose container has a ``BaseContainer`` that lays out
    values or has ``RestrictionCriteria`` is refused as unsupported
    (`contradictory 60`_).
* -
  - ``with-base``
  - The message is a packet derived from its container, with its bases'
    entries and criteria. Source: the schema, ``MessageType``'s
    ``ContainerRef``. It was the default before 1.0; ``tcsxtce-0`` takes
    it.

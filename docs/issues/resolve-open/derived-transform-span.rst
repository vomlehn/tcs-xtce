* - ``derived-transform-span``
  - ``reject``
  - The transform algorithms of a container that inherits at least one
    entry from its base containers, or of an abstract included
    container whose derived containers are matched after it, are
    refused as unsupported: XTCE doesn't say which entries they cover
    (`undefined 160`_).
* -
  - ``own-entries``
  - The transform covers the container's own entries only; inherited
    entries, and those of derived containers matched after it, are read
    as they stand. Source: tcs-xtce's own, the reading tcs-xtce 0 took
    for a packet's container. It is ``tcsxtce-0``'s reading everywhere,
    which changes what tcs-xtce 0 did for an included container.
* -
  - ``whole-container``
  - The transform covers the whole container, inherited entries and
    matched derived containers too, as tcs-xtce 0 read it for an
    included container. Only for a container a ``ContainerRefEntry``
    includes: elsewhere it is refused, naming ``own-entries``.

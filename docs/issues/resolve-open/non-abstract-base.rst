* - ``non-abstract-base``
  - ``reject``
  - A sequence container that isn't abstract and that another
    container derives from is refused as unsupported, with every
    container derived from it, as a packet the derived container's
    criteria match could be either (`ambiguous 24`_).
* -
  - ``derived``
  - Such a packet is the derived container. It was the default
    before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own.
* -
  - ``base``
  - Every packet the base's criteria match is the base; decoding
    doesn't try the containers derived from it. A base whose hierarchy
    a stream's ``ContainerRef`` carries is refused, as the Element
    Description includes a stream's derived containers. Source:
    tcs-xtce's own.
* -
  - ``both``
  - Such a packet is the derived container and, as the run-time
    codec's ``Mission::also`` lists, each base it derives from that
    isn't abstract. Source: Yamcs.

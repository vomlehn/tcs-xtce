* - ``trigger-abstract-container``
  - ``reject``
  - An algorithm whose ``OnContainerUpdateTrigger`` names a container
    that the packet's container derives from is refused as unsupported
    where nothing else triggers it in that packet (`ambiguous 105`_).
* -
  - ``derived-too``
  - Every container derived from the one named triggers it. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: the Element
    Description, by analogy with a Service's containers.
* -
  - ``exact``
  - Only the container named triggers it, which an abstract one never
    is. Source: tcs-xtce's own.
